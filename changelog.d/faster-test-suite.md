Changed

- **Faster test suite, same coverage.** Tests that rebuilt the same chain
  now build it once and copy it (net reorg, ibd rewind cap), the ibd header
  tests clone a full queue instead of refilling 64,000 hashes, timed waits
  end on the signal they wait for, and the MuHash oracle skips an inverse of
  one. `NodeConfig::tip_perf_every` (default 5s, not a conf key) replaces
  the fixed tip-follow perf tick so a test can shorten it.
