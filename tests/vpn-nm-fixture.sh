#!/usr/bin/env bash
set -euo pipefail
# This privileged fixture must only run on a disposable Actions worker.
[[ "${GITHUB_ACTIONS:-}" == true ]]
if [[ "${1:-}" != --inside ]]; then
  export NODEDESK_PARENT_NETNS
  NODEDESK_PARENT_NETNS=$(readlink /proc/self/ns/net)
  NODEDESK_VPN_TEST_BIN=$(cargo test --locked --manifest-path src-tauri/Cargo.toml --lib \
    --no-run --message-format=json | jq -ser '[.[] | select(.target.name == "nodedesk_lib" and .executable != null) | .executable] | select(length == 1) | .[0]')
  export NODEDESK_VPN_TEST_BIN
  exec sudo --preserve-env=GITHUB_ACTIONS,NODEDESK_PARENT_NETNS,NODEDESK_VPN_TEST_BIN \
    unshare --mount --net --pid --fork --mount-proc bash "$0" --inside
fi
[[ "$(readlink /proc/self/ns/net)" != "$NODEDESK_PARENT_NETNS" ]]
mount --make-rprivate /
mount -t sysfs -o nosuid,nodev,noexec sysfs /sys
mount -t tmpfs -o mode=755 tmpfs /run
mkdir -p /run/dbus /run/NetworkManager /etc/NetworkManager/system-connections /var/lib/NetworkManager
mount -t tmpfs -o mode=700 tmpfs /etc/NetworkManager/system-connections
mount -t tmpfs -o mode=700 tmpfs /var/lib/NetworkManager
export DBUS_SYSTEM_BUS_ADDRESS=unix:path=/run/dbus/system_bus_socket
fixture=$(mktemp -d)
export NODEDESK_NM_FIXTURE="$fixture"
export HOME="$fixture/home" XDG_CONFIG_HOME="$fixture/config" XDG_DATA_HOME="$fixture/data"
mkdir -m 700 "$fixture/conf.d" "$HOME" "$XDG_CONFIG_HOME" "$XDG_DATA_HOME"
dbus_pid=""
nm_pid=""
resolved_pid=""
cleanup() {
  if [[ -n "$nm_pid" ]]; then
    kill "$nm_pid" 2>/dev/null || true
    wait "$nm_pid" 2>/dev/null || true
  fi
  [[ -z "$resolved_pid" ]] || kill "$resolved_pid" 2>/dev/null || true
  [[ -z "$dbus_pid" ]] || kill "$dbus_pid" 2>/dev/null || true
  wait 2>/dev/null || true
  rm -rf -- "$fixture"
}
trap cleanup EXIT
cat > "$fixture/NetworkManager.conf" <<'CONF'
[main]
plugins=keyfile
dns=systemd-resolved
rc-manager=unmanaged
auth-polkit=false
[device]
wifi.scan-rand-mac-address=no
CONF
dbus-daemon --system --nofork --nopidfile > "$fixture/dbus.log" 2>&1 &
dbus_pid=$!
for _ in {1..50}; do [[ ! -S /run/dbus/system_bus_socket ]] || break; sleep .1; done
ip link set lo up
install -d -o systemd-resolve -g systemd-resolve /run/systemd/resolve
/usr/lib/systemd/systemd-resolved > "$fixture/resolved.log" 2>&1 &
resolved_pid=$!
for _ in {1..50}; do
  if resolvectl status >/dev/null 2>&1; then break; fi
  sleep .1
done
resolvectl status >/dev/null
/usr/sbin/NetworkManager --no-daemon --config="$fixture/NetworkManager.conf" \
  --config-dir="$fixture/conf.d" --system-config-dir="$fixture/conf.d" \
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
if ! timeout 90s bash tests/vpn-traffic-fixture.sh; then
  nmcli -t -f DEVICE,TYPE,STATE device status || true
  # The private daemon contains only synthetic profiles. Print activation state
  # and audit reasons without dumping profile settings, keys or packet contents.
  grep -Ei 'audit:|state change:|activation:|unmanaged|failed|error' "$fixture/nm.log" | tail -60 || true
  exit 1
fi
