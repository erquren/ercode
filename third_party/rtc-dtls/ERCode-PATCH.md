# ErCode compatibility patch

Source: crates.io `rtc-dtls` 0.20.3 (SHA-256
`03a1be8a58a72a257c233ad9a2f92130c15994e02f7a1981379fdebbe0d8761a`).
The licenses are from upstream commit
`8f763af160fa8f2fc8da1879696aa0d5228b0d49`.

Keep the WebRTC 0.20.3 interfaces and upgrade only this crate's X25519
dependency. Version 3's `StaticSecret::random()` uses operating-system
randomness, as the earlier `OsRng` call did. Key formats, negotiated
cipher suites, and DTLS media transport behavior are unchanged.
