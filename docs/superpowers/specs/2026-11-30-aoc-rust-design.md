# aoc_rust: multi-year Advent of Code repository in Rust

## Intent

Solve Advent of Code in Rust from Neovim and the terminal, without RustRover.
Keep all years in one repository. Start with 2025 (moved from `aoc_2025`) and 2026.

## Goals

- One Cargo workspace for all years.
- One shell script, `./aoc`, for the daily work: create a day, get the input, run, submit.
- Keep the current style of a day file: one file with `main()`, inline `TEST` input,
  `assert_eq!` on the sample, `time_snippet!` for the timing.
- Share the helper modules (grid, point2d, point3d, polygon, line2d) between years.

## Non-goals

- No IDE configuration.
- No port of the Python solutions in `../aoc`.
- No macro framework (`cargo-aoc` style) and no rewrite of the 2025 solutions.

## Approaches

- **A. Workspace, one crate per year, plus a shell script.** Picked. The 2025 code moves
  with mechanical changes only, and every year can have its own dependencies.
- B. One crate with one `aoc` binary that dispatches to day modules. Rejected: every 2025
  day must change from `main()` to a module, and every new day needs a registration line.
- C. An existing tool (`cargo-aoc`, `advent-of-code-rust` template). Rejected: one year per
  repository or a different code style, so the 2025 code needs a rewrite.

## Layout

```
aoc_rust/
  Cargo.toml        # [workspace] members = ["common", "y*"], resolver = "3"
  aoc               # bash script, executable
  template.rs       # template for a new day
  .env              # AOC_SESSION=..., not committed
  .gitignore        # target/, .env, y*/input/*.txt
  common/           # crate aoc_common: grid, point2d, point3d, polygon, line2d
  y2025/
    Cargo.toml      # package y2025, depends on aoc_common + the 2025 dependencies
    src/lib.rs      # pub use aoc_common::*; start_day() prints the year
    src/bin/01.rs … 12.rs
    input/          # DD.txt, not committed
  y2026/ …          # same shape, made by `./aoc new`
```

## Changes to the 2025 code

- `use adv_code_2025::*;` becomes `use y2025::*;`.
- `INPUT_FILE` uses `env!("CARGO_MANIFEST_DIR")`, so a day runs from any directory.
- No other change. The 2025 inputs are copied into `y2025/input/`.

## The `./aoc` script

Every command works on the current year and the current day by default, as in
`../aoc/cli.py`. The options `-y YEAR` and `-d DAY` override them, in any command and
in any position. `DAY` is 1–25; the script pads it to two digits.

| Command | Action |
| --- | --- |
| `./aoc new` | Make the year crate if it does not exist. Copy `template.rs` to `yYEAR/src/bin/DD.rs` (refuse to overwrite). Download the input. |
| `./aoc input` | Download the input to `yYEAR/input/DD.txt` if the file does not exist. |
| `./aoc run [--debug]` | `cargo run --release -p yYEAR --bin DD` (debug profile with `--debug`). |
| `./aoc submit PART [ANSWER]` | Post the answer. Without `ANSWER`, run the day and take the `Result = …` line of that part. Show the answer and ask `y/N` before the post. Print the verdict from the response: right, wrong (with too high / too low), too recent (with wait time), or already solved. |

- The script reads `AOC_SESSION` from `.env` and stops with a clear message if it is missing.
- All requests send a `User-Agent` header. The default is a generic value; `AOC_USER_AGENT`
  in `.env` overrides it (Advent of Code asks for contact info there).
- Tools: bash, curl, sed, grep. Nothing to install.

## Repository

- New git repository `aoc_rust` next to `aoc_2025`, plain layout (like `aoc` and `aoc_2025`),
  branch `main`, fresh history, no remote.
- `aoc_2025` stays as it is. The temporary `aoc_2026` folder is deleted.

## Left to the builder

- Exact text of `template.rs` (based on the cleaned `NN.rs`).
- How the verdict is parsed from the HTML response.
- Exact help text of the script.
