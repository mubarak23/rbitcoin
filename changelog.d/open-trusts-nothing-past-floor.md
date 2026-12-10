Fixed

- **A crash during a block append no longer leaves a datadir that refuses to
  open.** An append's length could reach the disk before its rows after power
  loss, a kernel crash, or a VM reset. Open then read `create.loc.ovf`,
  `seqsigwit.loc.ovf`, or `input.off` rows above the named creates and
  refused on every start. Open now cuts those rows without serving them. A
  lost synced overflow row below the named creates still refuses when rows
  past it survive. (#2251)
