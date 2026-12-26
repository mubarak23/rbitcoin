Changed

- **A replacement or an eviction re-indexes each cluster it touches once.**
  Replacing several transactions, and evicting a chunk under a full pool,
  removed them one at a time and rebuilt the remaining cluster's index after
  each. Both now remove the whole set first and re-index what is left once,
  as a block's removals already did. The transactions removed and the order
  of their removal notifications are unchanged.
