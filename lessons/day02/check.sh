#!/usr/bin/env bash
# Day 2 checker. Run from anywhere: ./lessons/day02/check.sh
set -u
root="$(cd "$(dirname "$0")/../.." && pwd)"
kv="$root/kv"
fails=0

pass() { printf '  \033[32mPASS\033[0m  %s\n' "$1"; }
fail() { printf '  \033[31mFAIL\033[0m  %s\n' "$1"; fails=$((fails + 1)); }

# Feeds commands to kv on stdin and compares the output, ignoring the
# banner line and the "> " prompts.
expect() {
  local name="$1" input="$2" want="$3" got
  got="$(printf '%s\n' "$input" | NO_COLOR=1 "$kv/target/debug/kv" 2>&1 | sed -e '1d' -e 's/> //g')"
  if [ "$got" = "$want" ]; then
    pass "$name"
  else
    fail "$name"
    printf '        expected:\n%s\n        got:\n%s\n' "$want" "$got"
  fi
}

echo "Day 2 checks"

if (cd "$kv" && cargo build --quiet 2>/dev/null); then
  pass "cargo build succeeds"
else
  fail "cargo build fails (run 'cargo check' inside kv/ to see why)"
  exit 1
fi

if grep -q 'clone()' "$kv/src/main.rs"; then
  fail "no clone() needed: borrow instead"
else
  pass "no clone() used"
fi

expect "set then get" \
  $'set name matt\nget name' \
  $'OK\nmatt'

expect "get of a missing key prints (nil)" \
  'get nope' \
  '(nil)'

expect "set overwrites" \
  $'set lang python\nset lang rust\nget lang' \
  $'OK\nOK\nrust'

expect "count" \
  $'count\nset a 1\nset b 2\ncount\ncount' \
  $'0\nOK\nOK\n2\n2'

expect "last" \
  $'set a 1\nset b 2\nget a\nlast' \
  $'OK\nOK\n1\nb'

expect "unknown commands and blank lines" \
  $'bogus\n\nset onlykey' \
  $'unknown command\nunknown command'

echo
if [ "$fails" -eq 0 ]; then
  echo "All green. Day 2 done."
else
  echo "$fails check(s) failing."
  exit 1
fi
