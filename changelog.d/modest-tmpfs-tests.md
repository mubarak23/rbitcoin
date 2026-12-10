Changed

- **Tests fit a small tmpfs.** `block_filter::a_rolled_index_stays_behind_the_other_tables_index`
  no longer fills a ~4.5 GiB file on tmpfs. It leaves sparse room past the
  offset limit, so its write needs no grow. The whole suite now passes
  one test at a time on a 512 MiB tmpfs.
- **Test tmpfs floor 1 GiB, capped in CI.** `scripts/tmpfs-test-runner.sh`
  now uses tmpfs with 1024 MiB free (was 2048). `RBTC_TEST_TMPFS_REQUIRED=1`
  fails a binary that cannot get its tmpfs dir instead of falling back to
  disk. The `test` job runs on its own 1 GiB tmpfs with that set, so a test
  that outgrows it fails in CI.
