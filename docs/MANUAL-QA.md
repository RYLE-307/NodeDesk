# NodeDesk — Windows / Arch manual acceptance

Status: **NOT TESTED**. This checklist is for the final green QA candidate,
not permission to release. Use only disposable VMs, profiles, certificates,
accounts and keys. Do not use home, work, customer or production infrastructure.

## Record the candidate

Open the copy of this checklist in the companion notices ZIP for its branch HEAD, build checkout and CI run. Record artifact names, SHA256, OS/build or Arch package
versions, desktop/session (X11/Wayland), keyboard layout, display scale and
test-server versions. Run the same candidate on both platforms. Record each
case as PASS / FAIL / NOT TESTED with evidence; a CI pass is separate evidence.

Download artifacts from the exact candidate CI run:
Windows NSIS, Windows portable, Linux DEB, Arch package and Arch portable.
Each artifact must contain its SHA256 manifest and dependency-notice archive.
Verify hashes before installation. Unsigned preview warnings are expected;
do not disable system security globally.

## Installation and removal

Windows:

1. Verify the installer or executable:
   `Get-FileHash -Algorithm SHA256 -LiteralPath .\nodedesk.exe`
   Compare the full value with the included manifest (use the actual installer
   filename for NSIS).
2. Install NSIS as the intended normal user. Record install path, shortcuts,
   WebView2 prerequisite handling, and any elevation prompt.
3. Launch from shortcut, close, reopen; verify no extra console windows.
4. Uninstall using Windows Installed Apps. Verify executable/shortcuts removal.
   Check whether catalog/OS-vault records remain; uninstall must not silently
   destroy OS credentials or unrelated profiles.
5. Extract portable to a user-writable directory and run nodedesk.exe.
   Repeat with a path containing spaces and non-ASCII characters. Portable
   means no installer; WebView2 and supported OS tools are still prerequisites.
6. Close all sessions and the app; verify no NodeDesk-owned helper remains.
   Remove portable files only after processes exit.

Arch:

1. Verify `sha256sum -c SHA256SUMS-arch-package.txt` and portable manifest,
   adjusting only the path prefix if artifact extraction changed directories.
2. Install with `sudo pacman -U ./nodedesk-preview-*.pkg.tar.zst`.
   Confirm dependencies, desktop entry/icon and launch as a normal user.
3. For saved secrets, run the desktop's Secret Service provider. For VPN import,
   install NetworkManager and the required OpenVPN/OpenConnect plugin.
4. Extract portable into a fresh user directory and launch `./nodedesk`;
   inspect `ldd ./nodedesk` for missing libraries. Repeat on the intended
   X11/Wayland desktop and display scale.
5. Remove with `sudo pacman -R nodedesk-preview`. Verify executable and desktop
   entry removal; user catalog/vault records must not be silently erased.

Ubuntu/Debian supplementary smoke: verify DEB checksum, install with
`sudo apt install ./nodedesk_*.deb` (use actual filename), launch as normal user,
then run `sudo apt remove nodedesk`. CI install/uninstall is
automated evidence; desktop launch remains manual.

The DEB control field must be `Package: nodedesk`. Verify the installed files
`/usr/bin/nodedesk` and `/usr/share/applications/nodedesk.desktop`.

## Workspace and catalog

| ID | Procedure | Expected |
| --- | --- | --- |
| UI-01 | Create nested groups, SSH/RDP/VNC entries; edit names/endpoints; favorite and search. Restart. | Correct hierarchy/settings; no automatic connection. |
| UI-02 | Open several different sessions, switch tabs, split/unsplit and resize panels. | Correct session owns each view/input; no blank stale frame or cross-session input. |
| UI-03 | Use context menus and keyboard shortcuts, rename/move/delete a disconnected entry. | Confirmation where required; correct target affected. |
| UI-04 | Export catalog, inspect JSON, import/merge into a separate test profile; try malformed and oversized JSON. | No secrets; remapped IDs; invalid import makes no partial changes or connection. |
| UI-05 | Close a connecting tab, then immediately reopen the same entry. | Old completion cannot resurrect or delete the new session. |
| UI-06 | Paste multiline commands into a disposable local shell; try control/escape bytes. Copy selection. | Consent for multiline, dangerous controls rejected, only selected text copied. |
| UI-07 | Start/cancel diagnostics and local monitoring; export default and opted-in detailed reports. | Visible cancellation; defaults redact endpoints/raw output; polling stops on close. |

