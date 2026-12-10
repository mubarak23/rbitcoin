Fixed

- **`waitfornewblock` reads Core's `current_tip` (position 1, or by name).**
  The wait compares the tip against the hash the caller last saw, so a block
  that arrived between two calls ends the wait at once instead of sleeping a
  whole timeout and being reported with the next block. The named argument was
  refused as unknown (`-8`) and the positional one was accepted and ignored.
