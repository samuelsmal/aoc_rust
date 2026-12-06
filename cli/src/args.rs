use anyhow::{Result, bail};
use clap::{Parser, Subcommand};

pub const USAGE: &str = "\
usage: cargo aoc COMMAND [-y YEAR] [-d DAY] [ARGS]

Commands:
  new                   Make the day file from template.rs, download the input and the example.
  input                 Download the input (skipped if the file exists).
  example               Download the example and the expected example answers from the
                        puzzle page. Existing files are kept. Run it again after part 1
                        to get the part 2 answer.
  run [--debug] [--log] Run the day (release build; debug build with --debug).
                        --log prints the day's log::debug! lines (RUST_LOG=debug).
  submit [[PART] ANSWER]
                        Submit an answer. Without PART, submit part 1, or part 2 if
                        input/DD.solution1.txt exists (stop if DD.solution2.txt also
                        exists). One argument is always the ANSWER. Without ANSWER,
                        run the day and use the \"Result = \" line of that part.
                        After a right answer, write it to input/DD.solutionPART.txt
                        (an existing file is kept).
  leaderboard [--all] [ID...]
                        Print the ranking of each private leaderboard, then the
                        times of each part of the day (UTC and local time).
                        --all prints the times of all days. Without ID, use
                        AOC_LEADERBOARDS. A download is kept for 15 minutes.

Options (any position):
  -y YEAR   Default: the current year.
  -d DAY    Default: the current day. Must be 1-25.

Configuration, first match wins: the process environment, then .env in the
repository root (or the file named by AOC_ENV_FILE), then the global file
$XDG_CONFIG_HOME/aoc/config (else ~/.config/aoc/config).
Keys: AOC_SESSION (required for input, submit and leaderboard), AOC_USER_AGENT
(optional), AOC_LEADERBOARDS (private leaderboard IDs, separated by spaces or commas).
";

#[derive(Subcommand, Debug, Clone, PartialEq, Eq)]
pub enum Command {
    New,
    Input,
    Example,
    Run {
        #[arg(long)]
        debug: bool,
        #[arg(long)]
        log: bool,
    },
    /// `[[PART] ANSWER]`: one value is the answer, two are the part and the answer.
    Submit {
        #[arg(num_args = 0..=2, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    Leaderboard {
        #[arg(long)]
        all: bool,
        ids: Vec<String>,
    },
}

#[derive(Parser, Debug)]
#[command(
    bin_name = "cargo aoc",
    disable_help_flag = true,
    disable_help_subcommand = true
)]
struct Cli {
    #[arg(short = 'y', global = true)]
    year: Option<String>,
    #[arg(short = 'd', global = true)]
    day: Option<String>,
    #[command(subcommand)]
    command: Option<Command>,
}

/// The parsed command line. `year` and `day` are not validated yet; see `resolve_target`.
#[derive(Debug)]
pub struct Parsed {
    pub year: Option<String>,
    pub day: Option<String>,
    pub command: Command,
}

/// A command line that ends the program without running a command.
#[derive(Debug, PartialEq, Eq)]
pub struct Exit {
    pub code: i32,
    /// True: print `text` on stdout, else on stderr.
    pub stdout: bool,
    pub text: String,
}

fn fail(text: String) -> Exit {
    Exit {
        code: 1,
        stdout: false,
        text,
    }
}

pub fn parse_from<I, S>(args: I) -> Result<Parsed, Exit>
where
    I: IntoIterator<Item = S>,
    S: Into<std::ffi::OsString> + Clone,
{
    let argv: Vec<std::ffi::OsString> = std::iter::once("aoc".into())
        .chain(args.into_iter().map(Into::into))
        .collect();
    if argv.iter().skip(1).any(|a| a == "-h" || a == "--help") {
        return Err(Exit {
            code: 0,
            stdout: true,
            text: USAGE.to_string(),
        });
    }
    let cli = match Cli::try_parse_from(&argv) {
        Ok(cli) => cli,
        Err(e) => {
            let words: Vec<_> = argv.iter().map(|a| a.to_string_lossy()).collect();
            let has = |w: &str| words.iter().any(|a| a == w);
            let unknown = matches!(
                e.kind(),
                clap::error::ErrorKind::UnknownArgument | clap::error::ErrorKind::InvalidSubcommand
            );
            if unknown && has("run") {
                return Err(fail("aoc: run takes only --debug and --log\n".into()));
            }
            if unknown && has("leaderboard") {
                return Err(fail(leaderboard_message()));
            }
            return Err(fail(e.to_string()));
        }
    };
    let Some(command) = cli.command else {
        return Err(fail(USAGE.to_string()));
    };
    if let Command::Leaderboard { ids, .. } = &command
        && ids
            .iter()
            .any(|i| i.is_empty() || !i.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(fail(leaderboard_message()));
    }
    Ok(Parsed {
        year: cli.year,
        day: cli.day,
        command,
    })
}

