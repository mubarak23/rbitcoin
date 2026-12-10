Added

- **`gettxoutsetinfo` scans the spendable best-chain outputs.** The hash
  type is `muhash` (the default) or `none`; `none` omits `muhash` from
  the result, and `hash_serialized_3` is rejected. `hash_or_height` is a
  best-chain height or block hash; omit it for the tip. The scan reads spend
  membership, then `txout`/`txid` windows covering the creates that still
  have an unspent output. Each batch of creates takes one strong-bit sample
  before those body reads are queued. A spend the delta already holds does
  not split the sequential `spent.body` read: the page a fold wrote that
  holds the scanned slot is read whole, and the delta value is applied over
  it. Coins go to the script pool in one buffer per batch, not one
  allocation per coin. `txout.body` and `txid.body` are read in file order,
  in windows of at most 16 MiB. A spent create between live records is
  inside that window. There is no smaller gap cutoff; only the 16 MiB span
  cap applies. Each coin is inserted into MuHash3072 as soon as it is found.
  The multiply runs on existing script workers, off the thread that fills
  the read queue. Only one scan is admitted at a time; a second call while
  one runs or waits for its store-read permit gets a busy error. A
  disconnected client cancels the scan, and a
  disconnect/reconnect during it is rejected. `RBITCOIN_IO=pread` uses
  positional reads for the same staged scan. The call can still be
  expensive: this node does not build a coinstats index. The result has no
  `disk_size`.
