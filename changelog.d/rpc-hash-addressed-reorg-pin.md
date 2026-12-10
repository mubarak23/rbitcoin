Fixed

- **Hash-addressed RPC, REST, and query reads no longer return a replacement
  block across a reorg.** `Query::reconstruct_block_by_hash`,
  `Query::reconstruct_block_at_height`, `Query::block_body_for_filter`,
  `getblockheader`, `getblockstats`, `/rest/block/<hash>.{bin,hex}`,
  `/rest/headers/<count>/<hash>.*`, and `/rest/blockfilter/basic/<hash>.*`
  pin reads to the resolved `header_fk` and verify hash and slot
  consistency across reads. `getblockheader` falls back to its off-chain
  header object if the block leaves the active chain mid-call;
  `/rest/block/<hash>.{bin,hex}` serves the requested hash from the
  archive or held bodies; `/rest/headers/` verifies the starting hash and
  chains every subsequent header by `prev_fk`; `/rest/blockfilter/` stays
  watermark-only and verifies the sealed filter row belongs to the
  requested hash; and `getblockstats` fails with `-1`
  `block changed during getblockstats` if the target height changes
  mid-call.
