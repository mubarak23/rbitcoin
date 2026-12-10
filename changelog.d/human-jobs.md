Changed

- **The job pages read as short sentences.** The crash-recovery operator
  section leads with reindex, rebuild, refuse, or leave Class A. Long
  RPC notes, the release playbook, the contributing principles, and the
  test catalog keep the same commands, numbers, and error codes. Open
  removes obsolete `tx.head.new` and `tx.head.resize` files. Two unsealed
  non-tail segments rebuild from Class A when bodies exist. A flat
  `tx.head.meta` refuse also deletes that sibling file.
