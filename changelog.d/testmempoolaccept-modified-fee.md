Fixed
- **`testmempoolaccept` and `POST /txs/test` now compute `fees.effective-feerate` from the modified fee.** When a transaction has a `prioritisetransaction` fee delta, `effective-feerate` reflects the modified fee while `maxfeerate` continues to check the base fee, matching Bitcoin Core.
