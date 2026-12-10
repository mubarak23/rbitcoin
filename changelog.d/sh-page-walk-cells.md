Fixed

- **A scripthash history page splits each bound.** An empty tail, a
  newest-first tail, a window exactly eight weeks wide, and a create on
  each edge of the window are separate results. A newest cursor at the
  pinned height stays; one above it, or on an exclusive `to_height`, does
  not.
