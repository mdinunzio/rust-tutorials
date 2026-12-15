#!/usr/bin/env bash
# Day 7 checker. Run from anywhere: ./lessons/day06/check.sh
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

echo "Day 7 checks"

if [ -f "$kv/src/file_backend.rs" ]; then
  pass "src/file_backend.rs exists"
else
  fail "kv/src/file_backend.rs is missing (copy the starter files first)"
  exit 1
fi

if grep -q '^serde_json' "$kv/Cargo.toml" && grep -qE '^serde = .*derive' "$kv/Cargo.toml"; then
  pass "serde (with the derive feature) and serde_json are dependencies"
else
  fail "Cargo.toml needs serde with the derive feature, and serde_json"
fi

if (cd "$kv" && cargo build --quiet 2>/dev/null); then
  pass "cargo build succeeds"
else
  fail "cargo build fails (run 'cargo check' inside kv/ to see why)"
  exit 1
fi

check "the in-memory backends still work" \
  "$(session $'set pear 1\nset apple 2\nincr n 5\nkeys\ndel n\ncount' --sorted)" \
  $'OK\nOK\n5\napple n pear\n1\n2'

log="$(mktemp -t kv-check)"
rm -f "$log"

check "--file: first run" \
  "$(session $'set name matt\nset lang python\nset lang rust\nincr visits 1\ndel name\ncount' --file "$log")" \
  $'OK\nOK\nOK\n1\n1\n2'

check "--file: the log has one line per change" \
  "$(wc -l < "$log" | tr -d ' ')" \
  '5'

check "--file: data survives a restart" \
  "$(session $'get name\nget lang\nincr visits 1\ncount' --file "$log")" \
  $'(nil)\nrust\n2\n2'

check "--file: and a second restart" \
  "$(session 'get visits' --file "$log")" \
  '2'

rm -f "$log"

check "find lists keys with a prefix, sorted" \
  "$(session $'set user:2 bo\nset page:1 home\nset user:1 al\nfind user:\nfind zzz\nfind')" \
  $'OK\nOK\nOK\nuser:1 user:2\n(empty)\nerror: usage: find <prefix>'

out="$(cd "$kv" && cargo test 2>&1)"
if [ $? -eq 0 ]; then
  total="$(printf '%s\n' "$out" | sed -n 's/^test result: ok\. \([0-9]*\) passed.*/\1/p' | paste -sd+ - | bc)"
  if [ "$total" -ge 18 ]; then
    pass "cargo test passes ($total tests)"
  else
    fail "cargo test passes, but only runs $total tests (expected at least 18)"
  fi
else
  fail "cargo test fails (run 'cargo test' inside kv/ to see why)"
fi

echo
if [ "$fails" -eq 0 ]; then
  echo "All green. Day 7 done."
else
  echo "$fails check(s) failing."
  exit 1
fi
