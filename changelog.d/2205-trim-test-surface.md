Changed

- **`page_guard::append_past_end` is deleted.** The helper had no production
  caller: its only user was the test that exercised it, so the test goes with
  it. The page-write baseline drops the call it counted.
