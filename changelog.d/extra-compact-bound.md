Fixed

- **An unsolicited `blocktxn` is not stored for compact reconstruction.** The extra-compact pool keeps at most 100 bodies, and at most 4,000,000 bytes of BIP144 length (`Transaction::total_size`), so witness bytes count. A body larger than that byte cap is ignored and does not drop what is already held. The oldest bodies are dropped when the next body would pass either cap.
