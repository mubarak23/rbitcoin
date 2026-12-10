Fixed

- **`getblockstats` and `gettxoutsetinfo` read `hash_or_height` and check
  argument types the way Core v32.1 does.** Both methods share one
  `hash_or_height` parser. A string
  whose length in bytes is not 64 is `-8` `hash_or_height must be of length
  64 (not N, for 'X')`, and a 64-byte string with a non-hex character is
  `-8` `hash_or_height must be hexadecimal string (not 'X')`. A `0x` prefix
  is not stripped. A bool, array, or object is Core's `-3` type error, and
  so is null in `getblockstats` (in `gettxoutsetinfo`, null selects the
  tip). A number that is not an `int` is `-1` `JSON integer out of range`.
  A non-null `hash_type`, `use_index`, or `stats` of the wrong JSON type is
  Core's `-3` `Wrong type passed` object, naming every wrong position,
  before any value is checked. A named `getblockstats` call with only
  `stats` reads `hash_or_height` as null. Stat names are sorted and
  deduplicated, so the first invalid name reported is Core's.
  In `gettxoutsetinfo`, a known block off the best chain is `-32603`
  `Unable to read UTXO set`. The value of `use_index` is still ignored,
  where Core rejects `false` with a specific block.
