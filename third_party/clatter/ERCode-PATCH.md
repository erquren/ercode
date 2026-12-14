# ErCode compatibility patch

Source: crates.io `clatter` 2.2.0
(`6fed49fa357a85c377c0f920e86100f5326111b09ad69f6de684e324e3ad8097` SHA-256).

Upgrade to X25519-Dalek 3 and RustCrypto ML-KEM 0.3 (to share the same
stable KEM interfaces as age). Bridge the existing RNG traits and keep
the same public key, expanded private key, ciphertext and shared secret
representations. Keep the original upstream license.
