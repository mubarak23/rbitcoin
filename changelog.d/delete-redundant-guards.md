Fixed

- **Redundant guards are gone.** BIP30-skip ancestry already returns false
  with no BIP34 hash and at or below BIP34 height. A binary-fuse
  reverse-order slot is one past `keys.len()`, so the length check always
  passed. An empty path parent joins the same sidecar name. The
  block-request window update calls the helper that already owned that rule.
