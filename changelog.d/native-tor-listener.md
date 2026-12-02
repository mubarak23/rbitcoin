Fixed

- **Native Tor inbound uses a dedicated listener.** With `--listen-onion`, rbitcoin opens a marked loopback listener if no explicit `=onion` bind is configured. With automatic P2P listening, startup fails if the network's default P2P port plus one is busy. If a configured TCP service overlaps the Tor bind, the startup error names both listeners. Set an ordinary `--listen ADDR:PORT` to keep ordinary P2P and let the OS choose a free Tor port. The onion service's public P2P port stays the same. The automatic Tor listener receives no permission grants. Ordinary inbound loopback keeps source-IP grants unless `--i2p-accept-incoming` is enabled or an external onion is configured without an explicit `=onion` bind.
  Before upgrading, move separately managed Tor forwards off ordinary loopback
  onto an explicit `=onion` listener so forwarded peers skip local source-IP grants.
