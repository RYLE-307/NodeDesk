#!/usr/bin/env bash
set -euo pipefail
fail() { echo "DEB smoke: $*" >&2; exit 1; }
[[ "${GITHUB_ACTIONS:-}" == true ]] || fail 'requires a disposable Actions runner'
folder="$PWD/src-tauri/target/release/bundle/deb"
shopt -s nullglob
packages=("$folder"/*.deb)
echo "DEB candidates: ${#packages[@]} in $folder"
[[ ${#packages[@]} == 1 ]] || fail 'expected exactly one DEB'
package="${packages[0]}"
(cd "$folder" && sha256sum -c SHA256SUMS.txt)
name=$(dpkg-deb --field "$package" Package)
depends=$(dpkg-deb --field "$package" Depends)
echo "Package=$name Depends=$depends"
[[ "$name" == nodedesk ]] || fail "expected Package=nodedesk, got $name"
for required in openssh-client python3 python3-gi gir1.2-nm-1.0 libwebkit2gtk-4.1-0 libgtk-3-0; do
  tr ',' '\n' <<< "$depends" | awk '{print $1}' | grep -Fx "$required" >/dev/null || fail "missing dependency $required"
done
echo "Installing $package"
sudo apt-get install -y --no-install-recommends "$package"
files=$(dpkg -L "$name")
echo "$files"
binary=/usr/bin/nodedesk
grep -Fx "$binary" <<< "$files" >/dev/null && [[ -x "$binary" ]] || fail "missing executable $binary"
verification=$(dpkg --verify "$name")
[[ -z "$verification" ]] || fail "dpkg verification reported $verification"
desktop=$(sed -n '\|^/usr/share/applications/.*\.desktop$|p' <<< "$files")
[[ -f "$desktop" ]] || fail "expected one installed desktop entry, found '$desktop'"
echo "Validating $desktop"
desktop-file-validate "$desktop"
grep -Fx 'Exec=nodedesk' "$desktop" >/dev/null || fail 'unexpected desktop Exec'
echo "Resolving dynamic libraries for $binary"
libraries=$(ldd "$binary")
echo "$libraries"
[[ "$libraries" != *'not found'* ]] || fail 'unresolved dynamic library'
echo "Removing $name"
sudo apt-get remove -y "$name"
[[ ! -e "$binary" && ! -e "$desktop" ]] || fail 'installed executable or desktop entry remains'
echo 'PASS: DEB checksum, dependencies, install, files, dynamic libraries and uninstall'
