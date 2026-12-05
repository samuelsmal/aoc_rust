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
  input/DD.example.txt, DD.answer1.txt, DD.answer2.txt, DD.example2.txt
                example and expected example answers (not in git)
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
| `./aoc new` | Make `yYEAR/src/bin/DD.rs` from `template.rs` (and the year crate if needed), then download the input and the example. |
| `./aoc input` | Download the input to `yYEAR/input/DD.txt`, if the file does not exist. |
| `./aoc example` | Download the example and the expected answers from the puzzle page. Keeps existing files. Run it again after part 1 to get the part 2 answer. |
| `./aoc run [--debug] [--log]` | Run the day in release mode (debug mode with `--debug`). With `--log`, print the `log::debug!` lines of the day to stderr. |
| `./aoc submit PART [ANSWER]` | Submit an answer after a `y/N` prompt. Without `ANSWER`, the script runs the day and uses the `Result = ` line of that part. |

Examples:

```sh
./aoc new                 # start today's puzzle
./aoc run                 # run it
./aoc submit 1            # run it, submit the part 1 result
./aoc run -y 2025 -d 7    # run an older day
./aoc submit 2 1234 -d 3  # submit 1234 for part 2 of day 3
```

The template counts lines. Replace `part1` and `part2`. Before each part runs on the
input, the template runs it on `DD.example.txt` (part 2: `DD.example2.txt` if it exists)
and compares the result with `DD.answer1.txt` or `DD.answer2.txt`. If they are not equal,
the program stops. The script guesses the example and the answers from the puzzle page,
so check them: edit a file in `input/` if a guess is wrong. Without an answer file, the
template prints the example result and continues.

## Development

`rust-toolchain.toml` pins the Rust version. rustup installs it on first use.

Git hooks check each commit. Set them up once:

```sh
brew install pre-commit gitleaks
pre-commit install
```

| Hook | What it does |
| --- | --- |
| `cargo fmt` | Formats the Rust code. If it changes files, the commit stops: stage them and commit again. |
| `cargo clippy` | Lints the workspace. Any warning stops the commit. |
| `shellcheck` | Lints `aoc` and the test scripts. |
| `gitleaks` | Scans the staged changes for secrets, including the session cookie (`.gitleaks.toml`). |
| `pre-commit-hooks` | Whitespace, end of file, TOML and YAML syntax, merge conflicts, large files, private keys. |

Run all hooks on all files: `pre-commit run --all-files`.

## Tests

```sh
tests/aoc_test.sh            # all script tests (fake curl, no network)
tests/aoc_test.sh submit     # only tests whose name has "submit"
cargo test --workspace       # Rust tests
```
