Fixed

- **Dual-stack `--external-ip` advertises both IPv4 and IPv6.** When both IPv4
  and IPv6 external endpoints are configured, clearnet self-announcements now
  prefer the peer's own IP family (IPv4 on IPv4 links, IPv6 on IPv6 links)
  before falling back to the other clearnet family, instead of always
  advertising only the first configured endpoint.
