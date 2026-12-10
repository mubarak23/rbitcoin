Security

- **P2P handshake reads now enforce the per-peer message and byte rate window.**
  `FrameRead::read_frame` forwards BIP324 decoys (and v1 bad-checksum drops)
  into the handshake `HandshakeRate` limiter, and `read_handshake_frame`
  charges every genuine frame across `read_peer_version`, `wait_peer_verack`,
  and `run_feeler_inner`. Decoy floods and pre-`VERACK` frame floods disconnect
  promptly; tracked inbound and outbound handshake sessions also record rate
  strikes or discouragement under the same threshold and exemption rules used
  after handshake, while sessionless feeler, IBD, and isolated-broadcast
  handshakes disconnect without recording an address penalty in `PeerHub`.
