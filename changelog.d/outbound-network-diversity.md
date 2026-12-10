Fixed

- **Tor and I2P get independent outbound opportunities.** Automatic selection tracks IPv4, IPv6, onion, I2P and CJDNS separately. With a full healthy normal table, steady tip-follow can try one paced temporary extra full-relay connection to a missing network. Existing peers stay until the extra handshake succeeds and a safe redundant peer can be removed. The normal default remains 16; targets below 16 skip temporary extras. This is best-effort connectivity, with IBD scheduling unchanged.
