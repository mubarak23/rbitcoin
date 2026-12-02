Changed

- **Tor v3 checksums use an in-tree SHA3-256.** The only call was the
  two-byte onion checksum, and the `sha3` crate pulled a second
  `cpufeatures`. That crate is gone.
- **rust-bitcoin builds with `std` only.** The default also turned on
  `secp-recovery`. Nothing in the node recovers a public key from a
  signature.
- **Product binaries link mimalloc 3.7.0.** `rbitcoin-node` and
  `rbitcoin-cli` use `mimalloc-safe` 0.1.71 with the `v3` feature and
  without secure mode, the same selection `mimalloc` 0.1.52 built. Unix
  builds of that crate need CMake.
