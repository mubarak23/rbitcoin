Fixed

- **Disjoint fields join by addition.** A high field shifted above a low
  field is `lo + (hi << shift)`. Bit 63 is set by adding 128 to the low
  seven bits of the top byte, so adding or subtracting `1 << 63` is not
  the expression. DNS seed service bits are added one flag at a time. A
  seqsigwit stem is present when any one of its three names exists.
