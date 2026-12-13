#!/usr/bin/env bash
# Day 5 checker. Run from anywhere: ./lessons/day05/check.sh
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

echo "Day 5 checks"

missing=""
for f in lib.rs error.rs command.rs store.rs main.rs; do
  [ -f "$kv/src/$f" ] || missing="$missing $f"
done
if [ -z "$missing" ]; then
  pass "src/ has lib.rs, error.rs, command.rs, store.rs and main.rs"
else
  fail "missing from kv/src:$missing"
  exit 1
fi

if grep -qE '^\s*(pub )?(enum|struct) ' "$kv/src/main.rs"; then
  fail "main.rs should hold no types: they belong in the library"
else
  pass "main.rs holds no logic of its own"
fi

if (cd "$kv" && cargo build --quiet 2>/dev/null); then
  pass "cargo build succeeds"
else
  fail "cargo build fails (run 'cargo check' inside kv/ to see why)"
  exit 1
fi

expect "the program still works" \
  $'set n 40\nincr n 2\nget n\nbogus\ndel n\ncount' \
  $'OK\n42\n42\nerror: unknown command \'bogus\'\n1\n0'

if ls "$kv"/tests/*.rs >/dev/null 2>&1; then
  pass "there is an integration test in kv/tests/"
else
  fail "no integration test found in kv/tests/"
fi

mine="$(grep -c '#\[test\]' "$kv/src/store.rs")"
if [ "$mine" -ge 3 ]; then
  pass "store.rs has a unit test of your own ($mine in total)"
else
  fail "store.rs has $mine unit tests: add one for incr"
fi

out="$(cd "$kv" && cargo test 2>&1)"
if [ $? -eq 0 ]; then
  total="$(printf '%s\n' "$out" | sed -n 's/^test result: ok\. \([0-9]*\) passed.*/\1/p' | paste -sd+ - | bc)"
  if [ "$total" -ge 9 ]; then
    pass "cargo test passes ($total tests)"
  else
    fail "cargo test passes, but only runs $total tests (expected at least 9)"
  fi
else
  fail "cargo test fails (run 'cargo test' inside kv/ to see why)"
fi

echo
if [ "$fails" -eq 0 ]; then
  echo "All green. Day 5 done. Now take the quiz: open lessons/quiz1/quiz.html"
else
  echo "$fails check(s) failing."
  exit 1
fi
