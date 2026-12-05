# Installer preview gate

The QA matrix covers x86-64 Windows with WebView2 and Windows OpenSSH, Ubuntu 24.04 amd64 with GTK3/WebKitGTK 4.1, and x86-64 Arch with the dependencies declared in the PKGBUILD. Portable builds use the same system runtimes. Compatibility with other CPU architectures or older Debian-family releases requires separate testing. See the candidate record inside the companion ZIP.

The draft PR's desktop CI creates an unsigned per-user Windows NSIS installer
and an Ubuntu DEB package after the Rust and disposable SSH/SFTP checks. Both
are uploaded as CI artifacts with SHA256SUMS.txt. The existing unbundled Windows
executable remains a portable preview. No artifact is published as a release.
An Arch Linux container builds and tests the application, archives the
unbundled executable, and creates an installable package with a desktop entry,
icon, license and declared system dependencies. Both artifacts are unsigned
development previews. Building a package in CI does not prove native desktop
execution or install/uninstall behavior.

The Windows installer may require the OS WebView2 runtime and relies on
separately installed OpenSSH, RDP and VNC clients for the corresponding external
features. The DEB declares `openssh-client` for SSH/SFTP and Python 3, PyGObject and libnm introspection for the embedded Linux VPN importer. Arch declares corresponding Python-GObject/libnm dependencies; NetworkManager VPN plugins remain optional system packages.
CI obtains the pinned Tauri NSIS tool archive and plugin through the GitHub
release asset API and checks their upstream SHA-1 values before bundling. This
avoids a repeatedly observed 504 from the public release download URL; Tauri
also verifies the tool files in its local cache. No third-party binary is
committed to this repository.
The CI packaging gate now attempts a silent Windows install and uninstall in
a unique disposable runner directory after verifying the installer SHA256.
It checks that the executable and uninstaller are present and that uninstall
removes the executable. This smoke gate requires exact-head CI confirmation;
it does not replace a visible installation on a clean Windows machine. The
Arch CI likewise checks portable archive integrity and a disposable package
install/uninstall inside its container.
Optional Linux ping, traceroute, desktop viewers and system VPN tooling remain
separate OS dependencies; the UI reports unavailable tools instead of silently
installing them.
The Arch package lists `iproute2` as optional for checking whether active VPN
routes are present in the kernel table. If it is absent, NodeDesk reports the
route result as unknown.

These CI packages do not establish native Arch compatibility, install/uninstall
correctness, signing trust, update policy, WebView2 availability, executable
permissions, or native protocol acceptance. Before any release, install and
remove the Windows installer and an Arch package on clean operator-controlled
machines; verify dependencies, file locations, icons, shortcuts, OS prompts,
permissions and actual SSH/SFTP/RDP/VNC/VPN workflows. Record SHA256 and the
tested OS versions. Keep the PR draft until the integrated acceptance pass.


## Windows NSIS preparation: authenticated release asset metadata (2026-11-08)
GitHub Actions passes an ephemeral, read-only workflow token only to the NSIS
preparation step. Its upstream GitHub API queries now authenticate to avoid
the shared runner's unauthenticated REST rate limit. Existing pinned SHA-1
checks are unchanged and still fail closed if downloads differ. The token is
not embedded in artifacts or used at application runtime. Manual unsigned
Windows installer QA and signing remain outstanding.

## 2026-12-02 — dependency companion and DEB smoke gate

All five artifact formats now include nodedesk-dependency-notices.zip and its
SHA256 manifest. The archive retains locked dependency versions, declared
licenses, collected upstream notice files, modified vendored sources, noVNC and resolved MPL Cargo sources. Git workspace license texts are included beside crate-local notices. The archive also contains the target feature graph and candidate-specific manual checklist. It records both the CI checkout and PR head. Review evidence
is conservative and includes build/test dependencies; it is not a minimal
linked-binary SBOM. See [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

The new DEB gate verifies its manifest, installs on the disposable Ubuntu
worker, checks package files and dynamic-library resolution, removes the
package and verifies removal of the executable/desktop entry. GUI launch is
not inferred from these checks. This increment requires its own CI result.

Use [MANUAL-QA.md](MANUAL-QA.md) for the operator installation and protocol pass.
Unsigned artifacts stay in GitHub Actions; no release or tag is created.
