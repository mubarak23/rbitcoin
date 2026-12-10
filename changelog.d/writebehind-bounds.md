Fixed

- **Index and scripthash bounds are separate checks.** A watermark at the
  tip is behind, and one past the tip is caught. An index window stops on
  the target, on 64 heights, and on 50,000 transactions as three checks.
  A repair gap under the cap and a gap equal to the cap both fit. A
  scripthash job is released on the height below the watermark and on
  the watermark itself. Reorg drops a pending job at the fork height and
  above it. Spend joins skip the spend index when it is off, including
  when the create list is not empty.
