Fixed

- **A compact block for a body we already have returns before the peer's
  parked headers are scored.** The header was admitted and every parked
  leaf's path scored before the node looked for the body, so a peer that
  repeated such a `cmpctblock` made the node pay that each time. The node now
  returns as soon as the early rejects pass, as Core does once it has the
  data, and the announced header no longer takes a parked slot. Without that
  scoring it still releases this peer's asks for bodies it has. Once an asked
  or best header of the peer is parked, not yet connected, and reaches a
  header it has, it also releases asks whose header has an unknown parent or
  is neither parked nor stored.
- **A compact block that times out waiting for `blocktxn` no longer asks for a
  block that has connected.** The node sent a full-block `getdata` to that
  peer even when another peer's copy had already connected. `getpeerinfo` also
  stops listing that block in the peer's `inflight`.
