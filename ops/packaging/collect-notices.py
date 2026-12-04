#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Collect locked dependency/license evidence alongside unsigned CI previews."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import zipfile

root = Path(__file__).resolve().parents[2]
out = root / "dependency-notices"
out.mkdir(exist_ok=True)
target = subprocess.check_output(["rustc", "-vV"], encoding="utf-8").split("host: ", 1)[1].splitlines()[0]
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--format-version", "1",
     "--manifest-path", str(root / "src-tauri/Cargo.toml"), "--filter-platform", target], encoding="utf-8"))
features = {node["id"]: node["features"] for node in metadata["resolve"]["nodes"]}
inventory = {"target": target, "scope": "Conservative resolved dependency set, including build/test dependencies",
             "checkout": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=root, encoding="utf-8").strip(),
             "pull_request_head": None, "cargo": [], "npm": []}
event = os.environ.get("GITHUB_EVENT_PATH")
if event:
    inventory["pull_request_head"] = json.loads(Path(event).read_text(encoding="utf-8")).get("pull_request", {}).get("head", {}).get("sha")

def legal_files(package_root, destination):
    found = []
    candidates = list(package_root.iterdir())
    for directory in ("LICENSES", "licenses"):
        folder = package_root / directory
        if folder.is_dir():
            candidates.extend(folder.rglob("*"))
    for source in candidates:
        if not source.is_file() or source.is_symlink():
            continue
        if source.parent == package_root and not re.match(r"^(licen[cs]e|copying|copyright|notice)", source.name, re.I):
            continue
        if source.stat().st_size > 2 * 1024 * 1024:
            raise RuntimeError("Unexpectedly large license file")
        relative = source.relative_to(package_root)
        dest = destination / relative
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, dest)
        found.append(str(relative))
    return sorted(found)

references = []
pattern = re.compile(r"VariantStrIter|\.str_iter\s*\(|heapless::|use\s+heapless")
for package in metadata["packages"]:
    path = Path(package["manifest_path"]).parent
    identifier = package["name"] + "-" + package["version"] + "-" + hashlib.sha256(package["id"].encode()).hexdigest()[:10]
    licenses = legal_files(path, out / "cargo" / identifier)
    record = {key: package.get(key) for key in ("name", "version", "license", "source", "repository")}
    record.update({"features": features.get(package["id"], []), "license_files": licenses})
    inventory["cargo"].append(record)
    # Review aid, not a proof of reachability or absence of vulnerabilities.
    for source in (path / "src").rglob("*.rs"):
        if source.is_symlink():
            continue
        for line_number, line in enumerate(source.read_text(encoding="utf-8").splitlines(), 1):
            if pattern.search(line):
                references.append({"crate": package["name"], "version": package["version"],
                                   "file": str(source.relative_to(path)), "line": line_number,
                                   "text": line.strip()[:500]})

npm_lock = json.loads((root / "package-lock.json").read_text(encoding="utf-8"))
for location, package in npm_lock["packages"].items():
    if not location:
        continue
    path = root / location
    if not path.resolve().is_relative_to(root.resolve()):
        raise RuntimeError("Invalid npm package location")
    identifier = re.sub(r"[^a-zA-Z0-9._-]", "_", location)
    licenses = legal_files(path, out / "npm" / identifier) if path.is_dir() else []
    inventory["npm"].append({"location": location, "version": package.get("version"),
                             "license": package.get("license"), "dev": package.get("dev", False),
                             "installed": path.is_dir(), "license_files": licenses})
for source in ("Cargo.lock",):
    shutil.copyfile(root / "src-tauri" / source, out / source)
shutil.copyfile(root / "package-lock.json", out / "package-lock.json")
shutil.copyfile(root / "LICENSE", out / "NODEDESK-LICENSE")
shutil.copyfile(root / "docs/THIRD-PARTY-NOTICES.md", out / "THIRD-PARTY-NOTICES.md")
(out / "dependency-inventory.json").write_text(json.dumps(inventory, indent=2) + "\n", encoding="utf-8")
(out / "advisory-api-references.json").write_text(json.dumps(references, indent=2) + "\n", encoding="utf-8")
# Retain exact modified third-party sources and the shipped noVNC package.
with zipfile.ZipFile(out / "covered-sources.zip", "w", zipfile.ZIP_DEFLATED) as archive:
    for folder in (root / "src-tauri/vendor", root / "node_modules/@novnc/novnc"):
        for source in sorted(folder.rglob("*")):
            if source.is_file() and not source.is_symlink() and "target" not in source.relative_to(folder).parts:
                archive.write(source, source.relative_to(root))
archive_path = root / "nodedesk-dependency-notices.zip"
with zipfile.ZipFile(archive_path, "w", zipfile.ZIP_DEFLATED) as archive:
    for source in sorted(out.rglob("*")):
        if source.is_file():
            archive.write(source, source.relative_to(out))
digest = hashlib.sha256(archive_path.read_bytes()).hexdigest()
(root / "SHA256SUMS-notices.txt").write_text(digest + "  " + archive_path.name + "\n", encoding="utf-8")
print("Collected", len(inventory["cargo"]), "Cargo and", len(inventory["npm"]), "npm records")
print("API reference evidence:", len(references), "matches; manual source review required")
for item in references:
    if item["crate"] not in ("glib", "heapless"):
        print(json.dumps(item))
