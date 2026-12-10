Fixed

- **Electrum sessions now reconcile scripthash and outpoint subscriptions after
  the mempool announce channel lags.** When more than 256 mempool accepts
  arrive while a session is busy, `handle_client` previously ignored
  `RecvError::Lagged` and missed unconfirmed payments, spends, and RBF
  replacements until a block touched them or the client resubscribed. On lag,
  the session now resubscribes at the current broadcast tail before reading the
  pool, pushes subscribed outpoints whose pool spender changed and subscribed
  scripthashes whose settled status changed, and retries either rescan on the
  session tick if a held pool, settle refusal, or failed blocking read
  interrupts it.
