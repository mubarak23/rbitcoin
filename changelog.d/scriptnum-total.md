Fixed

- **Script numbers encode the whole 64-bit range.** `scriptnum_encode`
  panicked on the lowest 64-bit value. It now returns the nine bytes
  Bitcoin Core's `CScriptNum::serialize` returns. No script reaches that
  value: arithmetic operands are at most four bytes.
- **Script number decoding has two widths.** `scriptnum_decode` reads an
  arithmetic operand of at most four bytes and `scriptnum_decode_locktime`
  reads a CLTV or CSV operand of at most five. The free width argument is
  gone: with a width above eight, an operand of nine bytes or more panicked.
