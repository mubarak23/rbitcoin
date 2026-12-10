Security

- **Esplora bulk history deduplicates and caps rows before transaction reconstruction.** `POST /addresses/txs`, `POST /scripthashes/txs`, and their `/summary` variants now deduplicate, sort newest-first, apply `?after_txid=`, and cap lightweight mempool (50 per page) and confirmed (25 per page) rows before reconstructing transactions or serializing JSON. A confirmed `after_txid` outside every requested script's mempool index skips the mempool scan entirely.
