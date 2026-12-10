Removed

- **`ibd: perf_full` drops `arch_write_htxs_ms`, `arch_write_spend_ms`,
  and `arch_write_flush_ms`.** All three always read 0 on a running node.
  The confirm path stores header ranges in the Class C commit, not the
  archive write. The archive write stopped putting spends in 0.7, and
  nothing ever wrote the flush timer. Only the test-only
  `archive_commit_plan` path fed the header range timer, and it added the
  put after the write total was noted, so
  `archive_phase_stats_cover_plan_and_commit_wall` failed on slow macOS
  runners. That test now allows no slack.
