Fixed

- **A 0-fee transaction no longer replaces another 0-fee transaction.** Non-zero replace-by-fee-rate checks are unchanged. When a package child fails after its parent replaced a conflict, that conflict is put back with the trust mark it had, and the pool does not still say the failed parent replaced it. Its relay and scripthash rows match the pool. The published fee floor includes that restored conflict.
