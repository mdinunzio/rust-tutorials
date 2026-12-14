#!/usr/bin/env bash
# Day 6 checker. Run from anywhere: ./lessons/day06/check.sh
set -u
root="$(cd "$(dirname "$0")/../.." && pwd)"
kv="$root/kv"
bin="$kv/target/debug/kv"
fails=0

pass() { printf '  \033[32mPASS\033[0m  %s\n' "$1"; }
fail() { printf '  \033[31mFAIL\033[0m  %s\n' "$1"; fails=$((fails + 1)); }

# Feeds commands to kv on stdin and prints its replies, without the
# banner line or the "> " prompts. Extra arguments are passed to kv.
session() {
  local input="$1"
  shift
  printf '%s\n' "$input" | NO_COLOR=1 "$bin" "$@" 2>&1 | sed -E -e '1d' -e 's/^(> )+//'
}

check() {
  local name="$1" got="$2" want="$3"
  if [ "$got" = "$want" ]; then
    pass "$name"
  else
    fail "$name"
    printf '        expected:\n%s\n        got:\n%s\n' "$want" "$got"
  fi
}

echo "Day 6 checks"

if [ -f "$kv/src/backend.rs" ]; then
  pass "src/backend.rs exists"
else
  fail "kv/src/backend.rs is missing (copy the starter files first)"
  exit 1
fi

if (cd "$kv" && cargo build --quiet 2>/dev/null); then
  pass "cargo build succeeds"
else
  fail "cargo build fails (run 'cargo check' inside kv/ to see why)"
  exit 1
fi

check "the default backend still works" \
  "$(session $'set n 40\nincr n 2\nget n\ndel n\ndel n\ncount')" \
  $'OK\n42\n42\n1\n0\n0'

check "keys on an empty store" \
  "$(session 'keys')" \
  '(empty)'

check "--sorted lists keys in order" \
  "$(session $'set pear 1\nset apple 2\nset fig 3\nkeys\ndel fig\nkeys' --sorted)" \
  $'OK\nOK\nOK\napple fig pear\n1\napple pear'

check "the default backend lists every key, in any order" \
  "$(session $'set pear 1\nset apple 2\nset fig 3\nkeys' | tail -1 | tr ' ' '\n' | sort | tr '\n' ' ')" \
  'apple fig pear '

out="$(NO_COLOR=1 "$bin" --bogus </dev/null 2>&1)"
code=$?
if [ "$code" -ne 0 ] && printf '%s' "$out" | grep -q 'Usage'; then
  pass "an unknown flag exits with a failure code"
else
  fail "kv --bogus should fail with a usage error (exit code was $code)"
fi

out="$(cd "$kv" && cargo test 2>&1)"
if [ $? -eq 0 ]; then
  total="$(printf '%s\n' "$out" | sed -n 's/^test result: ok\. \([0-9]*\) passed.*/\1/p' | paste -sd+ - | bc)"
  if [ "$total" -ge 14 ]; then
    pass "cargo test passes ($total tests)"
  else
    fail "cargo test passes, but only runs $total tests (expected at least 14)"
  fi
else
  fail "cargo test fails (run 'cargo test' inside kv/ to see why)"
fi

echo
if [ "$fails" -eq 0 ]; then
  echo "All green. Day 6 done."
else
  echo "$fails check(s) failing."
  exit 1
fi
