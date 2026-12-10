Fixed

- Inbound peers on an implicit native Tor or explicit `=onion` listener count
  as `onion` in `getpeerinfo` and `rbitcoin_peers{network}`, including before VERSION.
  Loopback peers on a marked listener that is also the SAM forwarding target count as
  `not_publicly_routable`.
  `addr` and `addrbind` identify the TCP source and listening endpoint.
