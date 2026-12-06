#!/usr/bin/env bash
# Tests for ./aoc. Run from anywhere: tests/aoc_test.sh
# Uses year 2099 for scratch crates and a fake curl, so no request leaves this machine.
# The test_* functions are called through `declare -F` in the runner, which shellcheck cannot see.
# shellcheck disable=SC2329
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT" || exit 1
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
unset AOC_SESSION AOC_USER_AGENT AOC_LEADERBOARDS FAKE_CURL_BODY FAKE_CURL_EXIT
export AOC_CACHE_DIR="$TMP/cache"

FAILED=0
OUT="$TMP/out"
ERR="$TMP/err"

reset() {
    rm -rf "$ROOT/y2099"
    : > "$FAKE_CURL_LOG"
    unset AOC_SESSION AOC_USER_AGENT AOC_LEADERBOARDS FAKE_CURL_BODY FAKE_CURL_EXIT
    export AOC_CACHE_DIR="$TMP/cache"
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

test_run_log() {
    run new -y 2099 -d 1
    printf 'a\n' > y2099/input/01.txt
    perl -pi -e 's/start_day\(DAY\);/start_day(DAY);\n    log::debug!("hello from the log");/' y2099/src/bin/01.rs
    run run -y 2099 -d 1
    status_is 0 && hasnt "$ERR" "hello from the log" || return 1
    run run --log -y 2099 -d 1
    status_is 0 && has "$ERR" "hello from the log"
}

test_run_bad_flag() {
    run new -y 2099 -d 1
    printf 'a\n' > y2099/input/01.txt
    run run --nope -y 2099 -d 1
    status_is 1 && has "$ERR" "run takes only --debug and --log"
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
    status_is 0 || return 1
    [ "$(cat y2099/input/01.txt)" = $'1\n2' ] || fail "wrong input: $(cat y2099/input/01.txt 2>&1)" || return 1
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

test_input_before_new_in_new_year() {
    export AOC_SESSION=testcookie FAKE_CURL_BODY=x
    run input -y 2099 -d 1
    status_is 0 || return 1
    cargo metadata --format-version 1 > /dev/null 2> "$TMP/meta.err" ||
        fail "workspace broken: $(head -c 300 "$TMP/meta.err")" || return 1
    run new -y 2099 -d 1
    status_is 0 && [ -f y2099/src/bin/01.rs ] || fail "01.rs missing"
}

test_new_downloads_input() {
    export AOC_SESSION=testcookie FAKE_CURL_BODY=x
    run new -y 2099 -d 3
    status_is 0 && has y2099/input/03.txt x
}

# ---------- Task 5: submit ----------

FIX="$ROOT/tests/fixtures"
yes_in() { echo "$1" > "$TMP/stdin"; STDIN_FILE="$TMP/stdin"; }

# submit_with FIXTURE ANSWER_OR_EMPTY: answers y, posts with the given fixture as the response
submit_with() {
    make_day
    FAKE_CURL_BODY="$(cat "$FIX/$1")"
    export AOC_SESSION=testcookie FAKE_CURL_BODY
    yes_in y
    run submit -y 2099 -d 1 1 42
}

test_submit_right() {
    submit_with right.html
    status_is 0 && has "$OUT" "right answer" &&
    has "$FAKE_CURL_LOG" "level=1" && has "$FAKE_CURL_LOG" "answer=42" &&
    has "$FAKE_CURL_LOG" "https://adventofcode.com/2099/day/1/answer" &&
    has "$FAKE_CURL_LOG" "session=testcookie"
}

test_submit_right_writes_solution() {
    submit_with right.html
    status_is 0 && has "$OUT" "wrote 01.solution1.txt: 42" &&
    { [ "$(cat y2099/input/01.solution1.txt)" = 42 ] || fail "wrong solution file: $(cat y2099/input/01.solution1.txt 2>&1)"; }
}

test_submit_right_keeps_solution() {
    make_day
    echo 7 > y2099/input/01.solution1.txt
    submit_with right.html
    status_is 0 && has "$ERR" "kept 01.solution1.txt with '7', not the accepted '42'" &&
    { [ "$(cat y2099/input/01.solution1.txt)" = 7 ] || fail "solution file changed"; }
}

test_submit_wrong_writes_no_solution() {
    submit_with wrong_low.html
    status_is 1 && { [ ! -e y2099/input/01.solution1.txt ] || fail "solution file written"; }
}

test_submit_already_writes_no_solution() {
    submit_with already.html
    status_is 0 && { [ ! -e y2099/input/01.solution1.txt ] || fail "solution file written"; }
}

test_submit_wrong_low() {
    submit_with wrong_low.html
    status_is 1 && has "$OUT" "wrong answer (too low)"
}

test_submit_too_recent() {
    submit_with too_recent.html
    status_is 1 && has "$OUT" "too recent: You have 41s left to wait."
}

test_submit_already() {
    submit_with already.html
    status_is 0 && has "$OUT" "already solved"
}

test_submit_unknown() {
    submit_with unknown.html
    status_is 1 && has "$OUT" "unknown response" && has "$OUT" "Something new happened."
}

test_submit_declined() {
    make_day
    export AOC_SESSION=testcookie
    yes_in n
    run submit -y 2099 -d 1 1 42
    status_is 0 && has "$OUT" "not submitted" && curl_not_called
}

test_submit_no_reply_is_no() {
    make_day
    export AOC_SESSION=testcookie
    run submit -y 2099 -d 1 1 42
    status_is 0 && has "$OUT" "not submitted" && curl_not_called
}

test_submit_bad_part() {
    make_day
    export AOC_SESSION=testcookie
    yes_in y
    run submit -y 2099 -d 1 3 42
    status_is 1 && has "$ERR" "part must be 1 or 2" && curl_not_called
}

# day file whose part 1 prints 7 and part 2 prints 8
write_fixed_day() {
    cat > y2099/src/bin/01.rs <<'RS'
fn main() {
    y2099::start_day("01");
    println!("=== Part 1 ===");
    println!("Result = 7");
    println!("\n=== Part 2 ===");
    println!("Result = 8");
}
RS
    echo x > y2099/input/01.txt
}

test_submit_from_run() {
    make_day
    write_fixed_day
    FAKE_CURL_BODY="$(cat "$FIX/right.html")"
    export AOC_SESSION=testcookie FAKE_CURL_BODY
    yes_in y
    run submit -y 2099 -d 1 2
    status_is 0 && has "$OUT" "Submit 8 for 2099 day 1 part 2?" && has "$FAKE_CURL_LOG" "answer=8"
}

test_submit_run_panics() {
    make_day
    printf 'fn main() { panic!("sample assert"); }\n' > y2099/src/bin/01.rs
    echo x > y2099/input/01.txt
    export AOC_SESSION=testcookie
    yes_in y
    run submit -y 2099 -d 1 1
    status_is 1 && has "$ERR" "run failed" && curl_not_called
}

# day file whose part 1 prints 7 and whose part 2 then panics
write_part2_panics_day() {
    cat > y2099/src/bin/01.rs <<'RS'
fn main() {
    y2099::start_day("01");
    println!("=== Part 1 ===");
    println!("Result = 7");
    println!("\n=== Part 2 ===");
    panic!("part 2 example check");
}
RS
    echo x > y2099/input/01.txt
}

test_submit_part1_when_part2_fails() {
    make_day
    write_part2_panics_day
    FAKE_CURL_BODY="$(cat "$FIX/right.html")"
    export AOC_SESSION=testcookie FAKE_CURL_BODY
    yes_in y
    run submit -y 2099 -d 1 1
    status_is 0 && has "$OUT" "Submit 7 for 2099 day 1 part 1?" && has "$FAKE_CURL_LOG" "answer=7" &&
        has "$ERR" "run failed after part 1"
}

test_submit_part2_when_part2_fails() {
    make_day
    write_part2_panics_day
    export AOC_SESSION=testcookie
    yes_in y
    run submit -y 2099 -d 1 2
    status_is 1 && has "$ERR" "run failed" && curl_not_called
}

test_submit_no_result_line() {
    make_day
    printf 'fn main() { println!("Result = 5"); }\n' > y2099/src/bin/01.rs
    echo x > y2099/input/01.txt
    export AOC_SESSION=testcookie
    yes_in y
    run submit -y 2099 -d 1 2
    status_is 1 && has "$ERR" "no result for part 2" && curl_not_called
}

# ---------- Small fixes after review ----------

test_default_day_uses_us_eastern() {
    unset AOC_TODAY
    PATH="$ROOT/tests/fake_date:$PATH" FAKE_DATE_NY=2026-12-01 FAKE_DATE_LOCAL=2026-12-02 \
        run new -y 2099
    [ -f y2099/src/bin/01.rs ] && [ ! -e y2099/src/bin/02.rs ] ||
        fail "expected 01.rs only; stderr: $(cat "$ERR")"
}

test_new_download_failure_hints_input() {
    export AOC_SESSION=testcookie FAKE_CURL_EXIT=22
    run new -y 2099 -d 1
    status_is 1 && has "$ERR" "./aoc input"
}

# cookie_only_in_config: the cookie must not be a curl argument (visible in ps)
cookie_only_in_config() {
    has "$FAKE_CURL_LOG" 'config: cookie = "session=testcookie"' || return 1
    ! grep -v '^config: ' "$FAKE_CURL_LOG" | grep -q testcookie || fail "cookie in arguments: $(cat "$FAKE_CURL_LOG")"
}

test_input_cookie_not_in_arguments() {
    make_day
    export AOC_SESSION=testcookie FAKE_CURL_BODY=x
    run input -y 2099 -d 1
    status_is 0 && cookie_only_in_config
}

test_submit_cookie_not_in_arguments() {
    submit_with right.html
    status_is 0 && cookie_only_in_config
}

test_env_file_formats() {
    make_day
    printf 'export AOC_SESSION="testcookie" # my cookie\r\n# comment\r\n' > "$TMP/env"
    AOC_ENV_FILE="$TMP/env" FAKE_CURL_BODY=x run input -y 2099 -d 1
    status_is 0 && cookie_only_in_config
}

test_env_file_plain_value_with_comment() {
    make_day
    printf 'AOC_SESSION=testcookie   # my cookie\n' > "$TMP/env"
    AOC_ENV_FILE="$TMP/env" FAKE_CURL_BODY=x run input -y 2099 -d 1
    status_is 0 && cookie_only_in_config
}

test_part_file_ignored_by_git() {
    git check-ignore -q y2099/input/01.txt.part || fail "01.txt.part not ignored"
}

test_template_builds_without_warnings() {
    run new -y 2099 -d 1
    echo x > y2099/input/01.txt
    run run -y 2099 -d 1
    status_is 0 && hasnt "$ERR" "warning"
}

test_template_clippy_clean() {
    run new -y 2099 -d 1
    cargo clippy --quiet -p y2099 --all-targets -- -D warnings > "$OUT" 2>&1 ||
        fail "clippy warnings in a new day: $(head -c 600 "$OUT")"
}

test_agent_files_ignored_by_git() {
    local f
    for f in docs/superpowers/plans/x.md docs/superpowers/specs/x.md .superpowers/x .claude/x \
             CLAUDE.md AGENTS.md .cursor/x .codex/x .aider.conf.yml .gemini/x GEMINI.md; do
        git check-ignore -q "$f" || fail "$f not ignored" || return 1
    done
}

# ---------- example ----------

test_template_checks_example() {
    run new -y 2099 -d 1
    printf 'a\nb\nc\nd\n' > y2099/input/01.txt
    printf 'a\nb\nc\n' > y2099/input/01.example.txt
    printf '3\n' > y2099/input/01.answer1.txt
    run run -y 2099 -d 1
    status_is 0 && has "$OUT" "Example = 3 (ok)" && has "$OUT" "Example = 3 (no " &&
    [ "$(grep -c 'Result = 4' "$OUT")" -eq 2 ] || fail "expected 'Result = 4' twice: $(cat "$OUT")"
}

test_template_mismatch_stops_before_input() {
    run new -y 2099 -d 1
    printf 'a\nb\nc\nd\n' > y2099/input/01.txt
    printf 'a\nb\nc\n' > y2099/input/01.example.txt
    printf '9\n' > y2099/input/01.answer1.txt
    run run -y 2099 -d 1
    status_is 1 && has "$ERR" "got 3, expected 9" && hasnt "$OUT" "Result ="
}

# page FIXTURE: the input download returns "x", the puzzle page returns the fixture
page() { export AOC_SESSION=testcookie FAKE_CURL_BODY=x FAKE_CURL_PAGE="$FIX/$1"; }

test_new_downloads_example() {
    page page_one_part.html
    run new -y 2099 -d 1
    status_is 0 || return 1
    [ "$(cat y2099/input/01.example.txt)" = $'1 < 2\nx & y' ] || fail "example: $(cat y2099/input/01.example.txt)" || return 1
    [ "$(cat y2099/input/01.answer1.txt)" = 12 ] && [ ! -e y2099/input/01.answer2.txt ] &&
    [ "$(cat y2099/input/01.txt)" = x ] && has "$FAKE_CURL_LOG" "https://adventofcode.com/2099/day/1" &&
    has "$OUT" "wrote 01.answer1.txt: 12"
}

test_example_adds_part2_keeps_part1() {
    page page_one_part.html; run new -y 2099 -d 1
    echo 99 > y2099/input/01.answer1.txt
    page page_two_parts.html; run example -y 2099 -d 1
    status_is 0 && [ "$(cat y2099/input/01.answer1.txt)" = 99 ] &&
    [ "$(cat y2099/input/01.answer2.txt)" = 34 ] && [ ! -e y2099/input/01.example2.txt ] &&
    has "$OUT" "kept 01.answer1.txt"
}

test_example_separate_part2_example() {
    page page_new_example.html; run new -y 2099 -d 1
    [ "$(cat y2099/input/01.example2.txt)" = $'5\n6' ] && [ "$(cat y2099/input/01.answer2.txt)" = 56 ] ||
        fail "example2/answer2 wrong; out: $(cat "$OUT"); err: $(cat "$ERR")"
}

test_example_part2_excerpt_is_not_example2() {
    page page_part2_excerpt.html; run new -y 2099 -d 1
    status_is 0 && [ ! -e y2099/input/01.example2.txt ] && [ "$(cat y2099/input/01.answer2.txt)" = 78 ] ||
        fail "example2 must not exist; out: $(cat "$OUT")"
}

test_new_page_without_example_succeeds() {
    export AOC_SESSION=testcookie FAKE_CURL_BODY=x    # the page is "x" too
    run new -y 2099 -d 1
    status_is 0 && has "$ERR" "no example found" && [ ! -e y2099/input/01.example.txt ]
}

test_new_page_download_failure_succeeds() {
    page page_one_part.html; export FAKE_CURL_PAGE=/nonexistent
    run new -y 2099 -d 1
    status_is 0 && has "$ERR" "./aoc example" && [ -f y2099/input/01.txt ]
}

test_example_cookie_not_in_arguments() {
    make_day; page page_one_part.html; run example -y 2099 -d 1
    status_is 0 && cookie_only_in_config
}

test_new_without_session_but_with_input_succeeds() {
    page page_one_part.html; run new -y 2099 -d 1
    rm y2099/src/bin/01.rs
    unset AOC_SESSION
    run new -y 2099 -d 1
    status_is 0 && has "$ERR" "./aoc example" && [ -f y2099/src/bin/01.rs ]
}

test_example_creates_missing_input_dir() {
    make_day; rm -rf y2099/input
    page page_one_part.html; run example -y 2099 -d 1
    status_is 0 && [ "$(cat y2099/input/01.answer1.txt 2>&1)" = 12 ] ||
        fail "answer1 missing; out: $(cat "$OUT"); err: $(cat "$ERR")"
}

test_example_end_to_end() {
    page page_one_part.html; run new -y 2099 -d 1
    run run -y 2099 -d 1    # the template counts 2 example lines, the answer file says 12
    status_is 1 && has "$ERR" "got 2, expected 12"
}

# ---------- leaderboard ----------

board() {
    FAKE_CURL_BODY="$(cat "$FIX/leaderboard.json")"
    export AOC_SESSION=testcookie FAKE_CURL_BODY
    export AOC_CACHE_DIR="$TMP/cache" AOC_LEADERBOARDS=3001400
    rm -rf "$TMP/cache"
}
curl_calls() { grep -c 'leaderboard/private/view' "$FAKE_CURL_LOG"; }
# line_of FILE TEXT: number of the first line of FILE that has TEXT
line_of() { grep -nF -- "$2" "$1" | head -1 | cut -d: -f1; }

test_leaderboard_ranking() {
    board; run leaderboard -y 2099
    status_is 0 && has "$FAKE_CURL_LOG" "https://adventofcode.com/2099/leaderboard/private/view/3001400.json" &&
    has "$OUT" "Bőb Smith" && has "$OUT" "(anonymous user #333)" || return 1
    [ "$(line_of "$OUT" "Bőb Smith")" -lt "$(line_of "$OUT" "Alice")" ] &&
    [ "$(line_of "$OUT" "Alice")" -lt "$(line_of "$OUT" "anonymous")" ] || fail "wrong order: $(cat "$OUT")"
}

test_leaderboard_day_times_utc_and_local() {
    board; TZ=Asia/Kolkata run leaderboard -y 2099 -d 1
    status_is 0 && has "$OUT" "Day 1" && has "$OUT" "2026-12-01T05:12:03Z" &&
    has "$OUT" "2026-12-01T10:42:03+05:30" && has "$OUT" "2026-12-01T11:00:00+05:30" || return 1
    # Bob has part 2 first, so he is first in the day table too.
    local day_line; day_line="$(line_of "$OUT" "Day 1")"
    tail -n "+$day_line" "$OUT" > "$TMP/day"
    [ "$(line_of "$TMP/day" "Bőb Smith")" -lt "$(line_of "$TMP/day" "Alice")" ] || fail "day order: $(cat "$TMP/day")"
    hasnt "$TMP/day" "anonymous"
}

test_leaderboard_default_day_is_today() {
    board; export AOC_TODAY=2099-12-02; run leaderboard
    status_is 0 && has "$OUT" "Day 2" && has "$OUT" "2026-12-02T05:40:00Z" && hasnt "$OUT" "Day 1"
}

test_leaderboard_all_days() {
    board; run leaderboard --all -y 2099
    status_is 0 && has "$OUT" "Day 1" && has "$OUT" "Day 2"
}

test_leaderboard_out_of_season_default_day() {
    board; export AOC_TODAY=2099-12-28; run leaderboard
    status_is 0 && has "$OUT" "Alice" && hasnt "$OUT" "Day "
}

test_leaderboard_bad_day_given() {
    board; run leaderboard -y 2099 -d 30
    status_is 1 && has "$ERR" "day 30 is not in 1-25"
}

test_leaderboard_uses_cache() {
    board; run leaderboard -y 2099; run leaderboard -y 2099
    status_is 0 && has "$OUT" "Alice" && [ "$(curl_calls)" -eq 1 ] || fail "curl calls: $(curl_calls)"
}

test_leaderboard_stale_cache_downloads() {
    board; run leaderboard -y 2099
    touch -t 202001010000 "$TMP/cache/leaderboard/2099-3001400.json"
    run leaderboard -y 2099
    status_is 0 && [ "$(curl_calls)" -eq 2 ] || fail "curl calls: $(curl_calls)"
}

test_leaderboard_failure_keeps_old_cache() {
    board; run leaderboard -y 2099
    touch -t 202001010000 "$TMP/cache/leaderboard/2099-3001400.json"
    export FAKE_CURL_BODY='<html>log in</html>'
    run leaderboard -y 2099
    status_is 0 && has "$OUT" "Alice" && has "$ERR" "old copy" &&
    [ ! -e "$TMP/cache/leaderboard/2099-3001400.json.part" ]
}

test_leaderboard_invalid_response() {
    board; export FAKE_CURL_BODY='<html>log in</html>'
    run leaderboard -y 2099
    status_is 1 && has "$ERR" "3001400" && [ -z "$(ls -A "$TMP/cache/leaderboard")" ]
}

test_leaderboard_download_failure() {
    board; export FAKE_CURL_EXIT=22
    run leaderboard -y 2099
    status_is 1 && has "$ERR" "3001400" && [ -z "$(ls -A "$TMP/cache/leaderboard")" ]
}

test_leaderboard_no_id() {
    board; unset AOC_LEADERBOARDS; run leaderboard -y 2099
    status_is 1 && has "$ERR" "AOC_LEADERBOARDS" && curl_not_called
}

test_leaderboard_id_argument_and_list() {
    board; export AOC_LEADERBOARDS="11, 22"; run leaderboard -y 2099
    status_is 0 && has "$FAKE_CURL_LOG" "view/11.json" && has "$FAKE_CURL_LOG" "view/22.json" || return 1
    : > "$FAKE_CURL_LOG"; run leaderboard 33 -y 2099
    status_is 0 && has "$FAKE_CURL_LOG" "view/33.json" && hasnt "$FAKE_CURL_LOG" "view/11.json"
}

test_leaderboard_bad_argument() {
    board; run leaderboard abc -y 2099
    status_is 1 && has "$ERR" "leaderboard takes" && curl_not_called
}

test_leaderboard_missing_session() {
    board; unset AOC_SESSION; run leaderboard -y 2099
    status_is 1 && has "$ERR" "AOC_SESSION" && curl_not_called
}

test_leaderboard_cookie_not_in_arguments() {
    board; run leaderboard -y 2099
    status_is 0 && cookie_only_in_config
}

test_leaderboard_cache_ignored_by_git() {
    git check-ignore -q .cache/leaderboard/2026-1.json || fail ".cache is not ignored"
}

# ---------- runner ----------

for t in $(declare -F | awk '{print $3}' | grep '^test_' | grep -- "${1:-}"); do
    reset
    if ( $t ); then echo "PASS $t"; else echo "FAIL $t"; FAILED=1; fi
done
exit $FAILED
