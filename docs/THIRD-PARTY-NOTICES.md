# Third-party dependency notices for unsigned QA builds

NodeDesk's own code is MIT-licensed; see [LICENSE](../LICENSE).

Each CI installer/portable artifact includes `nodedesk-dependency-notices.zip`
and `SHA256SUMS-notices.txt`. The archive contains:

- `dependency-inventory.json`: locked versions, declared licenses, source
  repositories and Cargo features for the build platform, plus build provenance.
- Collected upstream LICENSE/COPYING/COPYRIGHT/NOTICE files for installed Cargo
  and npm packages, including the locally patched dependencies.
- The exact npm/Cargo lockfiles.
- `covered-sources.zip`: modified vendored source and the shipped noVNC package.
- `advisory-api-references.json`: source references for review of RustSec
  warnings; matches alone are not proof that an API is reachable or safe.

The inventory is a conservative resolved set including build/test dependencies,
not a claim that every entry is linked into the executable. Optional npm
packages absent on that platform are marked uninstalled. Declared licenses
and collected files must be reviewed together; a missing license file is not
permission to omit the dependency's obligations.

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
