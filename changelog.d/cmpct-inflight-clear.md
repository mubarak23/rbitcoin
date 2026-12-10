Fixed

- **`getpeerinfo.inflight` drops a compact block's height when its
  `getblocktxn` request ends.** The height stayed listed after the partial
  expired, failed to fill, was invalid, or was answered by a full block or a
  complete compact block. It now leaves with the partial on every path (#2259).
