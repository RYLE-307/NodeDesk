#!/usr/bin/env bash
set -euo pipefail
# This privileged fixture must only run on a disposable Actions worker.
[[ "${GITHUB_ACTIONS:-}" == true ]]
if [[ "${1:-}" != --inside ]]; then
  export NODEDESK_PARENT_NETNS
  NODEDESK_PARENT_NETNS=$(readlink /proc/self/ns/net)
  exec sudo --preserve-env=GITHUB_ACTIONS,NODEDESK_PARENT_NETNS \
    unshare --mount --net --pid --fork --mount-proc bash "$0" --inside
fi
[[ "$(readlink /proc/self/ns/net)" != "$NODEDESK_PARENT_NETNS" ]]
mount --make-rprivate /
mount -t tmpfs -o mode=755 tmpfs /run
mkdir -p /run/dbus /run/NetworkManager /etc/NetworkManager/system-connections /var/lib/NetworkManager
mount -t tmpfs -o mode=700 tmpfs /etc/NetworkManager/system-connections
mount -t tmpfs -o mode=700 tmpfs /var/lib/NetworkManager
export DBUS_SYSTEM_BUS_ADDRESS=unix:path=/run/dbus/system_bus_socket
fixture=$(mktemp -d)
export NODEDESK_NM_FIXTURE="$fixture"
export HOME="$fixture/home" XDG_CONFIG_HOME="$fixture/config" XDG_DATA_HOME="$fixture/data"
mkdir -m 700 "$HOME" "$XDG_CONFIG_HOME" "$XDG_DATA_HOME"
dbus_pid=""
nm_pid=""
cleanup() {
  if [[ -n "$nm_pid" ]]; then
    kill "$nm_pid" 2>/dev/null || true
    wait "$nm_pid" 2>/dev/null || true
  fi
  [[ -z "$dbus_pid" ]] || kill "$dbus_pid" 2>/dev/null || true
  wait 2>/dev/null || true
  rm -rf -- "$fixture"
}
trap cleanup EXIT
cat > "$fixture/NetworkManager.conf" <<'CONF'
[main]
plugins=keyfile
dns=none
rc-manager=unmanaged
auth-polkit=false
[device]
wifi.scan-rand-mac-address=no
CONF
dbus-daemon --system --nofork --nopidfile > "$fixture/dbus.log" 2>&1 &
dbus_pid=$!
for _ in {1..50}; do [[ ! -S /run/dbus/system_bus_socket ]] || break; sleep .1; done
ip link set lo up
/usr/sbin/NetworkManager --no-daemon --config="$fixture/NetworkManager.conf" \
  --pid-file="$fixture/nm.pid" --state-file="$fixture/nm.state" > "$fixture/nm.log" 2>&1 &
nm_pid=$!
ready=false
for _ in {1..100}; do
  if nmcli general status >/dev/null 2>&1; then ready=true; break; fi
  sleep .1
done
"$ready"
if ! timeout 90s /usr/bin/python3 -I tests/vpn-nm-fixture.py; then
  # Only synthetic fixture daemon diagnostics; never profile settings/keys.
  grep -Ei 'assertion|critical|error|failed' "$fixture/nm.log" || true
  exit 1
fi
