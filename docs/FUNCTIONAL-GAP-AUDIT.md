# Functional gap audit

## Current gate matrix — 2026-12-02

Status: **NOT READY**. READY FOR MANUAL QA means implementation and automated
gates are complete; it does not mean native GUI acceptance or production release.
The dated notes below are historical and must not override this matrix.
Latest exact heads/runs are recorded in [DEVELOPMENT-CONTINUATION.md](DEVELOPMENT-CONTINUATION.md).

| Module | Implemented evidence | Remaining mandatory gate |
| --- | --- | --- |
| SSH/SFTP | Console password/PAM/key/agent; graphical Files; file operations/queues/resume; strict host trust; bounded two-hop gateway fixtures; PTY teardown regression tests. | Finish combined source audit and final-head regression; native Windows/Arch GUI checklist remains NOT TESTED. |
| Direct RDP | IronRDP TLS/SPKI, NLA, input/frames/resize/clipboard, reconnect, cancelled saved-start and credential holder cleanup. | Final credential/session review and exact-head fixtures; native GUI NOT TESTED. |
| Direct VNC | X509 VeNCrypt/SPKI, frame/input/resize/clipboard/reconnect fixtures; ordered decoding; owned credential clone cleanup added. | New local remote-core patch CI and final lifetime review; native GUI NOT TESTED. |
| Vault | Windows Credential Manager fixture; private D-Bus/Secret Service integration; binding, lock/unlock/delete and cancelled starts. | Final-head regression and controlled-storage review; desktop keyring prompts/restart acceptance NOT TESTED. |
| VPN | Supported Windows system and Linux NM profiles; stale-state guards; bounded process groups/jobs; atomic import restrictions added. | Finish real NM import/rollback fixture; disposable traffic/DNS test; failure/cancellation/ownership review. Route/DNS presence is not traffic proof. |
| Dependencies | Stable RSA/Picky compatibility; cookie/libz-sys/url/Curve25519 patched; blocking RustSec/npm audits passed on 9e5e96a. | Review unsound/unmaintained warnings with source/feature evidence; repeat audit on final head. No ignores. |
| Packages | NSIS, Windows portable, DEB, Arch package/portable and SHA manifests; Windows/Arch install smoke. | New DEB smoke and dependency-license/source archive must pass; verify final-head artifacts and checksums. |
| Workspace/tools | Catalog, groups/favorites, tabs/splits, import/export, terminal controls and bounded diagnostics have existing unit/browser coverage. | Consolidated regression/source audit, then native manual checklist. |

Work order: repair new CI failures; finish VPN integration and traffic/DNS;
complete security/session audit; validate packages/notices; reconcile documentation;
then hand off one green candidate. Do not start redesign or release work.

## First QA candidate scope versus later releases

Required now: supported SSH/SFTP, direct RDP/VNC, OS Vault, supported system VPN
lifecycle/import, workspace/catalog/tools, safe cancellation and the five package
formats. Supported protocol/platform limits must be explicit, not disguised as PASS.

Existing optional features remain available and must not regress. Full SCP,
rsync, FTP/FTPS, Telnet, Serial, Mosh, X11/XDMCP, infrastructure integrations,
persistent unattended transfer scheduling and complete MobaXterm format parity
remain P1/P2 unless a later explicit requirement promotes them. Their roadmap
entries are retained. Rlogin/Rsh still require a security/product decision.
Signing, updater rollout, design and release are subsequent agreed stages.

## Historical audit — 2026-11-08


Baseline: `main` 3146142 (v0.7/v0.8 merged), draft PR #12 at 01305fd
(v0.9.0-alpha.0). This document lists implementation priorities before the
single operator-led native acceptance pass. A CI pass proves only the tested
automated scenarios; it does not prove desktop, protocol or security parity.

## P0 — required before a release candidate can be called feature-complete

