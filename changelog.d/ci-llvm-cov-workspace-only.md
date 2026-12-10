Changed

- **CI coverage instruments only workspace crates.** The `test` and
  `coverage` jobs install `cargo-llvm-cov` 0.9.2 instead of 0.6.14, the
  version the nix dev shell already carries. Since 0.7.0 it adds coverage
  counters only to workspace crates. 0.6.x put them in every dependency
  too, so hashing in tests ran through coverage counters: `end_of_ibd_work_fork`
  took about 17 s in CI and takes about 3 s under 0.9.2.
