Fixed

- **The `pread-release` query suite no longer flakes on a zero first secret
  byte.** The prune/pin journey fixture built a one-byte coinbase script.
  When `store.secret[0]` was zero, a clear legacy window and a
  secret-encoded one read the same, so migration's txid vote could not pick
  one and open returned `seqsigwit window miss`. The fixture now uses a
  40-byte coinbase script, and a regression test pins the zero-byte case.
