#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Invoked only after vpn-nm-fixture.sh has isolated the mount, PID, network
# and system bus namespaces and verified the initial import/rollback cases.
set -euo pipefail
[[ "$GITHUB_ACTIONS" == true && "$(readlink /proc/self/ns/net)" != "$NODEDESK_PARENT_NETNS" ]]
[[ "$DBUS_SYSTEM_BUS_ADDRESS" == unix:path=/run/dbus/system_bus_socket ]]
cd "$NODEDESK_NM_FIXTURE"
umask 077
peer=ndqa-peer
dev=ndqa0
dns_pid=''
cleanup() {
  if [[ -n "$dns_pid" ]]; then kill "$dns_pid" 2>/dev/null || true; wait "$dns_pid" || true; fi
  ip netns del "$peer"
}
ip netns add "$peer"
trap cleanup EXIT
ip -n "$peer" link set lo up
# WireGuard retains its UDP socket in the namespace where it was created.
# Both outer endpoints use this fixture's loopback. Inner addresses live in
# distinct namespaces and are reachable only over the two WireGuard devices.
ip link add ndremote type wireguard
ip link set ndremote netns "$peer"
wg genkey > peer.key
wg genkey > client.key
wg pubkey < peer.key > peer.pub
wg pubkey < client.key > client.pub
ip netns exec "$peer" wg set ndremote private-key "$PWD/peer.key" listen-port 51912 \
  peer "$(cat client.pub)" allowed-ips 10.203.77.1/32,fd42:203:77::1/128
ip -n "$peer" addr add 10.203.77.2/24 dev ndremote
ip -n "$peer" -6 addr add fd42:203:77::2/64 dev ndremote nodad
ip -n "$peer" link set ndremote up
cat > "$dev.conf" <<WG
[Interface]
PrivateKey = $(cat client.key)
Address = 10.203.77.1/24, fd42:203:77::1/64
DNS = 10.203.77.2, qa.test

[Peer]
PublicKey = $(cat peer.pub)
AllowedIPs = 10.203.77.0/24, fd42:203:77::/64
Endpoint = 127.0.0.1:51912
WG
ip netns exec "$peer" dnsmasq --no-daemon --conf-file=/dev/null --no-resolv --no-hosts \
  --interface=ndremote --except-interface=lo --bind-interfaces --log-queries \
  --address=/qa.test/10.203.77.2 > dns.log 2>&1 &
dns_pid=$!
action() {
  NODEDESK_FIXTURE_ACTION="$1" "$NODEDESK_VPN_TEST_BIN" --ignored --exact \
    vpn::tests::private_wireguard_action --nocapture | tee action.log
  grep -Fq '1 passed' action.log
}
query() {
  timeout 7s resolvectl --cache=no --type=A query "$1.qa.test"
}
traffic() {
  ping -n -c 1 -W 2 10.203.77.2
  ping -6 -n -c 1 -W 2 fd42:203:77::2
}
action import
NODEDESK_FIXTURE_UUID=$(nmcli -g connection.uuid connection show "$dev")
export NODEDESK_FIXTURE_UUID
[[ "$(nmcli -g connection.autoconnect connection show uuid "$NODEDESK_FIXTURE_UUID")" == no ]]
if ip link show "$dev" 2>/dev/null; then exit 1; fi
action up
# Record only the synthetic test interface and its configured DNS and routes.
ip -j -4 route show dev "$dev" table all
ip -j -6 route show dev "$dev" table all
nmcli --escape no -g IP4.DNS,IP6.DNS connection show --active uuid "$NODEDESK_FIXTURE_UUID"
resolvectl dns "$dev"
traffic
action healthy
query first | grep -F '10.203.77.2'
grep -F 'query[A] first.qa.test from 10.203.77.1' dns.log
# More-specific routes blackhole only the inner peer, leaving the tunnel up.
ip route add blackhole 10.203.77.2/32
ip -6 route add blackhole fd42:203:77::2/128
if ping -n -c 1 -W 1 10.203.77.2 || ping -6 -n -c 1 -W 1 fd42:203:77::2; then exit 1; fi
ip route del blackhole 10.203.77.2/32
ip -6 route del blackhole fd42:203:77::2/128
traffic
# A different, unserved DNS address on this same link must not give a
# positive health indicator or deliver the uncached query to the fixture.
resolvectl dns "$dev" 10.203.77.99
action wrong-dns
if query wrong; then exit 1; fi
if grep -Fq 'query[A] wrong.qa.test' dns.log; then exit 1; fi
resolvectl dns "$dev" 10.203.77.2
action healthy
query restored | grep -F '10.203.77.2'
grep -F 'query[A] restored.qa.test from 10.203.77.1' dns.log
action down
if ping -n -c 1 -W 1 10.203.77.2 || ping -6 -n -c 1 -W 1 fd42:203:77::2; then exit 1; fi
action rollback
if nmcli -g connection.id connection show uuid "$NODEDESK_FIXTURE_UUID" 2>/dev/null; then exit 1; fi
echo 'PASS: native import, UUID connect/disconnect, IPv4/IPv6 packets, peer-observed DNS, broken route and resolver, rollback'
