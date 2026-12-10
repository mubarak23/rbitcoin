Security

- **Unsolicited, stale, or single-peer empty `headers` no longer latch IBD completion.**
  The IBD reader drops unsolicited empty `headers` frames before async decode so
  they cannot consume a later `getheaders` ask, and the header walk ignores
  unsolicited, expired-probe, and stale-tip empty replies rather than retiring
  peers or counting them toward EOF. `on_empty_headers` requires every live
  taller peer (or every live peer when none is taller) to confirm empty in
  addition to the consecutive-empty streak (preserving the two-reply threshold
  for a sole live peer), and `ibd_caught_up` refuses to exit via `headers_done`
  while any unqueried live peer advertises a taller chain.
- **Electrum and Esplora stay unbound at startup and during tip-follow while tip work is below `--min-chain-work`.**
  Wallet listener bind checks now gate on `meets_minimum_chain_work` in addition
  to scripthash readiness (bind-time gate; once bound, listeners follow later
  tip changes normally). When a node enters tip-follow below the work floor,
  both listeners defer binding and bind automatically once subsequent blocks
  meet `--min-chain-work` (with `--sh-index` either on or off), and deferred
  wallet I2P `STREAM FORWARD` setup cancels cleanly on shutdown.