fn leaderboard_message() -> String {
    "aoc: leaderboard takes only --all and leaderboard IDs (numbers)\n".into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    pub year: u16,
    /// 1-25, or 0 for "no day" (leaderboard out of season only).
    pub day: u8,
}

impl Target {
    pub fn crate_name(&self) -> String {
        format!("y{}", self.year)
    }
    pub fn day2(&self) -> String {
        format!("{:02}", self.day)
    }
}

/// Puzzles open at midnight US Eastern time, so "today" is the date there.
pub fn today_us_eastern() -> String {
    jiff::Timestamp::now()
        .in_tz("America/New_York")
        .expect("America/New_York is a known time zone")
        .strftime("%Y-%m-%d")
        .to_string()
}

pub fn resolve_target(
    year: Option<&str>,
    day: Option<&str>,
    today: &str,
    command: &Command,
) -> Result<Target> {
    let (today_year, today_day) = today.split_once('-').unwrap_or((today, ""));
    let today_day = today_day.rsplit('-').next().unwrap_or("");
    let year_s = year.unwrap_or(today_year);
    let day_s = day.unwrap_or(today_day);
    if year_s.len() != 4 || !year_s.bytes().all(|b| b.is_ascii_digit()) {
        bail!("year '{year_s}' is not a four-digit year");
    }
    if day_s.is_empty() || day_s.len() > 2 || !day_s.bytes().all(|b| b.is_ascii_digit()) {
        bail!("day '{day_s}' is not a number");
    }
    let n: u8 = day_s.parse()?;
    if !(1..=25).contains(&n) {
        // Out of season, the leaderboard has no "today": it prints the ranking only.
        if matches!(command, Command::Leaderboard { .. }) && day.is_none() {
            return Ok(Target {
                year: year_s.parse()?,
                day: 0,
            });
        }
        bail!("day {n} is not in 1-25; use -d DAY");
    }
    Ok(Target {
        year: year_s.parse()?,
        day: n,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;
    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }
    fn t(y: Option<&str>, d: Option<&str>, today: &str, c: Command) -> anyhow::Result<Target> {
        resolve_target(y, d, today, &c)
    }
    #[test]
    fn defaults_from_today() {
        let x = t(None, None, "2026-12-06", Command::New).unwrap();
        assert_eq!((x.year, x.day2().as_str()), (2026, "06"));
    }
    #[test]
    fn today_us_eastern_is_a_date() {
        let d = today_us_eastern();
        let parts: Vec<&str> = d.split('-').collect();
        assert_eq!(parts.iter().map(|p| p.len()).collect::<Vec<_>>(), [4, 2, 2]);
        assert!(parts.iter().all(|p| p.bytes().all(|b| b.is_ascii_digit())));
    }
    #[test]
    fn leading_zero_day() {
        assert_eq!(
            t(Some("2099"), Some("09"), "2026-12-01", Command::New)
                .unwrap()
                .day,
            9
        );
    }
    #[test]
    fn out_of_range_default() {
        assert!(
            t(None, None, "2026-11-30", Command::New)
                .unwrap_err()
                .to_string()
                .contains("day 30 is not in 1-25; use -d DAY")
        );
    }
    #[test]
    fn leaderboard_out_of_season_default_is_day0() {
        assert_eq!(
            t(
                None,
                None,
                "2099-12-28",
                Command::Leaderboard {
                    all: false,
                    ids: vec![]
                }
            )
            .unwrap()
            .day,
            0
        );
    }
    #[test]
    fn leaderboard_bad_day_given() {
        assert!(
            t(
                None,
                Some("30"),
                "2099-12-01",
                Command::Leaderboard {
                    all: false,
                    ids: vec![]
                }
            )
            .is_err()
        );
    }
    #[test]
    fn bad_year() {
        assert!(
            t(Some("26"), None, "2026-12-01", Command::New)
                .unwrap_err()
                .to_string()
                .contains("is not a four-digit year")
        );
    }
    #[test]
    fn bad_day() {
        assert!(
            t(None, Some("x"), "2026-12-01", Command::New)
                .unwrap_err()
                .to_string()
                .contains("is not a number")
        );
    }
}
