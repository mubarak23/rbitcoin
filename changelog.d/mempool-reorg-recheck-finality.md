Fixed

- **Mempool admission now re-validates locktime finality, BIP68 relative
  locks, and coinbase maturity against the current tip before commit.** A
  transaction whose off-lock script check overlaps a chain reorg is rejected
  if the new tip or a parent returning to the mempool makes it non-final,
  immature, or BIP68-locked; a trusted-peer transaction that becomes
  non-final in that window stays in the pool but is marked so block templates
  exclude it, and one that becomes final before commit clears the temporary
  fault.
