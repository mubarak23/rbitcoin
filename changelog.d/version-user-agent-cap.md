Security

- **P2P `version` `user_agent` length is capped at `MAX_SUBVERSION_LENGTH` (256 bytes).**
  Inbound `version` messages previously decoded `user_agent` up to the 4 MB
  P2P frame cap and retained the string in `LivePeer.subver` for the session
  lifetime, allowing persistent multi-hundred-MiB memory use across inbound
  connections. `FramedMessage::try_decode` now rejects any `version` whose
  wire `user_agent` compact-size exceeds `MAX_SUBVERSION_LENGTH` (256, shared
  with `rbitcoin-primitives` and matching Bitcoin Core's `LIMITED_STRING`
  reject) before `consensus_decode` allocates, disconnecting the peer during
  handshake across v2, `v1@`, outbound, feeler, and IBD sessions. Redundant
  `version` frames after the initial `version` are logged and ignored before
  decode (matching Bitcoin Core) so live peers are not disconnected, and
  `encode_v2_contents` applies the same outbound cap.
