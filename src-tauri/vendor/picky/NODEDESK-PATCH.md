# RSA security and API compatibility patch

Source: crates.io picky 7.0.0-rc.27, MIT OR Apache-2.0.
RSA 0.10.0 and PKCS#1 0.8.0 replace their prerelease pins (RUSTSEC-2023-0071).
Enable the explicit pkcs1v15 feature used by Picky signatures and legacy JOSE.
Convert RSA's Odd<BoxedUint> prime wrappers to Picky's component API using a
zeroizing temporary vector. No padding or signature implementation is changed.
