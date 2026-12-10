Fixed

- **Esplora bulk history pins one chain view across every script.** `POST /addresses/txs`, `POST /scripthashes/txs`, and their `/summary` variants now pin a single `ChainView` across all requested scripts, confirmed transaction reconstruction, and mempool deduplication, and attach that view to the response so `X-Bitcoin-Chain-Tip` and `X-Bitcoin-Chain-Tip-Height` always match the returned rows. A tip extension mid-request no longer mixes rows from different heights under an earlier tip stamp, and a mid-request reorg retries cleanly or fails closed.
