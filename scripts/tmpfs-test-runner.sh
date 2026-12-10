#!/usr/bin/env bash
# Cargo test runner: each test binary gets a private TMPDIR on tmpfs, so
# store fsyncs cost nothing and fixtures never touch the runner disk.
# The binary also inherits an address-space cap, so one mutant that grows
# a buffer dies in this process instead of taking down the hosted runner.
#
#   CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER=$PWD/scripts/tmpfs-test-runner.sh
#
# Falls back to the caller's TMPDIR when the base is missing, not writable,
# or has less than RBTC_TEST_TMPFS_MIN_MB free. RBTC_TEST_TMPFS_REQUIRED=1
# fails the binary (exit 125) instead, so CI on a capped mount cannot slip
# onto disk. RBTC_TEST_AS_MB=0 leaves the caller's address-space limit.
#
# RBTC_TEST_TIMES_DIR turns on per-test timing: libtest's --report-time,
# which stable libtest takes when RUSTC_BOOTSTRAP is set in the test
# process (set here, not for cargo, so build fingerprints do not move).
# Each binary's stdout is also appended to
# $RBTC_TEST_TIMES_DIR/<crate>--<binary>.log for scripts/test-times.py.
# Every test binary in the workspace uses the libtest harness.
# Owner: TESTING.md.
set -uo pipefail

base="${RBTC_TEST_TMPFS:-/dev/shm}"
min_mb="${RBTC_TEST_TMPFS_MIN_MB:-1024}"
dir=""

if [[ -d "$base" && -w "$base" ]]; then
  free_kb="$(df -Pk "$base" 2>/dev/null | awk 'NR == 2 { print $4 }')"
  if [[ -n "$free_kb" ]] && ((free_kb >= min_mb * 1024)); then
    dir="$(mktemp -d "$base/rbtc-test.XXXXXX" 2>/dev/null)" || dir=""
  fi
fi

if [[ -z "$dir" && "${RBTC_TEST_TMPFS_REQUIRED:-0}" == 1 ]]; then
  echo "tmpfs-test-runner: no private dir under $base with ${min_mb} MiB free" >&2
  exit 125
fi

if [[ -n "$dir" ]]; then
  trap 'rm -rf -- "$dir"' EXIT
  export TMPDIR="$dir"
fi

# KiB. 6 GiB is under a 16 GiB hosted runner and above a real workspace
# test. ulimit -v counts address space, which a growing Vec fills.
as_mb="${RBTC_TEST_AS_MB:-6144}"
if [[ "$as_mb" != 0 ]]; then
  ulimit -v $((as_mb * 1024)) || exit 125
fi

if [[ -n "${RBTC_TEST_TIMES_DIR:-}" ]]; then
  mkdir -p "$RBTC_TEST_TIMES_DIR" || exit 125
  log="$RBTC_TEST_TIMES_DIR/${CARGO_PKG_NAME:-unknown}--$(basename "$1").log"
  # Process substitution, not a pipe: bash does not wait on tee, so a child
  # the binary leaves holding stdout cannot hold this runner open.
  RUSTC_BOOTSTRAP=1 "$@" -Z unstable-options --report-time > >(tee -a "$log")
  exit $?
fi

"$@"
