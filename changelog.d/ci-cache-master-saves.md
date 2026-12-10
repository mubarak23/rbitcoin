Changed

- **CI saves build caches from master only.** Every `rust-cache` and
  `cache-nix-action` step saves only on `refs/heads/master`. PRs, tags and
  release branches restore master's cache. A PR-scoped cache was readable
  only by that PR, and it pushed master's caches out of the repo's 10 GB.
  `scripts/workflow-cache-save.test.sh` (run in `qc`) holds every cache
  step to this.