## SSH and graphical SFTP

Prepare a disposable OpenSSH server and two separate gateways with independent
host keys. Start with a private test known_hosts file/VM user. Keep fixture
data hashes and a saved copy of the test directory.

| ID | Procedure | Expected |
| --- | --- | --- |
| SSH-01 | Connect with password, wrong password, keyboard-interactive/PAM, then cancel an unanswered prompt. | Successful supported auth; clear failure/cancel; no hung child. |
| SSH-02 | Connect with unencrypted and encrypted keys in console; repeat via agent and GUI Files with supported key/agent flow. | Passphrase handled by OpenSSH/agent; no saved passphrase/key contents/path in catalog. |
| SSH-03 | Try unknown, changed and revoked host keys; wrong key only on second gateway. | Fail closed before password disclosure; no silent trust bypass. |
| SSH-04 | Connect directly, through one hop and two hops; try duplicate endpoints and a third hop. | Supported paths work; invalid chains rejected; each hop has independent trust. |
| SSH-05 | Disconnect while reading/writing, close PTY while process remains alive, reconnect rapidly. | Bounded cleanup, released locks, no zombie UI session. |
| FS-01 | List hidden/Unicode/space-named entries; mkdir, rename, delete test files/empty directories. | Correct directory only; confirmation; traversal/invalid paths rejected. |
| FS-02 | Upload/download one file and a multi-file queue; drag between panels. Compare SHA256. | Exact bytes, bounded queue, progress and completed/failed report. |
| FS-03 | Cancel mid-transfer, disconnect network, reconnect and resume the supported unfinished transfer. | No falsely completed file; safe partial recovery; final SHA256 matches. |
| FS-04 | Create destination collision, replace source/partial while paused, use symlink and inaccessible paths. | No silent overwrite, unsafe resume or writes outside intended destination. |
| FS-05 | Change endpoint/gateway/key during pending list/transfer; close Files tab. | Stale results discarded; old operation cancelled; destination binding retained. |

Encrypted selected keys may require loading into the SSH agent for GUI Files.
Queues are bounded, sequential and session-scoped; persistence of unattended
background jobs is not promised. Record limitations rather than claiming
general SCP/rsync/FTP parity.

## Direct RDP and VNC

Use disposable RDP with TLS/CredSSP/NLA and VNC with X509 VeNCrypt. Record
configured certificate identity/SPKI. Never accept a real server for testing.

| ID | Procedure | Expected |
| --- | --- | --- |
| DESK-01 | Correct and wrong credentials; unreachable server; reject unknown/wrong identity or pin. | Auth works only after trust checks; errors contain no credential values. |
| DESK-02 | Present a valid-CA certificate with the wrong configured pin; expired/untrusted/mismatched identity as applicable. | Enforced configured trust policy; no insecure fallback. |
| DESK-03 | Rapid full/partial image updates, scrolling and last-frame change followed by idle. | Ordered frames, correct final image, no old image after reconnect. |
| DESK-04 | Resize repeatedly, switch split/tab/fullscreen and display scale. | Correct framebuffer/input coordinates; unsupported server resize reported honestly. |
| DESK-05 | Keyboard layouts, modifiers, key release, mouse buttons, wheel and edge clicks. | No stuck modifiers; events confined to active focused session. |
| DESK-06 | Clipboard disabled, explicit enable/send/read, large and Unicode text, OS permission denial. | No unsolicited transfer; bounded text; visible failure. |
| DESK-07 | Drop network during connect and after auth; reconnect; cancel during Vault lookup/TLS; repeat rapid connect/close. | Bounded retries; no stale publication, surviving helper or session crossover. |
| DESK-08 | Use saved and explicit dummy passwords, close session/app, inspect logs/storage/export. | No plaintext marker in controlled persistence/logging; no claim of universal RAM erasure. |
| DESK-09 | VNC cleartext/TLS-anonymous subtype offer; X509Plain and X509Vnc. | Unsupported trust methods rejected; X509Vnc eight-byte password limit disclosed. |

