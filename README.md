# Advent of Code in Rust

My Advent of Code solutions in Rust, all years in one Cargo workspace.

## Layout

```
Cargo.toml      workspace: common + every y* folder
cli/            crate aoc: the helper behind `cargo aoc` (see below)
template.rs     template for a new day
common/         crate aoc_common: grid, point2d, point3d, polygon, line2d,
                linear (linear equations), rational (exact fractions)
y2025/          one crate per year
  src/bin/DD.rs one binary per day
  input/DD.txt  puzzle input (not in git)
  input/DD.example.txt, DD.answer1.txt, DD.answer2.txt, DD.example2.txt
                example and expected example answers (not in git)
  input/DD.solution1.txt, DD.solution2.txt
                accepted answers for the input (not in git)
```

A day file uses the year crate, which re-exports `aoc_common`:

```rust
use y2026::*;
use y2026::grid::Grid;
```

## Setup

1. Log in to adventofcode.com. In the browser dev tools, copy the value of the cookie `session`.
2. Create the global config file with mode 600, from the template `.env.example`:

   ```sh
   mkdir -p ~/.config/aoc
   cp .env.example ~/.config/aoc/config
   chmod 600 ~/.config/aoc/config
   ```

   If `XDG_CONFIG_HOME` is set, the file is `$XDG_CONFIG_HOME/aoc/config`. The helper warns
   if other users can read it.
3. Put the cookie in it as `AOC_SESSION=...`.
4. Optional: set `AOC_USER_AGENT` to a value with your contact info. Advent of Code asks
   automated tools to identify themselves. The default is `aoc_rust cargo aoc`.
5. Optional: set `AOC_LEADERBOARDS` to the IDs of your private leaderboards, separated by
   spaces or commas. The ID is the number in the URL of the leaderboard page.

The file has one `KEY=VALUE` per line, like `.env.example`.

A `.env` file in the repository root still works (or the file named by `AOC_ENV_FILE`).
The helper reads the settings in this order, and the first match wins:

1. the process environment
2. `.env` in the repository root
3. the global file `~/.config/aoc/config`

## The `cargo aoc` helper

The alias `cargo aoc` (see `.cargo/config.toml`) runs the crate `cli/`. It works from any
folder in the repository. All commands use today's year and day (in US Eastern time, when
the puzzle opens). Use `-y YEAR` and `-d DAY` to change them. They work in any position.
`cargo aoc -h` prints the usage. The first `cargo aoc` after a clean build compiles the TLS
library and can take a minute without output.

| Command | What it does |
| --- | --- |
| `cargo aoc new` | Make `yYEAR/src/bin/DD.rs` from `template.rs` (and the year crate if needed), then download the input and the example. |
| `cargo aoc input` | Download the input to `yYEAR/input/DD.txt`, if the file does not exist. |
| `cargo aoc example` | Download the example and the expected answers from the puzzle page. Keeps existing files. Run it again after part 1 to get the part 2 answer. |
| `cargo aoc run [--debug] [--log]` | Run the day in release mode (debug mode with `--debug`). With `--log`, print the `log::debug!` lines of the day to stderr. |
| `cargo aoc submit [[PART] ANSWER]` | Submit an answer after a `y/N` prompt. Without `PART`, the helper submits part 1, or part 2 if `DD.solution1.txt` exists. If `DD.solution2.txt` also exists, it stops. One argument is always the `ANSWER`. Without `ANSWER`, the helper runs the day and uses the `Result = ` line of that part. After a right answer, it writes the answer to `DD.solution1.txt` or `DD.solution2.txt`, and keeps a file that exists. |
| `cargo aoc leaderboard [--all] [ID...]` | Print the ranking of each private leaderboard (`AOC_LEADERBOARDS`, or the IDs you give). Then print when each member completed each part of the day, in UTC and in local time (ISO 8601). `--all` prints all days. |

Examples:

```sh
cargo aoc new                 # start today's puzzle
cargo aoc run                 # run it
cargo aoc submit              # run it, submit the result of the next part
cargo aoc run -y 2025 -d 7    # run an older day
cargo aoc submit 1234 -d 3    # submit 1234 for the next part of day 3
cargo aoc submit 2 1234 -d 3  # submit 1234 for part 2 of day 3
cargo aoc leaderboard         # ranking and today's part times
cargo aoc leaderboard -d 3    # ranking and the part times of day 3
```

Advent of Code asks tools to download a private leaderboard at most once in 15 minutes.
The helper keeps each download in `.cache/leaderboard/` and uses that copy for 15 minutes.

The template counts lines. Replace `part1` and `part2`. Before each part runs on the
input, the template runs it on `DD.example.txt` (part 2: `DD.example2.txt` if it exists)
and compares the result with `DD.answer1.txt` or `DD.answer2.txt`. If they are not equal,
the program stops. The helper guesses the example and the answers from the puzzle page,
so check them: edit a file in `input/` if a guess is wrong. Without an answer file, the
template prints the example result and continues.

After each part prints its `Result = ` line, the template compares the result with
`DD.solution1.txt` or `DD.solution2.txt`. These files hold the accepted answers, so a
change that breaks a solved day stops the program with an error. Without a solution file,
the template prints `Solution = none` and continues. `cargo aoc submit` writes
a solution file after a right answer. It does not write one for "already solved", because
that response does not show if the answer is correct.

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
| `shellcheck` | Lints shell scripts (there are none now). |
| `gitleaks` | Scans the staged changes for secrets, including the session cookie (`.gitleaks.toml`). |
| `pre-commit-hooks` | Whitespace, end of file, TOML and YAML syntax, merge conflicts, large files, private keys. |

Run all hooks on all files: `pre-commit run --all-files`.

## Tests

```sh
cargo test -p aoc            # tests of the helper (local test server, no network)
cargo test --workspace       # all Rust tests
```
