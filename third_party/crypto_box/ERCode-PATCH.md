# ErCode compatibility patch

Source: crates.io `crypto_box` 0.9.1
(`16182b4f39a82ec8a6851155cc4c0cda3065bb1db33651726a29e1951de0f009` SHA-256).

The Cargo manifest accepts Curve25519-Dalek 5.1, the first patched release
for RUSTSEC-2026-0620, instead of retaining it at 4.x. The library and its
upstream compatibility vectors are unchanged. Remove this copy when an
upstream release supports a patched Dalek.
