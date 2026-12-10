Changed

- **Hash heads keep their reserved slot table.** Creating `header.head`, a
  replacement head on resize, or the scripthash ingest head reserved the
  slot table with `fallocate` and then punched it back out. On mainnet
  scale that was 768 MiB reserved and freed on every scripthash ingest
  create, and on macOS and Windows, which have no hole punching, 768 MiB
  of zeros written. Where `fallocate` reserves blocks (Linux), the table
  now stays reserved, so a slot write cannot hit a full disk. Elsewhere,
  as for every store file there, create extends the length without
  reserving: the table still reads as zeros, nothing is written up front,
  and a slot write can still hit a full disk. `TableFile::zero_range` and
  the hole-punch path are gone.
