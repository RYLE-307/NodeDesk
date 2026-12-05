# NodeDesk development continuation

Updated: 2026-12-05. Work only on `feat/post-v0.9-roadmap`; draft PR #13.
The branch was fetched into the isolated `NodeDesk-rc` worktree because the
existing `NodeDesk` checkout has unrelated uncommitted work. Do not alter it.

## Current checkpoint

### 2026-12-05 — registry warning follow-up

The [audit job at d4178e2](https://github.com/RYLE-307/NodeDesk/actions/runs/47475865900/job/145535036875) reported 16 warnings. One was the registry yank for pin-project-lite 0.2.17, addressed by upgrading only that crate to 0.2.19. The other 15 are covered in the [P0 review](P0-SECURITY-REVIEW.md). Both frontend jobs passed 88 tests and the browser job passed 114 with two optional live infrastructure cases skipped. The source archive regression passed locally. Collect fresh RustSec, native protocol, package smoke and checksum evidence on the updated lockfile; use the exact-head checklist included in each artifact for Windows and Arch manual acceptance.

### 2026-12-05 — candidate source archive

[Run 47441663263](https://github.com/RYLE-307/NodeDesk/actions/runs/47441663263) at `5c4a9f724dcdbdd628bc42acef96fc8d7ea1aa2b` passed both frontend builds, browser and dependency audit. All three packaging workers passed the offline Unicode test and then encountered a source timestamp before the ZIP epoch while archiving actual dependencies. The source collector now clamps out-of-range ZIP timestamps. The fixture checks a pre-1980 file's archived timestamp and Unicode content. Verify the next full run and all five payloads and notice companions before engineering handoff. Native Windows and Arch acceptance remains pending.

### 2026-12-04 — session and dependency review

[CI 47439737024](https://github.com/RYLE-307/NodeDesk/actions/runs/47439737024) confirmed the recovered SSH/SFTP/Vault regressions on Windows and Ubuntu and native WireGuard activation. Its health fixture exposed iproute2's omission of the explicitly filtered device. The Arch notice collector exposed a worktree ownership mismatch. The branch now uses the command's kernel filter and fixes directory ownership only inside the disposable Arch job. [CI for 643b1c9](https://github.com/RYLE-307/NodeDesk/actions/runs/47440706740) follows the route fix and bounded terminal and clipboard queues.

See [P0 security review](P0-SECURITY-REVIEW.md) for target-specific warnings, the glib link check, the heapless APDU call path and the session/storage review. The companion now includes the release feature tree, resolved MPL sources, Git workspace notices and the manual checklist with its candidate identifiers. The private dual-stack traffic, peer-observed DNS, broken route/DNS, disconnect and rollback step passed at 643b1c9. Local frontend tests passed 88/88, production build and the expanded offline Cargo packaging test passed. Verify CI, peer-observed traffic/DNS, DEB and all five archives on the candidate commit before handoff.

### 2026-12-04 — resume after 5/7 on fbd74fd

[Run 47403554161](https://github.com/RYLE-307/NodeDesk/actions/runs/47403554161) passed Windows packaging, both frontend builds, browser tests and the dependency audit. Arch lacked Git during notice generation. The private NM job passed import/rollback and then failed activating the WireGuard profile. Install Git before Arch checkout, mount sysfs for the private network namespace and isolate NM configuration. Check the new activation diagnostics before claiming any traffic result. Recovered the three pending source files for SSH tunnel ownership, failed SFTP login cleanup and Vault locking. New native regressions require CI.

### 2026-12-04 — isolated WireGuard traffic gate (NOT READY)

The packaging checkpoint is `0a8b723` ([CI 47402860445](https://github.com/RYLE-307/NodeDesk/actions/runs/47402860445)).
Local frontend tests passed 87/87 and the production build passed. Added a private peer, system resolver,
IPv4/IPv6 packet checks, peer-side DNS observations and broken-route/DNS controls to the Ubuntu NM job.
Run evidence for this increment is pending. Continue the warning and cross-module audit and verify all five artifacts.

### 2026-12-04 — packaging repair (NOT READY)

- Starting head `fb52198`, [CI 46834340305](https://github.com/RYLE-307/NodeDesk/actions/runs/46834340305) 2/7. Browser and dependency audit passed. The disposable NM import/rollback passed on Ubuntu.
- Restored the locked direct npm notices and binary SBOM scope, made Cargo and source evidence decoding strict UTF-8, and added a miniature Cargo project regression on the packaging workers.
- Inspected the checksum-verified DEB from run 46828886803. It contained one package named `node-desk`, executable `/usr/bin/nodedesk`, and desktop entry `NodeDesk.desktop`. The old smoke required `nodedesk`. The Linux bundle now uses that package name and the existing preview desktop entry. The expanded smoke prints and verifies control fields, files, libraries and uninstall.
- Gate pending on the new commit. Next verify CI and artifacts, actual tunnel and DNS traffic, remaining advisory call paths and session lifecycle. Native Windows/Arch manual acceptance pending.

### 2026-12-02 — packaging evidence and consolidated QA checklist (NOT READY)

- Verified `9e5e96a5c3d93708e5e489baeaa02362cd82aad7` full run [46828886803](https://github.com/RYLE-307/NodeDesk/actions/runs/46828886803): 7/7 PASS, including Windows NSIS and Arch install/uninstall smoke. This is the last fully green baseline, not the current implementation head.
- `71dcdd1` run 46833136062: VNC credential changes compile and Rust tests pass Windows/Ubuntu/Arch; audit/frontend/browser passed. Ubuntu failed only in fixture cleanup: temporary NMClient was dropped before deleting its unrelated test profile. Commit `3fffe01e12d16d46e12b62207f8647c3d0f59e02` retains it for deletion. Production rollback already retains its client.
- Added per-platform dependency/license/source companion archives and SHA256; new DEB install/uninstall/dependency smoke. CI PENDING for these changes. Inventory contains build/test packages conservatively and API-reference evidence for remaining RustSec warning review.
- Replaced stale readiness headers with a current P0 gate matrix; preserved historical and P1/P2 roadmap content. Expanded MANUAL-QA.md with installation, protocol, lifecycle, security, VPN traffic/DNS and bug-report steps. All native GUI rows remain NOT TESTED.
- Next: verify current fixture and packages; inspect API-reference evidence for glib/heapless; implement disposable VPN actual traffic/DNS tests; finish comprehensive app audit. Do not stop merely because CI becomes green.
- Local runtime still unavailable; API branch contains authoritative changes. Local NodeDesk-rc is behind and has an older VPN prototype plus mirrored SSH edits; neighboring NodeDesk checkout is untouched. Reconcile only after preserving and inspecting its diff.

### 2026-12-02 — isolated import fixture follow-up (NOT READY)

- Includes VNC ownership commit `10ff0933346a71398c89e60df678ad544f6aeb2e`.
- Private NetworkManager fixture already verified first WireGuard publication, inactive state, file rejections and duplicate UUID rejection. It failed when constructing its second same-name/same-interface profile. The unrelated-profile fixture now has a distinct interface/name; helper also rejects pre-existing names before publication. Fixture preserves sanitized daemon diagnostics on failure and stops NetworkManager before its private D-Bus.
- Full CI for this combined increment PENDING; do not mark VPN import PASS yet. Previous head 9e5e96a run 46828886803 has 6/7 PASS with Windows installer still running at last observation.
- Next: inspect NetworkManager/credential compile results, fix regressions, then real isolated traffic/DNS, dependency warning reachability and packages/notices/manual-QA matrix. Local checkout remains behind with preserved older changes.

### 2026-12-02 — VNC credential ownership (NOT READY)

- Parent `d823ada6ae5f62522cbb904b2d7a8048f4232359` adds atomic VPN imports. Run 46832225082: Rust/SSH and Secret Service passed on Ubuntu, but the NetworkManager fixture failed while creating a second same-name test profile; investigate/fix before accepting this block.
- Vendored complete remote-core 0.35.3 from the already pinned DeskVNC commit with MIT/Apache licenses. Credentials now derives Zeroize/ZeroizeOnDrop, closing unguarded clone drops. Adapted field extraction; protected VNC challenge early errors and prompt validation password lifetimes. TLS/authentication policy unchanged.
- New clone/redaction regression plus existing protocol fixtures PENDING exact-head CI. No universal OS/TLS/WebView memory-erasure claim.
- Next: repair NetworkManager fixture, verify both increments, finish isolated traffic/DNS tests and dependency warnings/packaging/manual-QA gates.

### 2026-12-02 — atomic NetworkManager import restrictions (NOT READY)

- Parent `9e5e96a5c3d93708e5e489baeaa02362cd82aad7`; run 46828886803: frontend Windows/Ubuntu, browser, audit and Arch packaging PASS; Windows/Ubuntu desktop packaging still running at checkpoint. Both native Rust steps passed, including VPN inherited-stdout tests.
- Replaced import-then-restrict with offline libnm parsing and one AddConnection2 RPC carrying autoconnect=false, owner permissions and BLOCK_AUTOCONNECT. UUID allocated before helper launch; rollback checks ownership and deletes the inspected DBus object. No activation call.
- New dependency: system Python/PyGObject/libnm for Linux import; package requirements updated. Windows remains built-in profile management, not Linux file import.
- Added real private NetworkManager/DBus namespace fixture covering WireGuard/OpenVPN import, collision, file validation, inactive state and owned rollback. This increment PENDING CI. The fixture never accesses host connections or network namespace.
- Remaining: fix any fixture/API regressions; real disposable tunnel traffic/DNS tests, RustSec warning reachability, desktop credential audit, DEB smoke/licenses/notices and consolidated readiness documentation. Native GUI NOT TESTED.
- Local runtime still fails InitializeDefaultDrives; API commits are authoritative. Preserve old local VPN prototype and reconcile only after inspection; do not overwrite this implementation.

### 2026-12-02 — VPN subprocess lifecycle (NOT READY)

- Parent `ce2d5c9281416022ab5bd0948aaee91aa9971484` contains SSH reaper regression tests; run 46828335785 in progress.
- Security-lock head `7f7f0c8`: dependency-audit PASS in run 46827940354 (npm and RustSec). RustSec unsound/unmaintained warnings still need reachability review; a passing audit is not a complete security clearance.
- VPN subprocess commands now run in a POSIX group / Windows Job Object. Both leader completion and pipe EOF share the same deadline. Cancellation never joins a reader still waiting for inherited stdout. Cleanup signals the full group and uses bounded polling, never blocking wait.
- Uses maintained process-wrap 10.0.1 (Apache-2.0 OR MIT), default tracing disabled; all transitive package versions already existed in the lockfile. Registry checksum verified against crates.io index. Cargo --locked and cross-platform fixture tests must validate this increment.
- Added disposable test-binary parent/grandchild fixtures for inherited stdout timeout and cancellation on Windows/Linux. Imported-profile final status failure now rolls back the owned profile.
- This implementation supersedes the older uncommitted local command-group prototype. Do not blindly commit the local Cargo.lock/vpn.rs over this remote change; preserve then compare when local execution recovers.
- Remaining confirmed VPN blocker: import must set autoconnect=false and permissions before publishing to NetworkManager; the current import-then-restrict sequence still has an activation window. Real disposable route/DNS tests and packaging/manual checklist are still required.

### 2026-12-02 — SSH PTY teardown (NOT READY)

- Parent `7f7f0c8590bb2e7ebaa7fae0141bc610fcda85dc` adopts the patched Curve25519 lockfile; its full CI [46827940354](https://github.com/RYLE-307/NodeDesk/actions/runs/46827940354) is in progress.
- Ubuntu Rust/real SSH fixture and isolated Secret Service steps passed on `6e46623` in run 46827425167. That run's audit correctly rejected its old Curve25519 lock. These passes do not establish final-head readiness.
- SSH reader no longer calls blocking wait while holding the process mutex after PTY EOF. Polling releases the mutex; after a two-second grace it kills the child and bounds reaping to another two seconds. Tests cover exit status, EOF with a live process, and concurrent disconnect; new tests PENDING CI.
- Local runtime still hangs. Local NodeDesk-rc has pending VPN changes and mirrored SSH changes; remote branch is ahead of local git HEAD. Reconcile carefully; never reset away those edits. Unrelated NodeDesk checkout remains untouched.
- Temporary lock resolver removed after its output was reviewed and committed.
- Next: verify current native CI, then finish VPN process-tree cancellation/import safety, dependency warning reachability, packaging and final application audit. Native Windows/Arch GUI remains NOT TESTED.

### 2026-12-02 — patched Curve25519 lockfile (NOT READY)

- Parent `6e46623c5879159ec5edf40e52fa3dc907387a4f` contains RSA/Picky API fixes.
- Resolver run [46827425151](https://github.com/RYLE-307/NodeDesk/actions/runs/46827425151) PASS. Cargo changed only curve25519-dalek 5.0.0 to 5.1.0 and its registry checksum. Candidate lockfile SHA256: `17907b31185ef3106396185cd3676df20873975f35c53188db13153217713c10`.
- This commit adopts the generated lockfile; full native CI and vulnerability audit remain PENDING. No advisory suppression or TLS weakening.
- Parent full CI 46827425167 still in progress at checkpoint. Next: inspect native results, fix regressions, execute Secret Service fixture, then SSH/VPN lifecycle and the remaining acceptance gates below.

### 2026-12-02 — cryptographic API compatibility repair (NOT READY)

- Resume head: `9a54d4704ff0ed09a534b308cbf443a667ed5bc2`; CI `46394709507` 3/7 PASS, 4 FAIL.
- Picky requires RSA's explicit `pkcs1v15` feature and conversion of stable RSA's
  `Odd<BoxedUint>` primes. Conversion uses a zeroizing temporary vector.
- New RustSec RUSTSEC-2026-0620 affects curve25519-dalek 5.0.0; a read-only
  Actions helper resolves 5.1.0 and exports the candidate lockfile. Its output
  must be committed and full exact-head CI rerun; helper success is not readiness.
- Windows exec calls currently hang; Node REPL reports unusable CODEX_CLI_PATH.
  Local NodeDesk-rc contains uncommitted command-group VPN timeout/rollback
  changes from November 30. Preserve them; they are not yet tested or pushed.
- Secret Service fixture has not executed because compilation fails first.
- Next: commit resolved lockfile, repair any remaining RSA API incompatibility,
  verify Secret Service and all native jobs, then finish VPN/SSH process lifecycle,
  profile import autoactivation protection, final audit and manual-QA artifacts.


### 2026-11-30 recovery and security block — NOT READY

- GitHub head at resume: `36da7121203c9ddd4d1550c972d15ecaebc1b2eb`, PR #13 Draft.
  Run `45886017920`: frontend Windows/Ubuntu and browser PASS; native jobs FAIL
  because the clipboard fixture lost its explicit Duration import; dependency
  audit FAIL (cookie, libz-sys, url and rsa). Do not call this head green.
- Windows `NodeDesk-rc` was clean and fast-forwarded; unrelated modified
  `NodeDesk` checkout is untouched. Prior Linux scratch environment is unavailable.
  Its uncommitted security edits were reconstructed, not assumed to be saved.
- Cargo resolved cookie 0.18.3, libz-sys 1.1.33, url 2.5.9, rsa 0.10.0 and
  pkcs1 0.8.0. Vendored picky/sspi/winscard change dependency pins only;
  source provenance is in each NODEDESK-PATCH.md. Audit and native compatibility
  for this increment must pass CI before this vulnerability is considered closed.
- Restored isolated Linux Secret Service fixture (private D-Bus, fresh collection)
  and lock/unlock/read/delete/identity-negative test. This is pending CI, not PASS.
- Connector credential clones now erase owned secret buffers on Drop; regression
  test added. OS/WebView/third-party memory erasure is not claimed.
- Local npm ci failed with EPERM; native compilation still being checked.
- Next: finish exact-head security CI; fix all regressions; then VPN import
  autoactivation/rollback and cancellation, protocol teardown, final audit/QA docs
  and Windows/Arch unsigned artifacts. No release, merge, tags or redesign.

### 2026-11-26 desktop rendering, pending-start cancellation and dependency repair

- Verified parent `35b10ef9a383358e37e3a846badc61c56333430f`: [CI 45812083613](https://github.com/RYLE-307/NodeDesk/actions/runs/45812083613) passed 6/6.
- A replacement Linux runtime is available. Checkout clean at that parent before edits. Local frontend 87 unit tests and production build passed; five standalone Rust registry tests passed. Full Tauri Rust needs unavailable GTK/WebKit development packages. Local browser launch is unavailable (Playwright download 403; system Chromium wrapper has no binary). CI must verify browser and full desktop.
- Fixed ordered RDP/VNC rendering, including resize ordering and invalidation of pending decodes on close/reconnect. Queue bounds cause a visible disconnect instead of unbounded retention or silently corrupting rectangles. Removed RDP elapsed-time final-frame dropping.
- Native pending-start permits now serialize publication with disconnect/shutdown: a cancelled saved-credential lookup cannot later start a session. Tests cover cancel during lookup, retry, shutdown, and failed start. SSH reader cleanup now checks worker ownership before removing a reused ID.
- Updated Vite 7.3.7 to 7.3.8 for GHSA-p4f5-76q4-ffq7; local npm audit reports zero vulnerabilities. Added committed-lockfile npm/RustSec CI checks (no ignores) and Windows portable SHA256 manifest.
- New exact-head CI PENDING. Native Windows/Arch QA NOT TESTED; still NOT READY. Next: verify this CI, then complete protocol credential lifetime, isolated Secret Service and VPN lifecycle/import review and update the consolidated handoff documents. No real infrastructure, merge, tags or release.


## 2026-11-26 autonomous audit and session lifecycle repair

- Verified GitHub HEAD `1e031234900af38abb8ac6ebc72f2138b33c58cd`; PR #13 open and Draft.
- Baseline CI [45222040289](https://github.com/RYLE-307/NodeDesk/actions/runs/45222040289) passed all six jobs, including Windows NSIS install/uninstall and Arch package/portable smoke checks.
- Corrected a VNC registry race: an old disconnected worker must not remove a replacement connection under the same catalog ID. RDP cleanup now follows the same ownership rule and releases its reservation if spawning its worker fails.
- Added deterministic positive/negative registry tests for replacement, repeated cleanup, unrelated sessions and failed-start reservation release. New exact-head CI is PENDING.
- Local execution unavailable: PowerShell commands produced no output, and Node runtime returned `Managed execution requires a usable CODEX_CLI_PATH`. Local checkout status and tests are NOT TESTED. Changes made through GitHub API, only on the authorized branch.
- NOT READY. Further confirmed defects to address: RDP time-based frame dropping can lose the last image; asynchronous WebView frame decoding can reorder RDP frames/VNC rectangles. Continue code audit of SSH/SFTP, VPN, vault and dependencies.
- Existing memory-lifecycle gate remains open: IronRDP owns ordinary credential Strings. Do not relabel it as passed. Native Windows/Arch GUI and protocol acceptance remains NOT TESTED.
- Older appended entries below are history, not current verification status. Do not interpret their old PENDING statements as overriding the verified baseline above.
- Next: check CI for this commit, fix failures, then address ordered frame delivery and finish the P0 audit. Keep Draft; no merge, tag, release or real infrastructure.


### 2026-11-23 P0 VNC pointer bounds follow live server framebuffer — CI pending

- Latest verified parent 1bfdbfa91b7cf1fb903410a1b5b920ee634a15e4
  passed [CI 45209318441](https://github.com/RYLE-307/NodeDesk/actions/runs/45209318441)
  6/6; the preceding VPN route-family commit 30c9fb6 passed
  [CI 45208931701](https://github.com/RYLE-307/NodeDesk/actions/runs/45208931701)
  6/6.
- VNC pointer input now requires the current server-announced framebuffer
  dimensions. Input is disabled before the first size event and while
  reconnecting; dimensions are refreshed only by a valid DesktopResize
  event. Input no longer relies only on the library maximum size.
- Disposable Rust tests cover unknown/known viewport, edge coordinates,
  resize dimensions and invalid pointer masks. No external VNC endpoint
  or credentials used.
- Exact-head CI pending; native Windows/Arch GUI acceptance NOT TESTED.
  PR #13 remains Draft; no merge or release.


### 2026-11-23 P0 RDP per-session pointer bounds — exact-head CI pending

- Added a native per-session RDP size state, initialized from
  explicitly requested dimensions; accepted resize messages update
  state only when successfully queued.
- Mouse motion and press/release events are now bounded by the current
  native session viewport instead of an unrelated 4095x2159 limit.
  Unit cases cover first/last pixel, oversize and subsequent resize.
- No remote RDP host, credential, cert or VPN used; this remains a
  request-size input guard rather than remote-size acknowledgement.
- VPN route-family change at parent 30c9fb649d1e51ad2dc87341ad05f440fcad27fc
  had CI 45208931701 still running when this change was prepared.
- Exact-head CI pending; native Windows/Arch GUI acceptance NOT TESTED.
  Draft PR #13 only, no merge or release.


### 2026-11-23 P0 VPN route-family agreement — CI pending

- Parent HEAD 545e5baa33c1f1e977c992ac6cea38c75666a044
  passed CI https://github.com/RYLE-307/NodeDesk/actions/runs/45183677349
  6/6, including Windows/Ubuntu desktop, browser and Arch preview.
- Linux now collects NetworkManager IPv4 and IPv6 route-presence
  separately and compares them only with same-family kernel unicast
  routes on the exact interface. A route from the opposite address
  family alone no longer yields a false successful health status.
- Disposable Rust mock-ip tests cover family mismatch, matched
  family, missing device, empty route sets, invalid tool input.
- This does not prove actual traffic routing or exact CIDR matching.
  Exact-head CI pending, native Windows/Arch manual QA NOT TESTED.
  PR #13 Draft; no main edits, merge, release or real VPN access.


### 2026-11-23 P0 VPN exact DNS-link matching — exact-head CI pending

- Starting HEAD 0781239900613a9016127d8dfb64307761896402 passed [CI 44514986300](https://github.com/RYLE-307/NodeDesk/actions/runs/44514986300) 6/6, including disposable real second-hop SSH agent authentication on Linux.
- Fixed Linux VPN DNS false positive: the system resolver must report exactly the same IPv4/IPv6 DNS set on the NetworkManager profile's device, not merely any IP address on that link. Extra or missing DNS addresses yield false, unsupported/malformed formats yield unknown. No traffic or configuration is changed.
- Rust unit and fake-resolvectl tests cover reorderings, valid dual-stack, mismatches, extra DNS, malformed data and unsafe device names. This does NOT prove DNS leak prevention, real query routing or OS-specific native acceptance.
- Exact-head CI pending; native Windows/Arch manual QA NOT TESTED. PR #13 remains Draft, no main changes, merge or release.


### 2026-11-19 SSH forwarded-agent actual second-hop authentication — CI pending

- Parent HEAD `b1b1a305493a78bb3e50c8e60975325d6d41f4cd`
  passed [CI 44498239712](https://github.com/RYLE-307/NodeDesk/actions/runs/44498239712)
  6/6 (Linux disposable agent/sshd, native desktop Windows/Ubuntu,
  Arch build and Playwright).
- Extended the disposable Linux agent integration: an initial direct
  SSH session connects to loopback sshd:22229, then invokes a second
  isolated SSH client to loopback sshd:22230. The second client receives
  only a public-key identity with no private-key counterpart, strict
  host-key trust, batch mode and disabled password/PAM fallback.
- With agent forwarding **off**, the second authentication must fail;
  with forwarding **on**, it must sign via the forwarded agent and
  authenticate. This explicitly tests use of the forwarding capability
  for a second hop without ever exporting a private key.
- All fixture identities, processes and ports are ephemeral/local. Native
  Windows/Arch manual acceptance remains NOT TESTED. Exact-head CI is
  pending. Keep PR #13 Draft; do not change main or publish a release.


### 2026-11-19 SSH agent forwarding — disposable real-agent CI gate

- Fixed a Playwright expectation typo: the confirmed warning says
  `request authentication on your behalf`; previous run
  [44488081529](https://github.com/RYLE-307/NodeDesk/actions/runs/44488081529)
  failed only its browser job (the other five jobs passed). The
  corrected browser test is on HEAD since `728b8d627103f66c230a952584416610ec3bc40a`.
- Added a localhost-only Linux test using a dedicated disposable
  `ssh-agent -D`, the existing disposable client ed25519 key, pinned
  sshd host key and direct OpenSSH arguments. With forwarding off,
  the remote shell must observe `AGENT_ABSENT`; with forwarding on,
  remote `ssh-add -l` must succeed via the forwarded socket. No real
  machine or agent is contacted; test agent is killed after each run.
- Added explicit `AllowAgentForwarding yes` only to the isolated
  sshd fixture. Key/host-trust, consent, auth and jump-host restrictions
  remain unchanged. Exact-head CI is pending; native Windows/Arch GUI
  agent acceptance remains NOT TESTED.
- PR #13 remains Draft; no main merge or release.


### 2026-11-19 P1 SSH agent forwarding with explicit per-session consent — CI pending

- Previous HEAD `f37dad943d9f3e56b28dc3967fd8efb85fe0269c`
  passed [CI 44389514338](https://github.com/RYLE-307/NodeDesk/actions/runs/44389514338)
  6/6, including browser, Windows/Ubuntu desktop and Arch preview.
- Added opt-in direct SSH agent forwarding for key-only sessions, with
  a new per-session checkbox (default off) and an explicit warning
  before **each** connection. The setting is never persisted. Declining
  consent does not start SSH.
- The native command validates `kind=ssh`, `auth=key`, no jump host;
  rejects forwarding via SFTP/FilesAuth/local/auto/password or ProxyJump.
  Allowed requests change only OpenSSH `ForwardAgent` from no to yes;
  strict host-key trust and all other security flags remain unchanged.
- Rust policy tests cover the allowed and refused combinations; browser
  tests cover default-off, accepted/declined consent, repeated consent,
  password/jump invalidation and SFTP prohibition. No real SSH agents or
  endpoints used. CI exact-head and native Windows/Arch operator
  acceptance **PENDING/NOT TESTED**. See docs/V0.3-SSH.md.
- Leave draft PR #13 open; do not change main, merge or publish release.


### 2026-11-18 P0 resumed SFTP upload terminal EOF/metadata — CI pending

- Parent `7a06c737b2ff893b247204d739be0f504cc6170e`
  adds local source revalidation. Its CI was in progress when this
  checkpoint was written.
- Explicit upload-resume now requires EOF immediately after the
  full-file byte comparison, rechecks remote partial size/type/mtime
  and permissions against post-write metadata, and revalidates the
  original local source before standard no-overwrite SFTP v3 rename.
- Rust unit cases cover changed size, type, mtime and permissions;
  existing isolated OpenSSH and native Windows-adapter resume fixture
  tests must pass on exact HEAD. No real network destinations accessed.
- This reduces incomplete/changed remote upload publication but
  cannot guarantee atomicity against a concurrent server writer.
  Exact-head CI pending and Windows/Arch native manual QA NOT TESTED.
- Keep Draft PR #13, no main changes, merge, release or redesign.


### 2026-11-18 P0 SFTP upload source revalidation — exact-head CI pending

- Parent `bbb612614c89bc5169284262d2b9f3874ae52738`
  passed [CI 44384042236](https://github.com/RYLE-307/NodeDesk/actions/runs/44384042236)
  6/6 (browser, Windows/Ubuntu desktop and Arch preview).
- Fresh and resumed SFTP uploads now validate both the original open
  local source and its pathname before publication: regular file,
  original length/mtime, Unix dev/inode and Windows reparse attributes.
  Fresh uploads stop a newly grown source chunk before sending it.
- Added synthetic Rust tests for size modification, same-size file path
  replacement and symlink injection. The optional full-byte remote
  verification and all existing fixture tests remain unchanged.
- This narrows source mutation races but cannot provide an atomic
  local snapshot; timestamp-preserving edits or post-check modifications
  remain possible. Exact-head CI pending, native Windows/Arch GUI
  acceptance NOT TESTED. No production servers or credentials touched.
- Work only on draft PR #13 / feat/post-v0.9-roadmap; no main merge,
  redesign or release.


### 2026-11-18 P0 SFTP remote destination collision preflight — CI pending

- Added read-only `missing(final_path)` checks before writing the
  temporary upload and again immediately before standard SFTP v3 RENAME.
  A pre-existing target or failed metadata check refuses the transfer
  without creating its temporary remote file. Existing verified-resume
  already had two corresponding checks.
- Extended disposable Linux/OpenSSH and Windows native-SFTP tests with
  pre-existing destination collisions; they check original bytes remain
  unchanged and no new partial is created. Only fixtures are used.
- This narrows stale-listing and remote rename races; compliant SFTP v3
  servers reject RENAME into existing paths, but this cannot ensure
  atomic no-overwrite on a noncompliant or concurrently modified server.
- Parent `f989eea216de337737740a53856fa5de9a85c7fb`
  includes declared-size/EOF enforcement and codec negative tests.
  Its GitHub checks were not registered on inspection; exact-head CI
  remains **NOT RUN / UNCONFIRMED**, and native Windows/Arch operator
  acceptance remains NOT TESTED. Keep PR #13 Draft; no release or merge.


### 2026-11-18 P0 SFTP declared-size and EOF enforcement — exact-head CI pending

- Parent HEAD `8a315e8d4cc566d400fd9291253b68e345098d5e`
  passed [CI 44330832293](https://github.com/RYLE-307/NodeDesk/actions/runs/44330832293)
  6/6 across Windows/Ubuntu/Arch preview and Playwright.
- Fresh SFTP downloads now enforce LSTAT-declared file length **before**
  writing any DATA chunk: reject short EOF or oversized response, require
  EOF exactly after the expected length, and recheck remote file
  size/type/mtime before publication. Verified readback also requires EOF
  at its terminal offset rather than accepting an exact-length prefix.
- Ordinary downloads from a server that omits size are bounded to 16 GiB;
  verified downloads require a declared size before opening a partial.
  No remote shell, automatic transfers, overwrite, keys or server changes.
- Added Rust unit tests for zero-size/exact-size, short EOF, oversized
  DATA, integer overflow, empty chunk and unsized download limit.
  Normal isolated OpenSSH/Paramiko transfer fixtures remain CI gates.
  Exact-head CI PENDING; native Windows/Arch GUI acceptance NOT TESTED.
  See docs/V0.5-SFTP-GUI.md. Keep PR #13 Draft, main/release untouched.


### 2026-11-18 P0 private SFTP download partial identity check — CI pending

- Both ordinary and readback-verified downloads now re-inspect the
  private local partial immediately before final no-overwrite hard-link
  publication. Refuse missing/changed size, symlink, unexpected Unix
  inode/device/hard-link count or Windows reparse point, or modified-time
  mismatch. Verified resume already had similar checks.
- Rust disposable tempdir tests cover original, missing, replaced,
  symlink and hard-linked partials without network access.
- This narrows a local replacement race but does not provide an
  atomic file-descriptor-to-path binding across the last check and
  hard_link. Do not claim the remaining TOCTOU is eliminated.
- Parent HEAD `34b819bdb89db307ddf867e514005067a8599cd3`
  CI run 44330141381 passed frontend and browser at the check; desktop
  and Arch preview still pending. New exact-head CI pending.
- Native Windows/Arch manual QA NOT TESTED. PR #13 remains draft;
  main and releases untouched, no real servers used.


### 2026-11-18 P1 SFTP verified batch queues — exact-head CI pending

- Parent HEAD `73e27901b0966b3335acf5e2b4eaf4fbc500b0d2`
  passed [CI 44309875810](https://github.com/RYLE-307/NodeDesk/actions/runs/44309875810)
  6/6 (Windows, Ubuntu, Arch preview, browser).
- Extended explicit SFTP byte-by-byte readback from single files to
  selected multi-file queues. Every new queue captures its opt-in verify
  flag before requesting transfers, and each file is checked by the
  native readback implementation before no-overwrite publication.
- The flag stays fixed for retries and optional seven-day recovery.
  Recovery accepts only boolean values and defaults old v1 checkpoints
  without the flag to verification off. No automatic login, transfers,
  overwrites or persistence of credentials/contents.
- Node recovery tests cover enabled/disabled/legacy/malformed values;
  browser tests cover opt-in true on single and queued uploads and
  default-off behavior with mocked native IPC. Exact-head CI pending,
  native GUI acceptance on Windows and Arch NOT TESTED.
- PR #13 remains draft; no main change, merge, release or real servers.


### 2026-11-18 P0/P1 opt-in verified SFTP byte transfers — CI pending

- Added explicit, off-by-default single-file SFTP full-byte readback.
  Uploads compare the private remote partial with local source before
  publishing by v3 rename; downloads compare remote source against a
  private local partial before atomic hard-link publication. Miscompares,
  size/type/mtime changes, cancellation or timeouts prevent publication.
- Adds one full SFTP read and is bounded by the 120-second operation
  watchdog. Existing batch and verified-resume paths are unchanged.
- Rust negative chunk tests, positive isolated Linux/OpenSSH and
  Windows/Paramiko fixture paths, and a Playwright opt-in test added.
  Exact-head CI and native Windows/Arch QA PENDING / NOT TESTED.
  See docs/V0.5-SFTP-GUI.md.
- Previous HEAD `61608cb06ea65c6a974e6befe0637280b32f8a0b`
  [CI 44307245731](https://github.com/RYLE-307/NodeDesk/actions/runs/44307245731)
  had passed Windows/Ubuntu/browser tasks when observed, Arch pending.
- PR #13 stays Draft, no main merge, real server access, or release.


### 2026-11-18 P0 SSH/SFTP queued input lifecycle — exact-head CI pending

- xterm's session input queue used to check the session ID when keystrokes
  arrived, but not when queued `ssh_write` calls ran after an earlier
  pending write. The terminal now checks identity at execution time,
  drops stale chunks on disconnect/reconnect/close, and prevents a late
  failed write from overwriting a new session's status.
- A pure queue helper and Node tests verify pending/switch race, ordering,
  exact bytes, and recovery after rejected IPC. No real keyboard, server,
  password, or SSH connection used; SFTP/SSH auth behavior unchanged.
- Full exact-head CI and native Windows/Arch GUI acceptance are pending.
  See docs/V0.3-SSH.md; the preceding VPN consistency change is
  `75c0ad902d28a18eec56ea4d5067f590510453b4`.
- Keep PR #13 draft, no main edits, merge, release or redesign.


### 2026-11-18 P0 VPN health snapshot consistency — exact-head CI pending

- Added a second read-only OS VPN profile enumeration after the bounded
  route/DNS health inspection. The exact UUID must still refer to the
  same name, protocol, active state and control eligibility; disappearing,
  disconnected or replaced profiles fail closed with a refresh-required
  error instead of returning stale presence indicators.
- Pure Rust disposable-profile tests cover stable, missing, reused-ID,
  renamed, disconnected and changed-control-state observations. No real
  VPN profile, network route, server or credential was accessed.
- This protects only the snapshot consistency, not DNS leak safety or
  real traffic routing. Exact-head CI and native Windows/Arch QA remain
  pending. See docs/VPN-IMPORT.md.
- Previous P0 RDP/VNC preflight commit
  `957e53f66d6111866c0f8f678d16fd3d6ea6b86c` has
  [CI 44306579522](https://github.com/RYLE-307/NodeDesk/actions/runs/44306579522)
  still under verification. Leave PR #13 Draft, do not touch main or
  publish RC/stable.


### 2026-11-18 P0 native RDP/VNC saved-credential preflight — exact-head CI pending

- Starting HEAD `fdc340e8bdfe234e518dbb172702fea421e1dd3e`
  [CI 44305192468](https://github.com/RYLE-307/NodeDesk/actions/runs/44305192468)
  passed frontend Windows/Ubuntu, browser, Windows desktop when inspected;
  verify remaining Ubuntu desktop and Arch jobs before closing prior gates.
- The native RDP/VNC saved-password entrypoints now validate all public
  connection parameters and certificate pin **before** reading from Vault,
  and check the active-session registry before retrieving the password.
  The existing guarded connection path rechecks the ID after secret read,
  handling concurrent starts without constructing duplicate protocol clients.
- RDP public preflight covers endpoint, dimensions, pin and TLS key-logging
  policy. VNC covers endpoint, username, strict SPKI pin and key-logging.
  Rust unit cases and Node source regression tests verify rejection paths
  and prevent accidental Vault reads before preflight/duplicate checks.
- No real secret store, desktop server or VPN accessed. CI exact-head and
  native Windows/Arch GUI QA remain **PENDING/NOT TESTED**. See
  docs/DIRECT-RDP-SECURITY.md and docs/DIRECT-VNC.md.
- Keep PR #13 draft; no main edits, merge, release or design changes.


### 2026-11-18 P1 explicit catalog TCP batch diagnostics — exact-head CI pending

- Added a manually triggered, sequential batch of up to 10 selected
  catalog SSH/RDP/VNC endpoints to Network diagnostics, with a per-tab search
  over the catalog. Each target uses the existing bounded native
  `network_probe` command (DNS/TCP only); no SSH/RDP/VNC login, background
  polling or saved scan state is introduced. Requires a confirmation warning
  about real TCP requests before any network activity.
- Cancellation revokes the current operation through `network_cancel`,
  stops scheduling further targets, discards late results and preserves
  only transient status UI. Endpoint requests contain host and port only,
  never account names, password fields, tokens or pins.
- Node tests verify strict selection caps, stale IDs, forbidden fields
  and invalid endpoints; browser tests use disposable mocked IPC and
  check opt-in, sequential requests, cancellation and no secret leakage.
- Native Windows/Arch acceptance remains **NOT TESTED**; exact-head CI
  pending. See docs/NETWORK-CATALOG-BATCH.md.
- Existing selected catalog export blocks remain in this branch. Keep PR #13
  draft; no real infrastructure, main merge or release.


### 2026-11-18 P1 CAT-05 selected catalog export — exact-head CI pending

- Starting HEAD `ae0e40a7aa2fa39d589aa78410972a628c97fc32` has
  [CI 44303121609](https://github.com/RYLE-307/NodeDesk/actions/runs/44303121609);
  confirm its final conclusion before closing the VPN DNS gate.
- **Bulk edit → Export selected** serializes only selected endpoints
  (up to 50) and the necessary parent groups to a local NodeDesk JSON
  download after separate confirmation warning about sensitive addresses.
  No password, private key, token, RDP certificate pin or other unrecognized
  fields are included. Every exported group/connection ID is regenerated
  to prevent accidental association with OS-Vault secrets even with a
  replacement import; the existing Merge flow works unchanged.
- Pure Node tests cover hierarchy, exact field allowlisting, fresh IDs,
  rejected/stale/duplicate inputs and source immutability; Playwright covers
  cancelled and accepted downloads, retained selection and absence of
  unrelated sessions. No real services or secrets were used.
- Exact-head CI and native Windows/Arch GUI acceptance remain **PENDING**;
  no main merge, PR release or redesign. See docs/CATALOG-BULK.md.


### 2026-11-18 P0 Linux VPN resolver evidence — exact-head CI pending

- Starting HEAD `577b6334aa892cf5c67c8723b81e1fc5f0af1818`
  passed [CI 44297897391](https://github.com/RYLE-307/NodeDesk/actions/runs/44297897391)
  6/6 across Windows, Ubuntu, Arch and browser.
- Linux VPN health no longer treats NetworkManager's DNS values as
  sufficient evidence. It now requires a matching systemd-resolved
  `Link N (device)` response with parsed DNS IP addresses for the device
  tied to the exact active VPN UUID. Missing/malformed resolver evidence
  reports unknown rather than asserting DNS works; no NetworkManager DNS
  is absent. Static scripts never execute shell-supplied data.
- New Rust parser and fake-resolvectl executable tests cover matching link,
  wrong link, absent/invalid values, missing executable, unsafe device
  and fixed argument shape. All use disposable local data; no real VPN,
  DNS service or network target accessed.
- This is per-link resolver **presence evidence**, not proof of DNS queries
  traversing the VPN, routing domains or privacy/leak properties.
  Native Windows/Arch QA remains **NOT TESTED**, exact-head CI pending.
- PR #13 stays Draft; no main changes, merge, release or redesign.


### 2026-11-18 P0 native Vault-to-RDP/VNC credential handoff — CI pending

- Parent HEAD `75ec48c21926a1f5f788adcbf42dbd88166aa4a1`;
  [CI 44295827654](https://github.com/RYLE-307/NodeDesk/actions/runs/44295827654)
  had passed browser, frontend Windows/Ubuntu and Windows desktop as of this check;
  Arch and Ubuntu desktop still running.
- Both direct saved RDP/VNC connectors formerly turned the native
  Vault's `Zeroizing<String>` into an unmanaged `secret.to_string()`
  before invoking their public command. Changed to move the protected
  buffer directly into private guarded connection helpers. Explicit
  Tauri password IPC signatures remain unchanged, and newly received
  secrets are wrapped immediately on entry.
- Node source-regression tests guard against reintroducing an unnecessary
  clone. Rust unit/disposable desktop tests and Windows/Ubuntu/Arch builds
  are required before claiming this HEAD tested.
- This is a concrete **copy reduction**, not full IronRDP/VNC/OS memory
  erasure proof. Native GUI acceptance remains **NOT TESTED**. No real
  credentials or servers involved.
- Keep draft PR #13, don't touch main or publish release.


### 2026-11-18 P0 RDP/VNC duplicate-session credential lifetime — CI pending

- On duplicate session ID or registry lock failure, the direct RDP/VNC
  entrypoints previously constructed password-bearing protocol objects
  before refusal. IronRDP's `Config` holds a plain String that was
  dropped without a guaranteed wipe. The entrypoints now wrap the incoming
  password in `Zeroizing<String>`, acquire and inspect the session registry
  first, then create the library config only when the ID is accepted.
- No changed network policy, trust prompts, session IDs or vault secret IPC.
  Existing duplicate, lifecycle and disposable TLS/CLIPRDR test suites
  remain part of the Windows/Ubuntu/Arch CI gate.
- Incomplete third-party secret-copy audit remains an explicit RC blocker.
  Native GUI QA **NOT TESTED**. No production target or credentials used.
- Previous VNC VeNCrypt auth-buffer HEAD
  `87cf684c2d59e3cafb00b9864bc42ce86c23e093` has a separate
  exact-head CI run; check it and this new final HEAD before marking green.
- No changes to main, draft PR #13 remains unmerged; no release or redesign.


### 2026-11-18 P0 VNC VeNCrypt async auth-buffer cleanup — exact-head CI pending

- Parent HEAD `4d417fbdc6336f7bc3a29e085a929413bdf6ceb4`
  removed the saved-secret read IPC and repaired Playwright bulk-edit
  selector; its full CI must be checked before closing.
- In the vendored VNC VeNCrypt X509Plain path, the serialized
  username/password message previously used a normal `Vec<u8>` that was
  explicitly zeroized only after awaiting the TLS write. A cancelled write
  future could drop it before the wipe. The message now uses
  `Zeroizing<Vec<u8>>` across `write_all`, so normal completion,
  failures and cancellation all run zeroization on Drop.
- Added a Rust unit test for the exact bounded fixture wire representation
  and for the RAII-protected return type; existing disposable TLS/SPKI
  handshake tests must still pass. No real server or credential used.
- This closes one **specific** VNC secret-copy risk, not the complete
  RDP/VNC third-party memory audit. Native Windows/Arch GUI QA remains
  **NOT TESTED**. See docs/DIRECT-VNC.md.
- Next: check exact-head CI; continue open P0/P1, no main merge or release.


### 2026-11-18 P0 Vault secret read IPC removal — exact-head CI pending

- Starting branch HEAD `df2bc5626fc94b164995bb689f954392056d5a7a`
  failed only browser job in [CI 44292520192](https://github.com/RYLE-307/NodeDesk/actions/runs/44292520192):
  Playwright strict selector for **Favorite selected** also matched **Unfavorite selected**.
  All five other Windows/Ubuntu/Arch jobs passed. Corrected selector with
  `exact:true` in the same block.
- Closed a concrete stored credential exposure: removed `vault_get`
  from Tauri's command registration and implementation, removed Vault GUI
  **Reveal** (formerly returning credentials to WebView), and updated the
  browser fixture to assert that no reveal UI or read call is available.
  Saving/checking/deleting credentials is unchanged. Native RDP/VNC
  retrieval remains target-bound and does not return stored secrets over IPC.
- No real credentials, servers, profiles or keyring used during this block.
  Exact-head CI and Windows/Arch native GUI vault acceptance are **NOT TESTED**
  until confirmed; RDP/VNC library memory-copy cleanup remains open.
- Next: check full exact-head CI, continue P0 security and P1 by bounded
  functional blocks. PR #13 remains draft; do not merge or release.


### 2026-11-18 P1 CAT-04 bounded bulk catalog editing — exact-head CI pending

- Added explicit bulk selection (maximum 50 connections) with group move
  and favorite/unfavorite operations. Each operation requires confirmation,
  performs a single atomic catalog update and preserves existing IDs,
  host addresses, usernames, protocols, pinned RDP certificates, Vault links,
  open tabs and other catalog entries. No network connections are initiated.
- A strict pure helper rejects stale/duplicate selections, invalid
  destination groups and unsupported actions. UI selection is transient,
  reset when bulk mode is exited and cleared after successful persistence.
- Node and Playwright fixtures cover allowed, denied and canceled paths;
  native Windows/Arch acceptance remains **NOT TESTED**, exact-head CI
  **PENDING**. See docs/CATALOG-BULK.md.
- Previous HEAD `dc0ce9acc83c68abf765dc85642ccaad3032a856`
  had 5/6 CI jobs passed; Ubuntu desktop was still running when this
  checkpoint was created. Verify both runs.
- Continue other P0/P1 per roadmap; no main changes, PR merge, release,
  production server connections or visual redesign.


### 2026-11-18 P1 OpenSSH config bulk import — CI pending

- Added explicitly triggered **Import SSH config** action to the catalog.
  It uses existing safe `ssh_config_preview` backend and imports only
  validated Host alias, HostName, port and username. No private key paths,
  passwords, proxy commands or SSH configuration execution is imported.
- Imported records are appended through `mergeCatalog` with entirely new
  UUIDs, so they cannot automatically reuse saved OS Vault credentials.
  Existing sessions/settings remain. A confirmation shows the count;
  repeat imports append duplicates. Missing User needs manual editing.
- Pure Node and Playwright test fixtures cover normal, invalid, duplicate
  and secret-like preview data. No real user SSH config, remote server,
  credentials or VPN profiles accessed. Exact-head CI and native GUI
  acceptance are pending. See docs/SSH-CONFIG-IMPORT.md.
- Parent terminal TXT export HEAD `e55d1aed823333090935496c8e4dab36728fed43`
  CI should be checked before closing its corresponding gate.
- Continue P0/P1 functions, keep draft PR #13 open; no main merge or release.


### 2026-11-18 P1 explicit terminal scrollback TXT export — exact-head CI pending

- Verified prior HEAD `d3e7ca10e40585fdcc8834472b1a3ce760db41a6`
  [CI 44282098198](https://github.com/RYLE-307/NodeDesk/actions/runs/44282098198)
  passed 6/6 on Windows, Ubuntu, Arch and browser.
- Added a user-initiated **Export TXT** action in terminal toolbar.
  It reads rendered xterm scrollback on demand (never input keystrokes),
  requires explicit confirmation warning about sensitive output and
  starts a local download. No background logging or automatic network upload.
- Export is bounded to the most recent 4096 buffer lines / 512 KiB UTF-8.
  Soft-wrapped lines are joined. Older lines are omitted first and
  truncation is disclosed at the beginning of the resulting file. The
  filename is generic and does not include a remote host or username.
  Missing scrollback produces no file.
- New Node tests cover Unicode byte limits, wrap handling, bounds and
  empty history; Playwright checks the no-download/no-autostart path.
  Exact-head Windows/Ubuntu/Arch CI and native Windows/Arch GUI acceptance
  remain pending. See docs/TERMINAL-LOGGING.md.
- Next: inspect exact-head CI, repair failures, then progress further P0/P1
  protocol functionality. Leave PR #13 Draft; no real servers, merge or release.


### 2026-11-18 P1 transient command snippets — CI pending

- Starting HEAD `40821289022f14a8b7795e6cf28f3cef1711930b`
  passed [CI 44262296992](https://github.com/RYLE-307/NodeDesk/actions/runs/44262296992)
  6/6 on Windows, Ubuntu, Arch and browser.
- SSH and local-shell terminals now offer a transient, explicit-confirm
  one-line command snippet. It inserts text into the active PTY with **no
  Enter**. Nothing auto-executes or persists. The dialog warns that a
  launched SSH process does not guarantee the password/MFA prompt is over.
- Validation rejects control/bidi, multiline and overlong input.
  Session identity is checked before writing. Unit and browser fixture
  coverage were added; full exact-head CI and native acceptance remain
  pending. See docs/TERMINAL-SNIPPETS.md.
- This is partial P1 snippet tooling, not macros or multi-execution.
  Next: check CI, fix failures, continue other P0/P1. PR #13 stays draft.


### 2026-11-18 P1 conservative MobaXterm .mxtsessions import — pending exact-head CI

- Parses local Windows-1252 MobaXterm bookmark exports, reading only the
  documented SSH (type 0), RDP (type 4) and VNC (type 5) endpoint fields.
  Folders in SubRep are mapped to NodeDesk group hierarchy.
- Unsupported sessions including Telnet, SFTP-only and other types are skipped
  and counted. No advanced SSH options, shell commands, proxy configuration,
  client key paths, passwords, tokens, redirections or clipboard policies
  transfer. Import never executes source content or connects to a host.
- Requires explicit confirmation with supported/skipped counts, appends to
  existing catalog through its safe-merge rekeying, and preserves current
  sessions and preferences. Invalid/no-supported source fails closed.
- Node parser and Playwright regression tests were added. Exact-head CI and
  native Windows/Arch GUI acceptance remain pending. This is partial CAT-03,
  not full MobaXterm feature parity. See docs/MOBAXTERM-IMPORT.md.


### 2026-11-18 P1 safe catalog merge implementation — pending exact-head CI

- Starting feature-branch HEAD `c1b20c782162a2146d4be6c8cdfc7ac3490aa54e`
  passed [CI 43580616023](https://github.com/RYLE-307/NodeDesk/actions/runs/43580616023) 6/6.
- Added an explicit non-destructive **Merge catalog** operation alongside
  the existing replacement import. It appends validated NodeDesk JSON
  groups/connections and leaves current connections, settings, tabs and recent
  items unchanged. Nested group references are remapped independently.
- Every imported group/connection receives a new unique ID, including on
  an imported ID that previously existed in this catalog. This prevents
  accidental association with saved OS-Vault credentials after an import.
  All imported unknown fields (including secrets) are stripped by the
  existing catalog decoder. No import ever starts a network connection.
- Explicit confirmation explains that a repeated merge creates duplicates.
  Invalid input, ID collisions or capacity overflow fail atomically.
  Node unit and Playwright scenarios were added; **exact-head CI and native
  Windows/Arch GUI acceptance remain pending**.
- This is one partial CAT-02 backup/restore usability increment, not a
  MobaXterm-format importer or proof of complete migration support.
- Next: inspect exact-head CI, repair failures if any; continue remaining
  P0 (VPN lifecycle, SSH/SFTP, RDP/VNC secret audit) and P1 per roadmap.
  Maintain PR #13 Draft; no main merge or release.


### 2026-11-14 Linux VPN kernel route verification awaiting CI

- Code starting HEAD `9e76439` on `feat/post-v0.9-roadmap`, PR #13 Draft.
  The previous VPN cancellation code HEAD `bc8b288` passed
  [CI 43579493521](https://github.com/RYLE-307/NodeDesk/actions/runs/43579493521)
  6/6. No real VPN or production network was accessed.
- Active Linux VPN route evidence now checks both NetworkManager's active UUID
  and installed unicast routes on its exact interface. A missing `ip` tool,
  ambiguous device, malformed output or timeout becomes unknown rather than
  a false positive. A disposable `ip` fixture tests matching, mismatched,
  invalid and unavailable device/tool paths. DNS is still a presence check;
  neither field proves actual traffic or DNS path correctness.
- Local frontend unit tests 53/53, production build, Rust syntax and diff
  checks passed. Linux semantic Rust tests and browser/Windows/Arch builds
  require exact-head CI; local MSVC linker remains unavailable.
- Native Windows and Arch verification remains **NOT TESTED**; see
  [MANUAL-QA.md](MANUAL-QA.md). Next: verify CI, then continue VPN lifecycle
  gaps, SSH/SFTP and P1 work.

### 2026-11-14 VPN connect/disconnect cancellation verified

- VPN code HEAD `bc8b2884f950d0c589279e5aa1299b4b085fc7da` on
  `feat/post-v0.9-roadmap`, PR #13 Draft. Its [exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/43579493521)
  passed **6/6**, including disposable Linux manager, browser cancellation,
  Windows/Ubuntu/Arch Rust and packaging jobs. Starting HEAD was
  `50d7c9e3dd86b4740861eb29dabffce815cf8588`; its
  [exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/43449814026)
  passed 6/6. Working copy was clean before this block.
- Connect/disconnect now has an explicit cancellation path for NetworkManager
  and Windows rasdial. A cancellation signal ends a pending process, keeps the
  serialized mutation lock until the worker exits and tells the operator to
  refresh because the OS may already have changed state. The UI exposes a
  Cancel button only for the running action. No real profile was used.
- Added disposable Linux manager and Playwright cancellation scenarios.
  Local frontend unit tests 53/53 and production build passed. Rust source
  parsed; local Rust linking is unavailable without MSVC `link.exe`.
  Local Playwright server did not start; exact-head CI ran the browser
  test and Windows/Ubuntu/Arch Rust suites successfully.
- Native Windows/Arch acceptance is tracked separately in
  [MANUAL-QA.md](MANUAL-QA.md). It remains **NOT TESTED**. Next code work:
  improve VPN route/DNS evidence and remaining
  lifecycle; continue SSH/SFTP and P1 without waiting for physical QA.

### 2026-11-13 Packaging smoke work pending exact-head CI

- Current pushed HEAD `68e52752a82fb9e404a10947f4f2b777ee0295af`
  on `feat/post-v0.9-roadmap`; PR #13 remains Draft.
  [Exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/43447421986)
  passed **6/6**: Windows/Ubuntu/Arch Rust and desktop jobs, browser and
  frontend. Windows NSIS and Arch package/portable disposable smoke checks
  passed. No native GUI or installer acceptance was performed.
- Windows preview CI now verifies the NSIS checksum and runs a silent install
  and uninstall in a unique disposable runner directory, checking executable
  placement and removal. Arch CI already has package/portable checks. This
  Windows gate passed on a disposable runner. Native Windows/Arch installation
  remains **NOT TESTED**.
- VNC credential-copy change HEAD `b6cc9e7ba3db213402818169cc50c0dd7cd47ecd`;
  [CI](https://github.com/RYLE-307/NodeDesk/actions/runs/43446814706) passed
  **6/6**, including Windows/Ubuntu/Arch Rust and the disposable VNC fixtures.
  The previous `bc9adb6` [CI](https://github.com/RYLE-307/NodeDesk/actions/runs/43446339054)
  failed compilation because the interactive credential path still referenced
  a removed local variable; `b6cc9e7` repairs that path.

### 2026-11-13 VNC credential-copy reduction pending CI

- Following the verified RDP code HEAD `a2044be`, the native VNC builder now
  wipes the password on validation errors and moves it into the core without
  an extra clone. The vendored prompt path avoids cloning a stored password
  when it cannot satisfy the selected authentication method. Existing
  disposable VNC tests and exact-head CI are required for these changes.
- This does not establish complete VNC secret zeroization: the pinned
  `remote-core` credentials and other transient library copies are ordinary
  strings. Review them before claiming the memory-safety release gate.

### 2026-11-13 RDP disposable handshake repair awaiting exact-head CI

- RDP code HEAD `a2044becf3b29ada43d2132d2dfdddaedf114aa6` on
  `feat/post-v0.9-roadmap`; PR #13 remains Draft. [Exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/43444560444)
  passed **6/6**: Windows/Ubuntu/Arch Rust and desktop builds, browser and
  frontend, and Arch disposable package smoke. The prior [CI](https://github.com/RYLE-307/NodeDesk/actions/runs/43441413560)
  compiled on Windows, Ubuntu and Arch, and frontend/browser jobs passed, but
  two new RDP integration tests failed during capability negotiation.
- The disposable server's no-display handler advertised a 0x0 desktop. The
  client correctly rejected it before clipboard or reconnect could execute.
  `a2044be` replaces that handler with a fixed 800x600 display producing no
  image updates. The pinned CredSSP clipboard roundtrip and forced reconnect
  fixture now pass on Windows, Ubuntu and Arch CI. Native OS clipboard and GUI
  acceptance are still untested.
- `c7f9894` added both disposable pinned CredSSP fixtures and reduced one
  NodeDesk-owned password copy. `309fe40` added Arch portable integrity and
  disposable install/uninstall smoke checks. `79df843` and `8fe529a` repaired
  test feature and lockfile compilation. Local Rust execution remains blocked
  by absent MSVC `link.exe`; Rust syntax and `git diff --check` passed.
- Next: continue VNC transient credential cleanup, VPN lifecycle,
  SSH/SFTP, packaging and P1. Native Windows/Arch GUI, RDP clipboard/reconnect
  and package install acceptance remain **NOT TESTED**.

### 2026-11-13 RDP protocol fixtures and Arch package smoke test in progress

- Fixture and package commits `c7f9894` and `309fe40` were pushed. Their
  [CI](https://github.com/RYLE-307/NodeDesk/actions/runs/43440056652)
  failed Rust compilation on Ubuntu and Windows because the test-only
  `ironrdp::core` re-export was disabled by the explicit feature list.
  Enabling IronRDP's `core` feature fixes the missing import, `AsAny` macro
  and `IntoOwned` trait errors; this repair is pending exact-head CI.
- Last verified parent HEAD `a4b7ff5de593871f7b4610112755a558c04487ff`;
  its [exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/43391658978)
  passed 6/6. Current pushed code HEAD is `309fe4026f172defe89a8a0357e38aece616c046`;
  its Rust fixture CI failed as noted above. PR #13 is Draft.
- RDP fixture work adds a pinned disposable hybrid/CredSSP server with
  an in-memory CLIPRDR text exchange in both directions and a separate
  transport-loss/reconnect fixture. NodeDesk-owned passwords are wiped on
  failed configuration validation and moved into IronRDP without an extra
  application clone. IronRDP's own retained/copying `String` lifecycle is
  still open. The fixtures have **NOT YET RUN** because the first Rust
  compilation failed; local MSVC `link.exe` is absent. Exact-head
  Windows/Ubuntu/Arch CI is required after the feature repair.
- The packaging workflow change verifies Arch portable
  archive checksums and a disposable package install/uninstall in the CI
  container. It does not replace native Arch installation acceptance.
- Resume: inspect `git status`; commit/push the IronRDP feature repair;
  inspect only failed CI logs and fix failures. Native Windows/Arch RDP GUI, clipboard, reconnect
  and package acceptance remain **NOT TESTED**.

### 2026-11-13 VPN import rollback provenance fix pending CI

- Current code HEAD `a4b7ff5de593871f7b4610112755a558c04487ff`
  on `feat/post-v0.9-roadmap`; PR #13 remains Draft. Its
  [exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/43391658978)
  is in progress. The prior RDP clipboard policy [CI](https://github.com/RYLE-307/NodeDesk/actions/runs/43390076840)
  passed 6/6. The VPN import test fix [CI](https://github.com/RYLE-307/NodeDesk/actions/runs/43387378022)
  also passed 6/6. No native Windows/Arch GUI or installation acceptance was run.
- A before/after profile diff can include a profile created concurrently by
  another application. The import now parses NetworkManager's returned UUID
  under a fixed C locale and requires it to match the one new profile.
  Restriction and rollback use only that UUID. A cancelled or failed importer
  without a trustworthy UUID leaves any uncertain temporary profile for manual
  OS review; NodeDesk must never delete an unrelated system profile.
- Disposable mock `nmcli` now returns the import UUID; malformed and ambiguous
  outputs are rejected. Exact-head CI and native Arch race acceptance are
  pending. See `docs/VPN-IMPORT.md`.

### 2026-11-13 Direct VNC credential lifetime follow-up pending CI

- Vendored VNC layer wipes the reconnect-held password on teardown, the
  interactive answer held for retry on prompt teardown, the prior saved answer
  before replacement, and the X509Plain local password after making the
  already-wiped wire buffer. A unit test checks that the reconnect holder is
  emptied. This reduces retained copies but does **not** prove every transient
  `String` in the VNC library is wiped; that release gate remains open.
- Local Rust formatting parser and diff checks pass; semantic compilation and
  disposable protocol tests require exact-head CI because MSVC `link.exe` is
  unavailable here. Native Windows/Arch clipboard and GUI remain **NOT TESTED**.
- Also pending in the next push: direct RDP terminal error cleanup. Do not
  claim RDP clipboard/reconnect or VNC memory cleanup complete from compilation.

### 2026-11-13 Direct RDP Windows clipboard policy awaiting CI

- Pushed HEAD `97e6442ecc589c8c60a0da574fbf7463fb95579f`; [exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/43390076840)
  is running. The checkpoint commit `6d51f5c` preceded the RDP code commit.
- The code after VPN import configures IronRDP's native Windows clipboard with
  file transfer disabled when the user enables clipboard. The upstream default
  enables file streaming with the same toggle. Linux's native clipboard path
  is unchanged. See `docs/DIRECT-RDP-SECURITY.md`.
- Rust syntax and diff checks passed; local Windows semantic compilation is
  blocked by missing MSVC `link.exe`. Windows/Ubuntu/Arch exact-head CI is
  required. This closes only the Windows clipboard file-transfer consent gap;
  text roundtrip, reconnect, all password-copy wiping, and native Windows/Arch
  GUI acceptance remain **NOT TESTED**. Resume by checking CI on the pushed
  RDP HEAD and fixing any failure before continuing those gates.

### 2026-11-13 Linux VPN import, exact-head CI in progress

- VPN import code HEAD: `004f6ed3aed2a752fe4e9f859afbc10204341b74`
  on `feat/post-v0.9-roadmap`; PR #13 remains Draft. Import commits are
  `37d48a7`, `4551288` and the Rust test ownership fix `004f6ed`.
  [Exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/43387378022)
  is in progress. The previous run `43385204338` failed Ubuntu/Arch Rust
  compilation because a disposable test moved `args_file` before reusing it;
  `004f6ed` fixes that compile error. Windows/Ubuntu/Arch Rust and Playwright
  passed; Windows desktop packaging is still running. Do not claim 6/6 until
  that last job passes.
- The initial import [CI](https://github.com/RYLE-307/NodeDesk/actions/runs/43384419463)
  passed 6/6. On `004f6ed`, five jobs including Arch packaging passed;
  Windows desktop packaging is still running.
- Linux NetworkManager WireGuard/OpenVPN import uses private local files,
  temporary import, exact UUID verification, user-only access restriction,
  autoconnect disable, shared action serialization, cancellation and
  best-effort rollback. Rust mock CLI tests cover validation, argument shape,
  conflicts, cancellation and unavailable manager. Frontend unit/build and
  Playwright passed before the test fix; repeat exact-head CI for all platforms.
  See `docs/VPN-IMPORT.md`.
- Native Arch import/rollback, secret-agent behavior, brief pre-restriction
  autoactivation, route/DNS, and Windows VPN creation remain **NOT TESTED** or
  open. RDP clipboard roundtrip/reconnect/password lifecycle, VNC password
  cleanup, SSH/SFTP native acceptance, packaging native acceptance and P1
  remain open. The subsequent RDP change disables Windows clipboard file
  transfer pending exact-head CI. Next: finish exact-head CI, fix failures,
  then direct RDP clipboard/reconnect and credential lifecycle.
- Resume: `git status --short --branch`; fetch CI jobs for run `43387378022`;
  inspect only failed logs. Commit this checkpoint after a verified outcome,
  push, then continue direct RDP work without repeating the repository audit.

### 2026-11-13 Linux VPN import security follow-up awaiting exact-head CI

- Import implementation commit `37d48a7a96dbc3f7cbb7c7136c72c25add513b40`
  pushed on `feat/post-v0.9-roadmap`. Its [CI](https://github.com/RYLE-307/NodeDesk/actions/runs/43384419463)
  passed frontend/browser and Arch Rust tests at this update; Windows/Ubuntu
  Rust and desktop packaging were still running. Do not call this 6/6 yet.
- Local follow-up requires the source file to be private to its owner,
  exercises fixed `nmcli` modify/delete arguments and invalid-user/UUID
  rejection with a disposable executable, and adds a browser error case.
  Local frontend production build, Rust syntax parsing and diff check passed.
  Rust semantic compilation remains CI-only because MSVC `link.exe` is absent.
- Next: commit/push follow-up, verify exact-head CI, fix failures. Native Arch
  import, secret-agent behavior, auto-activation, route/DNS and rollback under
  OS races remain **NOT TESTED**. Then return to RDP clipboard/reconnect and
  password lifecycle, VNC cleanup, remaining VPN/SSH/SFTP/packaging P0.

### 2026-11-10 Linux VPN file import awaiting verification

- Last pushed HEAD before this block: `bb7d7db291ef35165524985d9db5209e54413631`
  on `feat/post-v0.9-roadmap`. Its [exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/42774801803)
  passed frontend/browser and Rust tests on Windows/Ubuntu/Arch at this
  update; desktop package builds remained in progress. PR #13 is Draft.
- Added explicit NetworkManager import for existing WireGuard `.conf` and
  OpenVPN `.ovpn` files. The native backend checks absolute regular files,
  refuses symlinks/oversize/unsupported types, imports temporarily with fixed
  `nmcli` arguments under the shared VPN mutation guard, rejects conflicting
  or active additions, restricts autoconnect and access to the current user,
  discards command output, and relists OS profiles. Cancellation kills the
  import process and attempts rollback of only one newly observed UUID.
  The UI clears the file path and never reads config content. NodeDesk does
  not request connection; NetworkManager auto-activation in the short import
  interval remains a native acceptance gate. See `docs/VPN-IMPORT.md`.
- Disposable Linux fixture tests validation and a mock `nmcli` executable;
  Playwright checks confirmation and IPC without config content. Local Rust
  compilation remains blocked by absent MSVC `link.exe`; exact-head CI is
  required. Local frontend 53 unit tests and production build pass; local
  Playwright did not start its WebServer and was stopped. Rustfmt parsing and
  `git diff --check` pass. Native Arch import, NetworkManager secret agent, routes/DNS and
  Windows profile creation are **NOT TESTED** or unimplemented as stated in
  the VPN document.
- Resume: finish frontend unit/build, Rust formatting/diff check; commit,
  push, inspect exact-head Windows/Ubuntu/Arch/browser CI and fix failures.

### 2026-11-10 direct RDP certificate pin enforcement awaiting CI

- Last pushed HEAD before this block: `477b46946822ac192f46e16d5795691204e58676`
  on `feat/post-v0.9-roadmap`. Its [exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/42773996036)
  passed frontend/browser and Rust tests on Windows/Ubuntu/Arch at this
  update; desktop packages were still running. PR #13 remains Draft.
- Direct RDP now forwards the saved leaf-certificate SHA256 pin to native
  IronRDP for both transient and Vault credentials. Invalid pins fail before
  connection. Vendored `ironrdp-tls` at pinned upstream revision with a narrow
  verifier patch so the callback rejects a changed certificate even if a CA
  validates it. Without a pin, strict system CA and host-name validation
  remains. See `docs/DIRECT-RDP-SECURITY.md`.
- The disposable hybrid CredSSP/framebuffer/mouse fixture uses its generated
  certificate pin. Added wrong-certificate/malformed-pin Rust test and browser
  pin handoff test. Local frontend unit tests (53), production build and
  formatting passed. Local Rust compilation is blocked by missing MSVC
  `link.exe`; all Rust changes require exact-head CI.
- Still open: direct RDP clipboard round trip, native reconnect acceptance,
  guaranteed wiping of all IronRDP password copies, native Windows/Arch GUI
  acceptance **NOT TESTED**. VNC native GUI and upstream password wiping also
  remain open. Continue P0 VPN and SSH/SFTP after these.
- Resume: `git status --short --branch`; commit/push this RDP pin block;
  inspect exact-head CI, fix failures; then continue remaining RDP gates.

### 2026-11-10 direct VNC fixture repair and native Vault handoff

- Branch `feat/post-v0.9-roadmap`; last pushed HEAD before this repair:
  `132efa25586ad57ed2e1a1fba804ea9d601a0c45`.
  [Exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/42770991213)
  passed frontend/browser and Windows/Ubuntu builds, but VNC Rust fixture
  failed on Windows/Ubuntu/Arch. The test shut the client down immediately
  after queueing input, before the fixture could read it. Reconnect fixture
  passed on all three systems. This change waits for server-observed input
  before shutdown; exact-head CI must confirm the repair.
- Added native Vault handoff for direct VNC. The UI offers explicit use of a
  saved credential; the backend reads only an unlocked VNC record bound to
  exact id, host, port and username. No saved password crosses WebView IPC.
  Added browser contract and Rust identity/lock tests. Local frontend unit
  tests (53), production build, Rust formatting and diff check passed. Local
  Rust linking remains unavailable without MSVC `link.exe`. This change is
  not yet verified by CI.
- Open gates: complete exact-head CI, live resize with disposable server,
  upstream password zeroization, and native Windows/Arch GUI acceptance
  **NOT TESTED**. Continue direct RDP memory/clipboard/reconnect, VPN and
  remaining P0/P1 after VNC verification. Do not merge, tag or release.
- Resume: `git status --short --branch`; run frontend unit/build locally;
  commit and push this repair; inspect exact-head CI jobs and only failed logs.

### 2026-11-10 direct VNC resize fixture in progress

- Repair/Vault commit `3cd3f4fe3bbc4f6cbc069e777fb189b11b12bfc1`
  pushed. [Exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/42773333004)
  passed frontend, browser and Rust tests on Windows/Ubuntu/Arch at this
  update; desktop packages were still running. Do not claim 6/6 yet.
- Added an ExtendedDesktopSize advertisement to the disposable X509Plain
  fixture and an assertion for the resulting SetDesktopSize request. This
  local change is **NOT YET TESTED by CI**. Finish Rust formatting and diff
  checks, commit/push and require exact-head Windows/Ubuntu/Arch CI.
- Native Windows/Arch VNC GUI, all library password copies zeroized and
  live server interoperability remain open release gates.

### 2026-11-10 direct VNC implementation awaiting exact-head CI

- Repair commit `95217a606093e3516de8f290c03984231658fbae` pushed;
  [exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/42770041989)
  passed Rust tests on Windows, Ubuntu and Arch plus browser/frontend. At
  this update Windows/Arch desktop packaging was still running.
- The next test change extends the disposable X509Plain fixture to check
  keyboard, pointer and clipboard in both directions and adds a two-connection
  reconnect fixture with a pinned generated certificate. Rust formatting
  passed; these additions are **NOT YET TESTED by CI**.

- Initial direct VNC commit `53df38289ec9c57a5195d9997c3a32aae8d18d8f`
  was pushed. Its [CI](https://github.com/RYLE-307/NodeDesk/actions/runs/42769204972)
  passed browser/frontend, but Rust compilation failed on Ubuntu and Arch
  (and Windows Rust test) on two local type errors: Tauri event error type
  inference and construction of non-exhaustive `image::Limits`. Both are
  fixed in the next commit. No protocol fixture ran in that CI.
- The same repair adds resize requests from the embedded view and prevents a
  duplicate session from spawning before the active-id check. Local frontend
  build and 53 unit tests passed; new Rust CI is still required.

- Branch `feat/post-v0.9-roadmap`; last verified pushed HEAD before this block
  `cabd6ede50bea3b4b04f77c3397a5dd461c5970a`. Its
  [exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/42681820162)
  passed 6/6, including Windows release/NSIS, Ubuntu desktop, Arch preview,
  browser and frontend. PR #13 remains Draft.
- Added native RFB/VeNCrypt client with X509Vnc/X509Plain only. Vendored
  DeskVNC `vnc-core` at `e80c515d94c5d91ec16f3bdb4439ed83c949437f`
  with MIT/Apache licenses, patched to reject cleartext/anonymous subtypes
  and verify the exact TLS SPKI pin before any password exchange. Added
  rectangle PNG framebuffer, keyboard/mouse, resize request, opt-in text
  clipboard, bounded reconnect/disconnect, UI and disposable loopback
  X509Plain positive/wrong-pin fixture. See `docs/DIRECT-VNC.md`.
- Local frontend tests: 53 passed; production build passed. Rustfmt and
  locked dependency resolution passed. Local Rust compilation is blocked by
  absent MSVC `link.exe`; the new Rust code and disposable fixture require
  Windows/Ubuntu/Arch CI before this block can be called verified.
- Open VNC gates: exact-head CI and fixture result; native Windows/Arch GUI
  acceptance **NOT TESTED**; clipboard round trip, resize and reconnect
  with a disposable server need dedicated coverage; password zeroization in
  every upstream library copy is unproven. Do not call VNC complete yet.
- Open RDP gates: guaranteed password zeroization in IronRDP, saved pin
  enforcement, clipboard round trip and reconnect native acceptance.
- Next: fix any VNC CI failures; add positive/negative disposable VNC
  clipboard/resize/reconnect checks; then finish RDP, Vault, VPN and remaining
  P0/P1 from roadmap. Do not merge, tag or release.
- Resume commands: `git status --short --branch`, `git rev-parse HEAD`,
  `npm test`, `npm run build`, `cargo test --locked --manifest-path
  src-tauri/Cargo.toml` in CI; inspect exact-head Actions jobs and their
  failing logs only.

### 2026-11-09 Vault to direct RDP native handoff (verification pending)

- Working branch `feat/post-v0.9-roadmap`; last pushed HEAD before this block
  `99c379bcc8555d68d608ded2ce4b761c845253a5`, with
  [exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/42680015865).
  Its disposable CredSSP/framebuffer/mouse test passed on Windows, Ubuntu and
  Arch. Windows/Arch release packaging was still running at this update.
- Added opt-in saved credential path from unlocked OS vault directly into the
  native IronRDP connector, bound to exact connection id, protocol, host,
  port and user. The saved secret is never returned to WebView for this path.
  Missing, changed or locked credentials fail before connection. Added Rust
  identity/lock test and browser UI contract test.
- Local frontend unit tests (52) and production build passed. Rust formatting
  passed; local Rust compilation remains unavailable without MSVC `link.exe`.
  This change requires exact-head Windows/Ubuntu/Arch and browser CI.
- Direct RDP still requires native GUI acceptance and memory zeroization in
  IronRDP; certificate pin and clipboard round-trip are not complete.
- Direct VNC remains next. The inspected DeskVNC `vnc-core` at
  `e80c515d94c5d91ec16f3bdb4439ed83c949437f` can negotiate cleartext
  VeNCrypt Plain and its TOFU path reports an unknown certificate after
  authentication. It must be restricted to certificate-verified X509 modes
  before use; do not integrate it unchanged. No real VNC host was contacted.
- Resume: inspect exact-head CI after commit; fix failures; implement direct
  VNC only with identity verification before password; then finish RDP/VNC
  acceptance, VPN and remaining P0/P1. Keep PR #13 Draft.

### 2026-11-09 disposable direct RDP framebuffer and input verification

- Working branch: `feat/post-v0.9-roadmap`. Last pushed HEAD before this block:
  `34e0825672a95f80044837c2c34cb983c1b123bb`. Its
  [exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/42676930307)
  has passed Rust tests on Windows, Ubuntu and Arch, browser tests, and
  frontend jobs; Windows release packaging was still running at this update.
- The local-only IronRDP hybrid fixture now sends a 2×2 bitmap and records a
  client mouse event. Its test requires CredSSP connection, a decodable
  framebuffer and server-observed input before success. No real host is used.
- Verification for this new test: Rust formatting passed; local Rust compile
  remains unavailable because MSVC `link.exe` is absent. Exact-head CI after
  commit is required. Windows/Arch native GUI acceptance remains NOT TESTED.
- Next: repair any CI failure, then implement direct VNC with server identity
  checked before password; keep direct RDP memory wiping, certificate pinning,
  clipboard round-trip and reconnect acceptance open until independently tested.
- Resume: `git status --short --branch`; inspect the newest exact-head Actions
  run; `npm test`; `npm run build`; `cargo test --locked --manifest-path
  src-tauri/Cargo.toml` on CI; keep PR #13 Draft.

### 2026-11-09 direct RDP implementation in progress (CI repair)

- Branch `feat/post-v0.9-roadmap`; last verified pushed HEAD before this work
  is `c938076`. Its [exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/42581103542)
  passed 6/6, as did [VNC CI](https://github.com/RYLE-307/NodeDesk/actions/runs/42580735514)
  and [RDP/NSIS CI](https://github.com/RYLE-307/NodeDesk/actions/runs/42580185235).
- Reviewed IronRDP's published `ironrdp-client 0.1.0`: its `ironrdp-tls`
  verifier unconditionally accepts certificates. Do **not** use that release
  for direct RDP. The current implementation pins upstream revision
  `b553ed4315655d9003e37d7bcae13a029405b845`, which exposes explicit
  `CertificateValidation::Strict`, and sets CredSSP on while disabling the
  legacy TLS login path.
- Added an IronRDP direct client backend with bounded framebuffer PNG events,
  keyboard/mouse input, resize, bounded automatic reconnect and close on tab
  or window teardown. The UI never writes the password or frame to WebView
  storage. Saved SHA256 pins fail closed because the new path does not yet
  enforce an additional pin. The existing Guacamole and external modes stay
  available.
- Initial direct-client commit `92bdfc6` is pushed. Its [CI run](https://github.com/RYLE-307/NodeDesk/actions/runs/42612441172)
  found a React StrictMode test failure and a Rust compile failure: IronRDP's
  `run()` future is not `Send`, and a test local shadowed the config function.
  The current change fixes the mount cleanup, runs IronRDP on a dedicated
  current-thread Tokio `LocalSet`, releases input on blur/view-only, and adds
  Arch `cmake` prerequisite. Its exact-head CI is pending. Local frontend unit
  tests (52) and production build passed; Rust formatting completed, but local
  Rust compilation is blocked by absent MSVC `link.exe`. Do not call this path
  verified until Windows, Ubuntu, Arch and browser CI pass.
- Repair commit `f57753425b67bc44e22858da9b57a5ef5c0c2d79` is pushed;
  [CI 42613611254](https://github.com/RYLE-307/NodeDesk/actions/runs/42613611254)
  has passed browser, both frontend jobs and Ubuntu desktop; Arch and Windows
  desktop were still running at the time of this checkpoint update.
- The clipboard commit adds common physical keys, exact pointer
  coordinates on mouse button events and an explicit per-session opt-in for
  IronRDP's native OS clipboard backend. Clipboard stays disabled by default;
  enabling it permits the remote machine to read/change the OS clipboard.
  Browser fixture checks default off and opt-in, and Rust config test checks
  the redirection property. Real clipboard exchange on Windows/Arch remains
  **NOT TESTED**. The pinned IronRDP revision stores the password in a regular
  String and does not promise memory wiping; this remains an open security
  gate, even though it never enters persistent WebView storage.
- Clipboard commit `be571194d1b557b9015960c8d3e41e9b779311d1` is pushed.
  [CI 42615017352](https://github.com/RYLE-307/NodeDesk/actions/runs/42615017352)
  found a Rust **test-only** method resolution error in the clipboard property
  assertion on Ubuntu. The follow-up uses `PropertySet::get` directly and
  requires a new exact-head CI. Browser and both frontend jobs passed.
- Test repair commit `e79f6de66828a4483809763744b6a09fced9e238`
  is pushed. [CI 42615689103](https://github.com/RYLE-307/NodeDesk/actions/runs/42615689103)
  passed **6/6**: browser, both frontend jobs, Ubuntu and Windows desktop,
  and Arch preview including the Windows release build and package checks.
- Commit `2d5e59f66fce86f53341a79076243e89e6deed0a` adds a disposable
  loopback TLS peer with a generated self-signed certificate and verifies
  IronRDP's strict verifier refuses it. Its [CI 42672251014](https://github.com/RYLE-307/NodeDesk/actions/runs/42672251014)
  is still running. The current uncommitted follow-up uses IronRDP's own
  server API as a disposable loopback **CredSSP hybrid** fixture, with an
  exact-certificate callback solely inside the test. Production config has
  no callback and continues to require platform trust. The fixture checks
  authentication/connection, not a native GUI or full clipboard exchange.
- Disposable server fixture commit `86fa1dc05348434b5783b351b781cc8d1c509226`
  is pushed. [CI 42673727810](https://github.com/RYLE-307/NodeDesk/actions/runs/42673727810)
  failed the new CredSSP integration assertion on Ubuntu and Arch (82 other
  Rust tests passed). The local follow-up now records sanitized fixture-only
  connection/termination diagnostics and checks that the server task stayed
  alive before connect. Do not treat this integration as passed; fix the
  specific handshake/fixture defect and rerun exact-head CI.
- Diagnostic commit `6bfe3ab1c543a5bd190835bf01b97f33528919df`
  is pushed. [CI 42674925257](https://github.com/RYLE-307/NodeDesk/actions/runs/42674925257)
  identified the actual fixture defect: IronRDP's `NoopDisplay` advertises
  0×0, which the client correctly rejects after CredSSP during capability
  exchange. The local fix supplies an 800×600 disposable display handler;
  rerun the fixture on Windows, Ubuntu and Arch. This failure does not show a
  production RDP regression.
- Display fixture fix `7bb58adca91a0f8dd9ce01de702133b70c4fb7e2`
  is pushed. [CI 42676326639](https://github.com/RYLE-307/NodeDesk/actions/runs/42676326639)
  stopped before Rust tests because the newly direct `async-trait` dev
  dependency had not been reflected in Cargo.lock. The follow-up updates only
  the lockfile; run exact-head CI before assessing the display fixture.
- VNC library review: `madeye/rv` accepts anonymous TLS subtypes; DeskVNC's
  `vnc-core` rejects them but its trust-on-first-use flow can authenticate
  before showing an unknown-certificate prompt. Do not bind NodeDesk secrets
  to that flow without a strict CA-or-pin gate before VNC authentication.
  Native RDP against a disposable Windows server, clipboard, certificate
  error UX and Windows/Arch GUI acceptance remain **NOT TESTED** or incomplete.
- Next: finish direct RDP CI, add disposable TLS/CredSSP fixture and native clipboard acceptance,
  then direct VNC, vault binding and remaining P0/P1. Never use real servers.

### 2026-11-09 VPN route/DNS presence increment (CI pending)

- Previous VNC commit `85a30fc` is pushed; its [exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/42580735514)
  must be checked before declaring that increment verified.
- Added an explicit read-only VPN health query for a selected OS profile.
  NetworkManager reads only active profile route/DNS fields by UUID. Windows
  reads interface route/DNS presence through fixed PowerShell cmdlets with
  the profile alias passed as an environment value. Only booleans or unknown
  reach the WebView; no route, DNS address, profile secret or raw command
  output is returned. Inactive profiles report unknown.
- UI starts at Not checked and clears evidence on refresh or mutation. Browser
  fixture verifies no automatic query, profile-ID-only IPC, and reset.
  Windows unit fixture shadows all network cmdlets; no real VPN is touched.
- Local 52 frontend unit tests and production build passed. Rust and browser
  for this increment need CI; local Rust cannot link because MSVC `link.exe`
  is absent, and local Playwright WebServer has not started in this environment.
- **VPN-01 remains open:** presence of routes/DNS is not path correctness,
  DNS leakage, split-tunnel policy or traffic proof. Real profile lifecycle,
  native Windows/Arch acceptance and packet-level checks remain NOT TESTED.

### 2026-11-09 VNC gateway clipboard increment (verification pending)

- Previous RDP/NSIS commit `c8c3b33` is pushed. Its [exact-head CI](https://github.com/RYLE-307/NodeDesk/actions/runs/42580185235)
  has passed Windows/Ubuntu frontend, browser, Windows/Ubuntu desktop and
  Windows package preview; Arch preview is still running at this checkpoint.
- The existing noVNC WSS viewer now exposes per-session opt-in clipboard only
  after an authenticated RFB connection. Receiving remote text never writes
  to the OS clipboard automatically. Copy and send are separate actions;
  sending requires confirmation and is disabled in view-only mode. Shared
  validation bounds text to 64 KiB UTF-8 and rejects control/bidi characters.
  Disconnect or tab teardown clears the retained remote text.
- Local frontend unit tests (52) and production build passed. Browser coverage
  checks clipboard controls are absent before VNC authentication with a
  disposable mocked WSS failure. Full RFB clipboard exchange and native
  Windows/Arch acceptance remain NOT TESTED. No real VNC endpoint was used.
- **VNC-01 remains open:** the viewer requires an operator WSS/RFB proxy;
  direct TCP, RFB identity acceptance, reconnect and native acceptance remain
  unimplemented or untested. Next priority is direct native desktop clients
  or a documented gateway deployment with disposable end-to-end fixtures;
  then VPN route/DNS lifecycle evidence.

### 2026-11-09 RDP gateway clipboard increment (verification pending)

- Current branch: `feat/post-v0.9-roadmap`; prior HEAD `9136c0a` is pushed.
  Its [CI run](https://github.com/RYLE-307/NodeDesk/actions/runs/42579427080)
  passed browser, Windows/Ubuntu frontend, Ubuntu desktop and Windows Rust,
  but Windows packaging failed because `prepare-nsis.ps1` found an already
  populated Tauri NSIS directory. The current increment removes that exact
  checked workspace cache and fetches checksum-verified NSIS tools anew.
- The existing Guacamole RDP viewer now offers per-session opt-in text
  clipboard. Remote text requires an explicit copy; sending local text
  requires a separate confirmation. UTF-8 is bounded to 64 KiB and control
  characters are refused. Clipboard data is cleared on disconnect. A mock
  Guacamole protocol browser test covers opt-in, oversized text and teardown.
- Local frontend: 52 unit tests and production build passed. Browser test
  web server has not started in this local environment; CI must run it.
- **RDP-01 remains open:** this still requires a separately deployed
  Guacamole gateway. Direct embedded RDP, target certificate trust, NLA,
  native input/clipboard/resize/fullscreen/reconnect acceptance on Windows
  and Arch remain NOT TESTED or NOT IMPLEMENTED as appropriate.
- Next: push this increment, require exact-head CI, then implement a native
  IronRDP client path. Do not call the gateway viewer direct RDP.

### 2026-11-09 OS vault implementation (automated verification passed)

- Branch: `feat/post-v0.9-roadmap`. Vault code commit `790ba7c` and test fix
  `4094943` are pushed; this checkpoint has its own later documentation HEAD.
- Native backend uses Windows Credential Manager or Linux Secret Service via
  keyring 3.6.3. It starts locked, exposes explicit unlock/lock, bounded
  put/has/get/delete, binds each record to exact catalog target fields, and
  refuses plaintext fallback. App/window close locks the application gate.
- Vault UI has uncontrolled password inputs, explicit temporary reveal,
  deletion and no WebView storage writes. Catalog export remains secret-free.
  See `SECURE-VAULT.md` for migration and threat boundaries.
- Local frontend: 51 unit tests passed; production build passed. Playwright
  discovered the browser test but could not start its local WebServer here.
  Local Rust check cannot link build scripts because MSVC `link.exe` is absent.
- [First vault CI](https://github.com/RYLE-307/NodeDesk/actions/runs/42578000205):
  browser failed on an ambiguous **test selector**, fixed by `4094943`.
  [Exact-head CI at `4094943`](https://github.com/RYLE-307/NodeDesk/actions/runs/42578381253)
  passed 6/6: Windows/Ubuntu/Arch Rust and desktop builds, browser, Windows
  disposable Credential Manager roundtrip and preview packages.
- A disposable Windows CI Credential Manager roundtrip test has been added;
  Linux unit tests use an in-memory store. Native Windows GUI and Arch Secret
  Service save/restart/delete remain **NOT TESTED**. Automatic use of saved
  credentials by SSH/RDP/VNC is not yet implemented; SEC-01 remains open.
- Catalog import does not contain secrets, but an imported record with the
  same UUID and exact endpoint can match an existing OS credential after
  unlock. The import confirmation now warns about this. The final commit also
  checks `sessionStorage` in the browser test and records keyring in notices;
  its exact-head CI must be checked after push.
- Next priority: verify vault exact-head CI, fix failures, then implement
  direct embedded RDP with certificate identity and disposable server coverage.
  IronRDP's web client requires an RDCleanPath-aware gateway, so a plain
  WebSocket-to-TCP bridge does not meet the direct-client requirement. Prefer
  native `ironrdp-client` with strict TLS/CredSSP before framebuffer/input IPC.
  Do not claim a functional RC from the vault slice alone.

- Code HEAD: `a867a7f` (checkpoint including
  `faa02eb` `test-ssh-reject-two-hop-wrong-identity`), pushed. The exact HEAD of this document's commit
  is its own commit.
- Baseline `420ff01` passed [CI 42512592259](https://github.com/RYLE-307/NodeDesk/actions/runs/42512592259)
  6/6. The `8923456` workflow for the first VPN change
  [passed 6/6](https://github.com/RYLE-307/NodeDesk/actions/runs/42574389066).
  The `3d6a2d8` workflow for the whole VPN fix
  [passed 6/6](https://github.com/RYLE-307/NodeDesk/actions/runs/42574795865).
  The `a867a7f` exact-head workflow, including the SSH negative fixture,
  [passed 6/6](https://github.com/RYLE-307/NodeDesk/actions/runs/42575299283):
  Windows/Ubuntu frontend and desktop, browser, Arch Rust/build/package.
- Implemented in this block: a 35-second wall-clock deadline for system VPN
  manager commands, a 256 KiB streaming stdout cap, process termination on
  timeout or overflow, and generic errors that do not echo profile output.
  This applies to Linux `nmcli` and Windows PowerShell/rasdial actions.
- Added Rust tests using only local disposable processes for timeout and
  oversized output on both platforms. No real VPN profile was read or changed
  during this work.
- `18ab58c` makes the 35-second listing limit apply to the *whole* profile
  enumeration, including per-profile `nmcli` metadata. The five-second
  post-action state check now passes its remaining deadline to the OS query.
  An expired-deadline test runs without touching an OS VPN profile.
- `faa02eb` adds a disposable three-listener SFTP negative case: all host
  keys are trusted, but a wrong fixture identity is rejected before SFTP.
  No user key, saved profile or production host is involved.
- Local `git diff --check` passed. Local Rust tests: NOT RUN (`cargo` absent).
  Local frontend unit/build/browser tests: NOT RUN (`npm` absent). Exact-head
  CI passed the automated checks; native Windows/Arch GUI, VPN route/DNS,
  installation and protocol acceptance remain **NOT TESTED**.

## Open release gates

- P0 SSH/SFTP: native password/PAM/key/agent and two-hop authentication,
  cancellation, transfer recovery and error acceptance on Windows/Arch;
  independently deployed gateway topology.
- P0 secrets: audited OS keychain or master-password vault with lock/unlock,
  migration and secret-free backup.
- P0 RDP/VNC: embedded direct or accepted gateway topology, target trust,
  input, clipboard, resize/fullscreen/reconnect and native acceptance.
- P0 VPN: profile lifecycle, Windows/Arch support matrix, route/DNS evidence,
  native acceptance. The current change closes only unbounded manager waiting.
- P0 packaging: native NSIS/Arch install/uninstall, dependency notices, signing
  and update policy verification.
- P1: file protocols, advanced SSH, legacy/serial/Mosh/X11, catalog import,
  terminal automation, diagnostics and scoped infrastructure integrations per
  `ROADMAP.md`, `MOBAXTERM-PARITY.md` and `RC-FUNCTIONAL-CHECKPOINT.md`.

## Next action

1. Verify exact-head [CI for VPN rollback provenance](https://github.com/RYLE-307/NodeDesk/actions/runs/43391658978)
   on code HEAD `a4b7ff5de593871f7b4610112755a558c04487ff`;
   fix any compiler or test failure before treating that change as verified.
2. Complete direct RDP clipboard roundtrip, reconnect fixture and password
   lifecycle; complete VNC transient credential cleanup. Continue VPN native
   lifecycle/route/DNS evidence, SSH/SFTP, packaging and the remaining P1.
   Native Windows/Arch GUI and installation acceptance remain NOT TESTED.

## Commands

```text
git status --short --branch
git rev-parse HEAD
git diff --check
npm ci && npm test && npm run build && npm run test:browser
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

For disposable Linux SSH/SFTP CI, use `bash tests/ssh-fixture.sh` only in an
isolated runner. Never point NodeDesk at personal, work or customer systems.
Do not merge PR #13, create a release tag or publish an RC before all gates.
