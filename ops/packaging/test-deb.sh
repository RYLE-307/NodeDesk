#!/usr/bin/env bash
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true ]]
folder="$PWD/src-tauri/target/release/bundle/deb"
(cd "$folder" && sha256sum -c SHA256SUMS.txt)
shopt -s nullglob
packages=("$folder"/*.deb)
[[ ${#packages[@]} == 1 ]]
package="${packages[0]}"
name=$(dpkg-deb --field "$package" Package)
[[ "$name" == nodedesk ]]
# The disposable Actions VM already has the required GTK/WebKit dependencies.
sudo apt-get install -y --no-install-recommends "$package"
test -x /usr/bin/nodedesk
dpkg --verify "$name"
if ldd /usr/bin/nodedesk | grep -q 'not found'; then
  echo 'Missing runtime library' >&2
  exit 1
fi
desktop=$(dpkg -L "$name" | sed -n '\|^/usr/share/applications/.*\.desktop$|p')
test -n "$desktop"
test -f "$desktop"
sudo apt-get remove -y "$name"
test ! -e /usr/bin/nodedesk
test ! -e "$desktop"
echo 'PASS: DEB checksum, dependencies, install, files, dynamic libraries and uninstall'
