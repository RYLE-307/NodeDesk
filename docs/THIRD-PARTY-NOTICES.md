# Third-party dependency notices for unsigned QA builds

NodeDesk's own code is MIT-licensed; see [LICENSE](../LICENSE).

Each CI installer/portable artifact includes `nodedesk-dependency-notices.zip`
and `SHA256SUMS-notices.txt`. The archive contains:

- `dependency-inventory.json`: locked versions, declared licenses, source
  repositories and Cargo features for the build platform, plus build provenance.
- Collected upstream LICENSE/COPYING/COPYRIGHT/NOTICE files for installed Cargo
  and npm packages, including the locally patched dependencies.
- The exact npm/Cargo lockfiles and the production target dependency tree with activated features.
- `covered-sources.zip`: modified vendored source, the shipped noVNC package and resolved MPL-2.0 Cargo source packages.
- The candidate-specific manual checklist and Linux GLib linkage evidence.
- `advisory-api-references.json`: source references for review of RustSec
  warnings; matches alone are not proof that an API is reachable or safe.

The inventory includes build and test dependencies. It is not a complete
binary SBOM. Optional npm packages absent on the build platform are marked
uninstalled. Review the declared licenses and the collected files together.

### Direct runtime npm dependencies

| Package | Locked version | License |
| --- | --- | --- |
| `@novnc/novnc` | 1.7.0 | MPL-2.0 |
| `@pelotech/guacamole-common-js` | 1.6.0 | Apache-2.0 |
| `@tauri-apps/api` | 2.12.4 | Apache-2.0 OR MIT |
| `@xterm/addon-fit` | 0.10.0 | MIT |
| `@xterm/addon-search` | 0.15.0 | MIT |
| `@xterm/xterm` | 5.5.0 | MIT |
| `react` | 19.3.1 | MIT |
| `react-dom` | 19.3.1 | MIT |

noVNC remains MPL-2.0. Its source is distributed in the companion archive;
NodeDesk does not relicense noVNC. React and xterm.js are MIT; Apache Guacamole
client code is Apache-2.0; Tauri, keyring, IronRDP and the pinned DeskVNC core
retain their upstream license terms.

The local picky, sspi, winscard, IronRDP and DeskVNC patches retain provenance
notes and upstream license texts. They address crypto API compatibility,
certificate policy and controlled credential lifetimes. See each
`src-tauri/vendor/*/NODEDESK-PATCH.md` where present and the protocol docs.
process-wrap 10.0.1 is Apache-2.0 OR MIT; default tracing is disabled.

Linux system dependencies (GTK/WebKit, Secret Service, NetworkManager/libnm,
Python/PyGObject and optional VPN plugins) are installed by the OS package
manager rather than copied into these application archives. Their distribution
notices remain supplied by their respective packages.

These are unsigned development artifacts. Native Windows/Arch GUI acceptance,
release signing and final redistribution review are separate gates.
