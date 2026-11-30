#!/usr/bin/env bash
# Tests for ./aoc. Run from anywhere: tests/aoc_test.sh
# Uses year 2099 for scratch crates and a fake curl, so no request leaves this machine.
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
TMP="$(mktemp -d)"
cp Cargo.lock "$TMP/Cargo.lock.bak"
cleanup() {
    rm -rf "$ROOT/y2099"
    cp "$TMP/Cargo.lock.bak" "$ROOT/Cargo.lock"
    rm -rf "$TMP"
}
trap cleanup EXIT

export PATH="$ROOT/tests/fake_curl:$PATH"
export FAKE_CURL_LOG="$TMP/curl.log"
export AOC_ENV_FILE=/dev/null
export AOC_TODAY=2026-12-01
unset AOC_SESSION AOC_USER_AGENT FAKE_CURL_BODY FAKE_CURL_EXIT

FAILED=0
OUT="$TMP/out"
ERR="$TMP/err"

reset() {
    rm -rf "$ROOT/y2099"
    : > "$FAKE_CURL_LOG"
    unset AOC_SESSION AOC_USER_AGENT FAKE_CURL_BODY FAKE_CURL_EXIT
    export AOC_TODAY=2026-12-01
}

# run CMD...: runs ./aoc, stores stdout/stderr, sets STATUS
run() {
    "$ROOT/aoc" "$@" > "$OUT" 2> "$ERR" < "${STDIN_FILE:-/dev/null}"
    STATUS=$?
}

fail() { echo "  $*"; return 1; }
has() { grep -qF -- "$2" "$1" || fail "expected '$2' in $(basename "$1"): $(head -c 400 "$1")"; }
hasnt() { ! grep -qF -- "$2" "$1" || fail "did not expect '$2' in $(basename "$1")"; }
status_is() { [ "$STATUS" -eq "$1" ] || fail "expected exit $1, got $STATUS; stderr: $(head -c 400 "$ERR")"; }
curl_not_called() { [ ! -s "$FAKE_CURL_LOG" ] || fail "curl was called: $(cat "$FAKE_CURL_LOG")"; }

# ---------- Task 3: new / run ----------

test_default_day_out_of_range() {
    export AOC_TODAY=2026-11-30
    run new -y 2099
    status_is 1 && has "$ERR" "day 30 is not in 1-25" && [ ! -e y2099/src/bin/30.rs ]
}

test_leading_zero_day() {
    run new -y 2099 -d 09
    [ -f y2099/src/bin/09.rs ] || fail "09.rs missing; stderr: $(cat "$ERR")"
}

test_new_creates_year_crate() {
    run new -y 2099 -d 1
    has y2099/Cargo.toml 'name = "y2099"' &&
    has y2099/src/bin/01.rs 'use y2099::*;' &&
    has y2099/src/bin/01.rs 'const DAY: &str = "01";' &&
    has y2099/src/lib.rs 'Advent of Code 2099'
}

test_new_refuses_overwrite() {
    run new -y 2099 -d 1
    echo "// mine" >> y2099/src/bin/01.rs
    run new -y 2099 -d 1
    status_is 1 && has y2099/src/bin/01.rs "// mine"
}

test_options_any_position() {
    run -d 2 -y 2099 new
    [ -f y2099/src/bin/02.rs ] || fail "02.rs missing; stderr: $(cat "$ERR")"
}

test_run_missing_input() {
    run new -y 2099 -d 1
    rm -f y2099/input/01.txt
    run run -y 2099 -d 1
    status_is 1 && has "$ERR" "missing input"
}

test_run_template() {
    run new -y 2099 -d 1
    printf 'a\nb\nc\n' > y2099/input/01.txt
    run run -y 2099 -d 1
    status_is 0 && has "$OUT" "Advent of Code 2099 - Day 01" &&
    [ "$(grep -c 'Result = 3' "$OUT")" -eq 2 ] || fail "expected 'Result = 3' twice: $(cat "$OUT")"
}

test_usage() {
    run
    status_is 1 && has "$ERR" "usage"
}

# ---------- Task 4: input ----------

make_day() { "$ROOT/aoc" new -y 2099 -d 1 > /dev/null 2>&1; rm -f y2099/input/01.txt; : > "$FAKE_CURL_LOG"; }

test_input_downloads() {
    make_day
    export AOC_SESSION=testcookie FAKE_CURL_BODY=$'1\n2\n'
    run input -y 2099 -d 1
    status_is 0 &&
    [ "$(cat y2099/input/01.txt)" = $'1\n2' ] || fail "wrong input: $(cat y2099/input/01.txt 2>&1)"
    has "$FAKE_CURL_LOG" "https://adventofcode.com/2099/day/1/input" &&
    has "$FAKE_CURL_LOG" "session=testcookie" &&
    has "$FAKE_CURL_LOG" "aoc_rust bash script"
}

test_input_custom_user_agent() {
    make_day
    export AOC_SESSION=testcookie AOC_USER_AGENT="me-agent" FAKE_CURL_BODY=x
    run input -y 2099 -d 1
    has "$FAKE_CURL_LOG" "me-agent"
}

test_input_failure_leaves_no_file() {
    make_day
    export AOC_SESSION=testcookie FAKE_CURL_EXIT=22 FAKE_CURL_BODY="Please log in"
    run input -y 2099 -d 1
    status_is 1 && has "$ERR" "download failed" &&
    [ ! -e y2099/input/01.txt ] || fail "input file exists: $(cat y2099/input/01.txt)"
}

test_input_existing_not_downloaded() {
    make_day
    export AOC_SESSION=testcookie
    echo old > y2099/input/01.txt
    run input -y 2099 -d 1
    status_is 0 && curl_not_called && has y2099/input/01.txt old
}

test_input_missing_session() {
    make_day
    run input -y 2099 -d 1
    status_is 1 && has "$ERR" "AOC_SESSION is missing" && curl_not_called
}

test_input_env_file() {
    make_day
    printf 'AOC_SESSION=fromfile\n' > "$TMP/env"
    AOC_ENV_FILE="$TMP/env" FAKE_CURL_BODY=x run input -y 2099 -d 1
    has "$FAKE_CURL_LOG" "session=fromfile"
}

test_new_downloads_input() {
    export AOC_SESSION=testcookie FAKE_CURL_BODY=x
    run new -y 2099 -d 3
    status_is 0 && has y2099/input/03.txt x
}

# ---------- runner ----------

for t in $(declare -F | awk '{print $3}' | grep '^test_' | grep -- "${1:-}"); do
    reset
    if ( $t ); then echo "PASS $t"; else echo "FAIL $t"; FAILED=1; fi
done
exit $FAILED
