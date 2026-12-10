Security

- **Block `inv` header-store lookups are bounded and run off the network threads.**
  A peer could send 50,000-entry block `inv` messages (~1.8 MiB) that decoded
  synchronously on Tokio workers and probed `header.head` on disk for every
  item. Large `inv` and `getdata` frames (>64 entries) now decode on the
  blocking pool, and block `inv` classification runs under the header-work
  permit with deduplicated newest-first probing capped at 8 non-connected,
  non-pending hashes per message (stopping at the first unknown block or
  skipping probes when the peer cannot trigger `getheaders` or an IBD
  challenge).