Gateway Guacamole/WSS VNC are optional existing integrations with separate
server trust boundaries; they do not substitute for direct protocol results.

## Vault

| ID | Procedure | Expected |
| --- | --- | --- |
| VAULT-01 | Windows Credential Manager / Arch Secret Service: unlock, save, use, lock, attempt read, unlock, delete. | Correct backend; locked read denied; delete removes only test entry. |
| VAULT-02 | Change host/port/user/protocol or import a copy of the catalog entry. | Secret binding prevents reuse for a different connection. |
| VAULT-03 | Cancel connection while Vault retrieval is pending, then retry. | Cancelled result cannot later connect; retry succeeds independently. |
| VAULT-04 | Lock OS keyring, deny prompt, stop Secret Service, restart app. | Clear bounded failure; no insecure storage fallback. |
| VAULT-05 | Search exported catalog, WebView storage, logs and default diagnostic report for dummy password marker. | Marker absent. Do not attach real credentials to a bug report. |

## VPN

Use a clean disposable Windows/Arch VM with out-of-band console access.
Capture baseline routes, DNS, interface state and public egress using a test
server under the disposable fixture's control.

| ID | Procedure | Expected |
| --- | --- | --- |
| VPN-01 | List profiles without clicking connect; start/restart app. | Read-only discovery; no autoactivation. Unknown/unsafe protocols are read-only. |
| VPN-02 | Windows supported IKEv2/L2TP/SSTP; Linux WireGuard/OpenVPN/OpenConnect: connect/disconnect and wrong credentials. | Actual OS state agrees; failed attempts have clear recovery. |
| VPN-03 | Import valid private WireGuard/OpenVPN; monitor NM before/during/after import. | Autoconnect false and owner permissions exist at first publication; zero activation. |
| VPN-04 | Import wrong permissions, symlink, malformed/oversized file, duplicate name; concurrently add an unrelated profile. | Safe rejection/owned rollback; unrelated profile survives. |
| VPN-05 | Cancel during import/connect/disconnect; terminate helper parent with inherited stdout; stop manager during operation. | Bounded return; process tree ends; refresh required for uncertain OS state; no autoactivation. |
| VPN-06 | Verify exact effective routes with packet traffic and server counters; split tunnel and IPv4/IPv6. | Actual expected path, not merely a route entry. |
| VPN-07 | Query test DNS names through intended resolver; capture packets on tunnel and non-tunnel interfaces. | Correct query path and response; report any leakage. Presence indicators alone are not proof. |
| VPN-08 | Break handshake, DNS and route setup independently; retry and remove imported test profiles. | No silent success; baseline restored or explicit residual-state warning. |

No DNS/IP leak protection is claimed until the corresponding packet-level
tests pass. Missing resolvectl or unsupported DNS architecture must display
unknown, not a successful DNS assurance.

## Completion and bug report

Every required case needs an outcome on Windows and Arch or an explicit
platform-specific NOT APPLICABLE reason. Native GUI cases remain NOT TESTED
until the operator performs them. Stop on credential leakage, trust bypass,
unexpected activation, destructive file writes or a persistent process leak.

Bug template:

- Case ID / severity:
- HEAD / CI run / artifact / SHA256:
- OS / desktop / display scale / keyboard layout:
- Disposable server/protocol versions:
- Minimal steps:
- Expected / actual:
- Reproducible frequency:
- Recovery and remaining process/network state:
- Redacted logs/screenshot; no passwords, keys or production addresses:

After manual results, separately agree bug fixing, UI/UX work and release
preparation. No automatic merge, release, signing or redesign is authorized here.
