Changed

- **Test hooks no longer run in release builds.** Release builds no longer
  take the header-rewind hook mutexes, clone a thread-local `tx.head` width
  on each create, record the Class A writer count when a failure latches,
  or check the generate and unbroadcast-note latches. Tip-accept waiters no
  longer lock the test subscriber list. Debug builds keep every hook, so
  the tests are unchanged.
