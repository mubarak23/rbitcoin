#!/usr/bin/env bash
# Ceiling for production hex literals a named const already holds.
# See lint/hex-baseline.txt and docs/code-shape.md.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
exec python3 "$ROOT/scripts/hex-ratchet.py" "$@"
