Security

- **`gettxout` and REST `/rest/getutxos` pin one tip view across reorgs and tip
  advances.** Both endpoints now resolve membership, confirmed spentness,
  creation height, the optional mempool overlay, and the reported `bestblock` /
  `chaintipHash` against one consistent tip and mempool settlement state,
  sampling up to 8 times before returning `-1` (HTTP `503` on REST) instead of
  reporting an orphaned output with `tip + 1` confirmations or mixing tips
  within a `getutxos` batch.
