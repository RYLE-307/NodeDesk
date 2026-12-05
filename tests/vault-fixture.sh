#!/usr/bin/env bash
set -euo pipefail
fixture=$(mktemp -d)
trap 'rm -rf -- "$fixture"' EXIT
mkdir -m 700 "$fixture/home" "$fixture/runtime"
export NODEDESK_VAULT_FIXTURE="$fixture"
export XDG_DATA_HOME="$fixture/home/.local/share"
export XDG_CONFIG_HOME="$fixture/home/.config"
export XDG_RUNTIME_DIR="$fixture/runtime"
export GNOME_KEYRING_CONTROL="$fixture/runtime/keyring"
# Private bus and empty collection: never unlock the user's keyring.
dbus-run-session -- bash -euo pipefail -c '
  daemon_pid=""
  trap '\''if [[ -n "$daemon_pid" ]]; then kill "$daemon_pid" 2>/dev/null || true; wait "$daemon_pid" 2>/dev/null || true; fi'\'' EXIT
  printf "fixture-only-unlock\n" | gnome-keyring-daemon --foreground --unlock --components=secrets --control-directory="$GNOME_KEYRING_CONTROL" > "$NODEDESK_VAULT_FIXTURE/daemon.log" 2>&1 &
  daemon_pid=$!
  ready=false
  for attempt in {1..50}; do
    if gdbus call --session --dest org.freedesktop.secrets --object-path /org/freedesktop/secrets --method org.freedesktop.DBus.Peer.Ping >/dev/null 2>&1; then ready=true; break; fi
    sleep .1
  done
  "$ready"
  cargo test --locked --manifest-path src-tauri/Cargo.toml vault::tests::linux_disposable_secret_service_roundtrip -- --ignored --exact
'
