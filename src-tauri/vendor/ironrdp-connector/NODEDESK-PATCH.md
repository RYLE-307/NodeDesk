# Credential ownership patch

Source: IronRDP b553ed4315655d9003e37d7bcae13a029405b845, MIT OR Apache-2.0.
Credentials implements Zeroize and Drop; cloned configurations erase their own
password/PIN/key buffers. Manifest normalized for vendoring. This does not
promise erasure of OS, WebView or third-party cryptographic copies.
