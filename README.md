# Advent of Code in Rust

My Advent of Code solutions in Rust, all years in one Cargo workspace.

## Layout

```
Cargo.toml      workspace: common + every y* folder
aoc             helper script (see below)
template.rs     template for a new day
common/         crate aoc_common: grid, point2d, point3d, polygon, line2d
y2025/          one crate per year
  src/bin/DD.rs one binary per day
  input/DD.txt  puzzle input (not in git)
```

A day file uses the year crate, which re-exports `aoc_common`:

```rust
use y2026::*;
use y2026::grid::Grid;
```

## Setup

1. Copy `.env.example` to `.env`.
2. Log in to adventofcode.com. In the browser dev tools, copy the value of the cookie `session`.
3. Put it in `.env` as `AOC_SESSION=...`.
4. Optional: set `AOC_USER_AGENT` to a value with your contact info. Advent of Code asks
   automated tools to identify themselves.

## The `aoc` script

All commands use today's year and day. Use `-y YEAR` and `-d DAY` to change them.

| Command | What it does |
| --- | --- |
| `./aoc new` | Make `yYEAR/src/bin/DD.rs` from `template.rs` (and the year crate if needed), then download the input. |
| `./aoc input` | Download the input to `yYEAR/input/DD.txt`, if the file does not exist. |
| `./aoc run [--debug]` | Run the day in release mode (debug mode with `--debug`). |
| `./aoc submit PART [ANSWER]` | Submit an answer after a `y/N` prompt. Without `ANSWER`, the script runs the day and uses the `Result = ` line of that part. |

Examples:

```sh
./aoc new                 # start today's puzzle
./aoc run                 # run it
./aoc submit 1            # run it, submit the part 1 result
./aoc run -y 2025 -d 7    # run an older day
./aoc submit 2 1234 -d 3  # submit 1234 for part 2 of day 3
```

The template counts lines. Replace `part1` and `part2`, put the example in `TEST`,
and set the expected values in the two `assert_eq!` lines.

## Tests

```sh
tests/aoc_test.sh            # all script tests (fake curl, no network)
tests/aoc_test.sh submit     # only tests whose name has "submit"
cargo test --workspace       # Rust tests
```
