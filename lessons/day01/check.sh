#!/usr/bin/env bash
# Day 1 checker. Run from anywhere: ./lessons/day01/check.sh
set -u
root="$(cd "$(dirname "$0")/../.." && pwd)"
kv="$root/kv"
fails=0

pass() { printf '  \033[32mPASS\033[0m  %s\n' "$1"; }
fail() { printf '  \033[31mFAIL\033[0m  %s\n' "$1"; fails=$((fails + 1)); }

echo "Day 1 checks"

if [ -f "$kv/Cargo.toml" ] && [ -f "$kv/src/main.rs" ]; then
  pass "kv/ is a Cargo package with src/main.rs"
else
  fail "no package at kv/ (run 'cargo new kv' from $root)"
  exit 1
fi

if grep -q '^colored' "$kv/Cargo.toml"; then
  pass "colored is listed under [dependencies]"
else
  fail "colored is not in kv/Cargo.toml"
fi

if (cd "$kv" && cargo build --quiet 2>/dev/null); then
  pass "cargo build succeeds"
else
  fail "cargo build fails (run 'cargo build' inside kv/ to see why)"
  exit 1
fi

bin="$kv/target/debug/kv"

out="$(NO_COLOR=1 "$bin" set name matt 2>&1)"
want=$'kv v0.1.0\ncommand: set\nargs: ["name", "matt"]'
if [ "$out" = "$want" ]; then
  pass "kv set name matt"
else
  fail "kv set name matt"
  printf '        expected:\n%s\n        got:\n%s\n' "$want" "$out"
fi

out="$(NO_COLOR=1 "$bin" 2>&1)"
want=$'kv v0.1.0\nusage: kv <command> [args...]'
if [ "$out" = "$want" ]; then
  pass "kv with no arguments prints usage"
else
  fail "kv with no arguments prints usage"
  printf '        expected:\n%s\n        got:\n%s\n' "$want" "$out"
fi

echo
if [ "$fails" -eq 0 ]; then
  echo "All green. Day 1 done."
else
  echo "$fails check(s) failing."
  exit 1
fi
