Fixed

- **More disjoint fields join by addition.** Scripthash slab and extent
  words, address-head probe slots, input vouts, Tor cookie bytes, lookup
  generation, datadir flock flags, io_uring
  user data, spent fk and vin, output kind and amount exponent, txout
  height, spend-delta records, and the annotate-pending word are
  `lo + (hi << shift)`.
