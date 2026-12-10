Security

- **Repeated `inv` announcements for a parked orphan from an existing announcer
  return before cloning the transaction, scanning parents, hashing, or taking
  the mempool write lock.** `Orphanage::has_announcer_for` (matching Bitcoin
  Core's `TxOrphanage::HaveTxFromPeer`) short-circuits repeat `WTx`
  announcements under a single mempool read lock. Genuinely new announcers
  filter the orphan's unique input parents (`Orphanage::input_parents_of`,
  matching Core's `GetUniqueParents`) once per lock without cloning the
  transaction, and both `on_inv_wtxid` and `on_tx` parking record a peer as an
  announcer only when `ParentTracker` accepts all missing parent rows under
  `MAX_PARENT_ANN_PER_PEER` (`MaybeAddOrphanResolutionCandidate`).
- **Duplicate and non-inflight P2P `notfound` entries no longer lock and rescan
  `ParentTracker` per item.** `on_notfound` skips `parent_req` for block-only
  messages, batches transaction `notfound` hashes under one mutex acquisition,
  returns in O(1) when the peer has no in-flight requests, skips duplicate and
  non-inflight hashes via `inflight_exp_by_peer` without scanning `by_hash`
  slots, and stops advancing through the message as soon as the peer's last
  in-flight request completes.
