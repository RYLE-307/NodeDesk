# Linux NetworkManager VPN file import

An explicit import uses the embedded native helper with system Python 3,
PyGObject and libnm. WireGuard .conf and OpenVPN .ovpn files must be absolute,
regular, non-symlink, current-user-owned, private (0600), and 1–262144 bytes.
OpenVPN also requires NetworkManager's OpenVPN editor/import plugin.

The helper parses the file offline. Before publishing, it sets
connection.autoconnect=false and permissions to the current OS user obtained
from the OS account database, not the USER environment variable. It then uses
one AddConnection2 RPC with TO_DISK | BLOCK_AUTOCONNECT. There is no
import-then-restrict activation interval and no activation RPC.

The native worker allocates a fresh UUID before invoking the helper. A UUID
collision is rejected. Rollback checks the app's import marker and owner
permissions and deletes the exact inspected DBus object. It never selects
another application's profile from a before/after list difference.
Cancellation and timeout terminate the helper's process group. If NetworkManager
is unavailable, or a publishing RPC has an ambiguous result, an inactive profile
may remain and the error asks for inspection; automatic rollback is not promised
after loss of the system service. Import restrictions still prevent automatic
activation. Existing profiles are not edited.

Paths and UUIDs, not keys/passwords, are process arguments. Profile contents
stay outside WebView. Helper stdout contains only the UUID; exception details
and plugin output are never exposed in logs or UI. Imported settings and
secrets are stored by NetworkManager under its permissions. Python, libnm and
NetworkManager memory erasure is not claimed.

Windows file import is unavailable; built-in IKEv2/L2TP/SSTP profiles remain
system-owned. OpenConnect profiles are managed after setup in NetworkManager.
Import on Linux does not create or activate a Windows profile.

Disposable tests use a private network/mount/PID namespace, private system
D-Bus and fresh NetworkManager storage. They cover WireGuard/OpenVPN import,
autoconnect restrictions, malformed/private/symlink files, UUID conflicts,
ownership checks and rollback. The private import/rollback and subsequent WireGuard traffic gates passed on the Ubuntu worker at commit `643b1c9`. Native Windows/Arch GUI checks remain pending. The Ubuntu traffic scope is described below.

Connect and disconnect now expose a separate cancel action. Linux `nmcli` and
Windows `rasdial` are spawned without a shell, with bounded output and a
35-second deadline. A cancellation request kills the waiting child process;
the mutation lock remains held until the worker exits. The OS may already
have applied the connection change before cancellation, so NodeDesk does not
claim either final state and asks the operator to refresh. Disposable Linux
manager and browser fixtures cover cancellation; native route/DNS and traffic
behavior still require acceptance.

On Linux, an active profile's route indicator now requires both a route
reported by NetworkManager for its exact UUID and an installed unicast route
on NetworkManager's exact device in the OS routing table. The kernel query filters by device. iproute2 can omit the device from each
filtered JSON row. An explicitly conflicting device is rejected. The device name is
validated before passing it as an argument to `ip`; no shell or address data
reaches WebView. Missing `iproute2`, ambiguous devices, malformed output or a
timeout yield an unknown result. DNS now requires an active NetworkManager
profile to report IP4.DNS/IP6.DNS **and** systemd-resolved to report a DNS
server on that profile's exact device through read-only
`/usr/bin/resolvectl --no-pager dns DEVICE`.
The parser accepts only IP addresses under a matching `Link N (device)`
header. Missing resolver, unsupported DNS architectures, ambiguous output,
mismatched device or timeout yield **unknown**, not confirmed DNS. If the
active NetworkManager profile reports no DNS, its DNS indicator is absent.
No DNS addresses enter WebView and no DNS configuration is modified.
These checks do not prove real query routing, split DNS, leak resistance,
or VPN encryption, which remain native QA.

## 2026-11-18 — VPN profile health snapshot revalidation

After inspecting the active profile's OS routes and resolver configuration,
NodeDesk re-enumerates the system VPN list and requires the exact same
UUID, displayed name, protocol, active state and control eligibility
to remain unchanged. A disappearing, disabled or externally replaced
profile returns a visible refresh-required error instead of a stale
route/DNS presence result. This is a bounded read-only operation and
never connects, disconnects, imports or changes an OS profile.

The post-check reduces stale-state windows but **cannot** guarantee
that VPN traffic follows the expected route, that DNS queries remain on
the interface, or that the OS won't change immediately afterward.
Native Windows/Arch operator acceptance is still **NOT TESTED**.

## 2026-11-23 — exact resolver DNS matching on Linux

An active NetworkManager profile's IPv4/IPv6 DNS addresses now must match the full set reported by systemd-resolved on the exact link. A different address, a missing one or an additional link DNS address yields a false indicator, not a positive DNS presence claim. If NetworkManager reports no DNS, its indicator is false. Unsupported or malformed output, ambiguous device names and unavailable tools still return unknown. Addresses are not sent to WebView and no OS configuration is modified.

This verifies configuration agreement only, not actual DNS query routing, split DNS, leak resistance or encryption. Rust tests exercise synthetic mixed IPv4/IPv6, wrong-link, mismatch, extra-address and malformed-output scenarios through a fake read-only resolver command. Native Windows/Arch manual acceptance remains NOT TESTED.

## 2026-11-23 — Linux VPN route-family agreement

NetworkManager IPv4 and IPv6 route presence is now inspected
separately for the active UUID. The route indicator requires at
least one kernel unicast route on the same selected device and in
an address family also reported by NetworkManager. An unrelated IPv6
route cannot validate an IPv4-only claim (or vice versa). No routes
reported gives false; tooling failure and ambiguous output give
unknown. All checks remain bounded, read-only, and shell-free.

This is family-level agreement, not a check of exact route CIDR,
default-route selection, effective traffic forwarding, kill-switch
status or leak protection. Disposable mock ip tools and Rust tests
cover mismatched families; no real VPN profile was accessed.

## Disposable WireGuard traffic gate

On Ubuntu, the fixture runs the native import and profile mutation workers against
private NetworkManager and D-Bus services. The peer has a second network namespace.
IPv4 and IPv6 echo replies exercise both inner routes. An uncached systemd-resolved
lookup must return the fixture address and appear in the peer's DNS query log
with the client's inner address. The gate repeats after deliberately breaking
and restoring the route and DNS configuration, then verifies disconnect and rollback.
The UI health indicators continue to report OS configuration only.

This gate targets Linux WireGuard with systemd-resolved. OpenVPN import, other
NetworkManager plugins and Windows system-owned IKEv2/L2TP/SSTP profiles have
different coverage. Windows routing and DNS traffic require a disposable Windows
peer and native acceptance. The fixture does not establish full-tunnel leak
protection or test Windows profile import.
