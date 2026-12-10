Added

- **CI times every test.** The `test` job runs the suite with libtest
  `--report-time`, uploads one TSV row per test as the `test-times`
  artifact, and lists crate totals and the slowest tests in its summary.
  `scripts/test-times.py diff` compares runs by per-test median. The job
  also logs the runner's CPU model and no longer restores an unused
  `target/dev` cache.
