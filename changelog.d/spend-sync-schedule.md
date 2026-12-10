Fixed

- **Spend checkpoint timing and the seqsigwit prune floor are separate results.** An early catch-up does not wait out the ten-minute interval. Elapsed time equal to that interval is due and does not park. A failed publish parks one second while the edge cap is armed, and does not park once shutdown is set. A prune watermark starts at the keep depth and does not move backward. A failed tip flush does not take the commit lock.
