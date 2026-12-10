Removed

- **Items that only tests called are deleted.** These are
  `decode_block_header_prefix` in IBD, `node_rpc_path` in RPC, both
  `encoded_len_exact` lengths in the store, `compact_size_len` in
  primitives (only those lengths called it), and `NodeHandle.mempool` in
  the node, which `run_node` always left `None`. Each test that drove one
  of them goes with it. The borrowed-input encode test now checks its
  upper bound against a real encode.