| Area | Current evidence | Remaining gate |
| --- | --- | --- |
| SSH/SFTP security and recovery | Strict host-key checks, password/PAM console, graphical SFTP, bounded transfer queues and partial recovery have automated fixtures. Direct key-file choice is implemented for console and GUI Files, pending CI and native acceptance. | Native Windows/Arch acceptance; GUI Files through a gateway; safe multi-hop and auth/error coverage. |
| Desktop protocols | RDP uses an external client or separately deployed Guacamole gateway; VNC uses an external client or WSS gateway. | Embedded direct protocol/trust path or an explicit product decision to keep gateway dependency; clipboard/resize/reconnect and target certificate acceptance. |
| Secrets and storage | Catalog strips unknown secret fields; credentials are transient. | Audited OS vault/master-password policy, lock/unlock, migration and backup policy. Never put credentials in WebView storage. |
| System VPN | Existing OS-owned profiles can be listed and explicitly toggled. | WireGuard/OpenVPN/OpenConnect coverage per OS, profile lifecycle/status/errors and disposable route/DNS tests. No corporate profiles. |
| Packaging and trust | Windows/Ubuntu CI builds unbundled desktop binaries. | Installers/portable builds, complete dependency notices, update signing, native Windows/Arch install/uninstall and permission checks. |

## P1 — planned functionality still substantially open

| Area | Remaining gate |
| --- | --- |
| File protocols | SCP, rsync, FTP/FTPS with bounded transfers, TLS validation, collision policy and lab fixtures. |
| SSH advanced | Direct identity-file selection and loopback-only dynamic SOCKS5 forwarding are implemented, pending CI/native acceptance. ProxyJump chains, remote tunnels and X11 forwarding need explicit trust boundaries; current single-hop console jump is limited. |
| Other sessions | Telnet, serial, Mosh and X11/XDMCP with platform-specific capability/permission checks. Rlogin/Rsh need an explicit security decision. |
| Workspace/terminal | Catalog migrations and MobaXterm import, terminal clipboard/link/log controls, background transfer lifecycle, accessibility and visual review. |
| Network/infrastructure | Ping/traceroute process cancellation, cooperative TCP/port-check cancellation and manually downloaded result reports are implemented, pending CI/native acceptance. Blocking OS DNS and active TCP connect calls finish before cancellation takes effect. Proxmox, Zabbix and MikroTik need scoped API credentials, opt-in polling and disposable mocks. |
| Monitoring | Local read-only CPU/RAM/disk/network sampling is in this branch, explicitly opt-in. Remote monitoring, alerting and native acceptance remain open. |

## Verification rule

For each row: unit tests for validation, a disposable protocol/service fixture
for successful and failing operations, Windows and Ubuntu CI, and one combined
native Windows/Arch GUI acceptance at the end. Record actual protocol versions,
trust prompts, cancellation, reconnect and SHA256 for transfers. Unrun checks
remain **not tested**. Do not merge the final candidate or cut a release while
required gates are open.


### SSH remote forwarding review slice (2026-11-08)
The tunnel manager now offers manual remote (-R) forwarding to a fixed local
127.0.0.1 target, requesting remote 127.0.0.1 binding only, with a distinct
confirmation warning about sshd GatewayPorts server policy. It rejects
privileged remote ports and arbitrary local targets, and uses the existing
key/agent and host-key trust model. Rust loopback integration and browser
tests are added; CI and native Windows/Arch acceptance remain pending.


### VPN NetworkManager plugin control gate (2026-11-08)
Only WireGuard, OpenVPN and OpenConnect may be connected or disconnected from
NodeDesk on Linux, after user confirmation. Other NetworkManager VPN plugins
remain visible but read-only. The generic VPN type is no longer enough to
authorize actions, preventing accidental use of unsupported legacy plugins.
No credentials or service configuration are exported to the WebView.
Native Windows/Arch acceptance, profile lifecycle and route/DNS evidence
remain open.
