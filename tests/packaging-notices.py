# SPDX-License-Identifier: MIT
"""Run the production collector on an offline Cargo project with non-ASCII paths."""
import hashlib
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import zipfile

repo = Path(__file__).resolve().parents[1]
with tempfile.TemporaryDirectory() as temporary:
    root = Path(temporary) / "NodeDesk Łódź"
    collector = root / "ops/packaging/collect-notices.py"
    collector.parent.mkdir(parents=True)
    shutil.copyfile(repo / "ops/packaging/collect-notices.py", collector)
    for name in ("docs/THIRD-PARTY-NOTICES.md", "docs/MANUAL-QA.md", "LICENSE"):
        (root / name).parent.mkdir(exist_ok=True)
        shutil.copyfile(repo / name, root / name)
    (root / "package-lock.json").write_text('{"packages": {}}', encoding="utf-8")
    project = root / "src-tauri"
    dep = project / "dépendance"
    for folder in (project, dep):
        (folder / "src").mkdir(parents=True)
    (project / "Cargo.toml").write_text(
        '[package]\nname="app"\nversion="0.1.0"\nedition="2021"\n'
        '[dependencies]\nfixture={path="dépendance",features=["unicode"]}\n', encoding="utf-8")
    (project / "src/lib.rs").write_text("", encoding="utf-8")
    (dep / "Cargo.toml").write_text(
        '[package]\nname="fixture"\nversion="0.2.1"\nedition="2021"\n'
        'authors=["Łódź"]\nlicense="MPL-2.0"\n[features]\nunicode=[]\n', encoding="utf-8")
    marker = r"// heapless:: fixture path C:\Łódź\配置"
    (dep / "src/lib.rs").write_text(marker + "\n", encoding="utf-8")
    # Published crates can predate the earliest representable ZIP timestamp.
    os.utime(dep / "src/lib.rs", (157766400, 157766400))
    (dep / "LICENSE").write_text("Łódź 配置", encoding="utf-8")
    subprocess.run(["git", "init", "-q"], cwd=root, check=True)
    subprocess.run(["git", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
                    "commit", "--allow-empty", "-qm", "fixture"], cwd=root, check=True)
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=project, check=True)
    subprocess.run([sys.executable, "-X", "warn_default_encoding", "-W", "error::EncodingWarning",
                    str(collector)], cwd=root, check=True)
    archive = root / "nodedesk-dependency-notices.zip"
    assert (root / "SHA256SUMS-notices.txt").read_text(encoding="utf-8").split()[0] == hashlib.sha256(archive.read_bytes()).hexdigest()
    with zipfile.ZipFile(archive) as notices:
        assert b"fixture v0.2.1" in notices.read("cargo-production-tree.txt")
        assert b"Branch HEAD" in notices.read("MANUAL-QA.md")
        with zipfile.ZipFile(io.BytesIO(notices.read("covered-sources.zip"))) as sources:
            fixture_source, = (name for name in sources.namelist() if name.endswith("/src/lib.rs"))
            assert sources.getinfo(fixture_source).date_time == (1980, 1, 1, 0, 0, 0)
            assert sources.read(fixture_source).decode("utf-8").splitlines() == [marker]
        inventory = json.loads(notices.read("dependency-inventory.json"))
        record, = (pkg for pkg in inventory["cargo"] if pkg["name"] == "fixture")
        assert (record["version"], record["license"], record["features"]) == ("0.2.1", "MPL-2.0", ["unicode"])
        assert record["license_files"] == ["LICENSE"]
        license_file, = (name for name in notices.namelist() if name.startswith("cargo/fixture-"))
        assert notices.read(license_file).decode("utf-8") == "Łódź 配置"
        reference, = json.loads(notices.read("advisory-api-references.json"))
        assert reference["text"] == marker
print("PASS: strict UTF-8 Cargo metadata, paths, source references, license bytes and notice checksum")
