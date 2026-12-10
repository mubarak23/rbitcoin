Fixed

- **The coverage build cache follows the cargo-llvm-cov version.** After the
  move to 0.9.2, the `test` job restored a dependency cache built by 0.6.14
  under an unchanged key. Cargo rebuilt every dependency on each run (about
  50 s more build on the slower runners), and rust-cache never saved over
  the full-match restore. The version now lives once, in the workflow env
  `LLVM_COV_TOOL`, and that rust-cache step hashes it into its key through
  `env-vars`.
  `scripts/workflow-cache-save.test.sh` holds both to it.
