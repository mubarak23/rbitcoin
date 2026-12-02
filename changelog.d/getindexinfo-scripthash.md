Added

- **`getindexinfo` lists the scripthash index.** With `--sh-index`, it
  reports `scripthashindex` beside `txindex`. `best_block_height` is the
  last height an Electrum or Esplora history read sees, and `synced` is
  true only when that height is the tip. While those reads are refused
  (the index is degraded or rebuilding, or a disconnect is rewriting its
  keys), or before any height is indexed (initial sync builds the index
  once it reaches the tip), it is `synced: false` at height 0. `getindexinfo
  "scripthashindex"` answers that entry alone, and `{}` without
  `--sh-index`. A client can check it before it relies on scripthash
  history, without probing a listener that may not be configured.
