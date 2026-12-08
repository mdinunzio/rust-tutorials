#!/usr/bin/env bash
# Day 4 checker. Run from anywhere: ./lessons/day02/check.sh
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
  got="$(printf '%s\n' "$input" | NO_COLOR=1 "$kv/target/debug/kv" 2>&1 | sed -E -e '1d' -e 's/^(> )+//')"
  if [ "$got" = "$want" ]; then
    pass "$name"
  else
    fail "$name"
    printf '        expected:\n%s\n        got:\n%s\n' "$want" "$got"
  fi
}

echo "Day 4 checks"

if (cd "$kv" && cargo build --quiet 2>/dev/null); then
  pass "cargo build succeeds"
else
  fail "cargo build fails (run 'cargo check' inside kv/ to see why)"
  exit 1
fi

expect "set, get, del, count and last still work" \
  $'last\nset a 1\nget a\nget b\ncount\nlast\ndel a\ndel a' \
  $'(nil)\nOK\n1\n(nil)\n1\na\n1\n0'

expect "incr starts a missing key at 0" \
  $'incr hits 5\nincr hits 10\nget hits' \
  $'5\n15\n15'

expect "incr works on a value stored with set, and with negatives" \
  $'set n 40\nincr n 2\nincr n -50' \
  $'OK\n42\n-8'

expect "incr with an amount that isn't a number" \
  'incr hits lots' \
  "error: 'lots' is not a whole number"

expect "incr on a stored value that isn't a number" \
  $'set name matt\nincr name 1\nget name' \
  $'OK\nerror: \'matt\' is not a whole number\nmatt'

expect "wrong number of arguments gives a usage error" \
  $'set a\nget\nincr hits\ncount now' \
  $'error: usage: set <key> <value>\nerror: usage: get <key>\nerror: usage: incr <key> <amount>\nerror: usage: count'

expect "unknown command names the command" \
  $'bogus 1 2\n\nSET a 1' \
  $'error: unknown command \'bogus\'\nerror: unknown command \'SET\''

if grep -q 'unwrap()' "$kv/src/main.rs"; then
  fail "no unwrap() left in main.rs"
else
  pass "no unwrap() left in main.rs"
fi

echo
if [ "$fails" -eq 0 ]; then
  echo "All green. Day 4 done."
else
  echo "$fails check(s) failing."
  exit 1
fi
