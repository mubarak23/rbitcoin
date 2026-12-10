#!/usr/bin/env bash
# Contract: a production 0x literal is frozen per file only when a named
# integer constant already holds its value. Fixtures under
# lint/hex-ratchet/fixtures. Does not scan the repo.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PY="$ROOT/scripts/hex-ratchet.py"
FIX="$ROOT/lint/hex-ratchet/fixtures"
PASS=0
FAIL=0
source "$ROOT/scripts/contract-assert.sh"

assert_fail "a literal a const already names fails an empty baseline" \
  python3 "$PY" --root "$FIX/bare"
assert_fail "a const in another crate still names the value" \
  python3 "$PY" --root "$FIX/cross-file"
assert_ok "a literal no const names is not counted" \
  python3 "$PY" --root "$FIX/unnamed"
assert_ok "a byte-wide value is not counted (opcodes collide with data)" \
  python3 "$PY" --root "$FIX/byte"
assert_ok "an all-ones mask is not counted (u32::MAX names it)" \
  python3 "$PY" --root "$FIX/all-ones"
assert_ok "a const or static definition is a name, not a use" \
  python3 "$PY" --root "$FIX/definition"
assert_fail "a const whose value sits on the next line still names it" \
  python3 "$PY" --root "$FIX/multiline-name"
assert_ok "a literal on any line of a const or static body is not a use" \
  python3 "$PY" --root "$FIX/multiline-def"
assert_ok "a const fn body is a use, not a definition" \
  python3 "$PY" --root "$FIX/const-fn"
assert_fail "a const _ assertion body is a use, not a name" \
  python3 "$PY" --root "$FIX/const-underscore"
assert_fail "a leading-underscore const still names its value" \
  python3 "$PY" --root "$FIX/underscore-name"
assert_ok "comments and strings are not counted" \
  python3 "$PY" --root "$FIX/comment"
assert_ok "a use inside cfg(test) is not counted" \
  python3 "$PY" --root "$FIX/cfg-test"
assert_ok "a const in cfg(test) or tests/ does not name a value" \
  python3 "$PY" --root "$FIX/test-name"
assert_ok "a use under tests/ is not counted" \
  python3 "$PY" --root "$FIX/in-tests"
assert_fail "count above the baseline fails" \
  python3 "$PY" --root "$FIX/over"
assert_fail "count below the baseline fails" \
  python3 "$PY" --root "$FIX/under"
assert_ok "a matching count passes, case and underscores aside" \
  python3 "$PY" --root "$FIX/match"
assert_fail "two named literals on one line count as two" \
  python3 "$PY" --root "$FIX/two"

out="$(python3 "$PY" --root "$FIX/bare" 2>&1 || true)"
assert_ok "the failure names the constant that already holds the value" \
  grep -q "GOLDEN" <<<"$out"

if [[ "$FAIL" -ne 0 ]]; then
  echo "hex-ratchet.test.sh: $PASS passed, $FAIL failed"
  exit 1
fi
echo "hex-ratchet.test.sh: $PASS passed"
