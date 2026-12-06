// Not every item is used until the commands are added.
#[allow(dead_code)]
mod args;
mod commands;
#[allow(dead_code)]
mod config;
mod http;
#[allow(dead_code)]
mod leaderboard;
mod page;
mod verdict;

use std::path::PathBuf;
use std::process::ExitCode;

/// The repository root: `AOC_ROOT`, else the parent of the crate directory.
fn root() -> PathBuf {
    let path = match std::env::var_os("AOC_ROOT") {
        Some(r) if !r.is_empty() => PathBuf::from(r),
        _ => PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("the crate directory has a parent")
            .to_path_buf(),
    };
    // Absolute, so a relative AOC_ROOT still works after the chdir.
    path.canonicalize().unwrap_or(path)
}

fn run() -> anyhow::Result<ExitCode> {
    let parsed = match args::parse_from(std::env::args_os().skip(1)) {
        Ok(p) => p,
        Err(exit) => {
            if exit.stdout {
                print!("{}", exit.text);
            } else {
                eprint!("{}", exit.text);
            }
            std::process::exit(exit.code);
        }
    };
    let root = root();
    std::env::set_current_dir(&root)?;
    let today = match std::env::var("AOC_TODAY") {
        Ok(t) if !t.is_empty() => t,
        _ => args::today_us_eastern(),
    };
    let target = args::resolve_target(
        parsed.year.as_deref(),
        parsed.day.as_deref(),
        &today,
        &parsed.command,
    )?;
    let config = config::Config::load(&root)?;
    match parsed.command {
        args::Command::New => commands::new::cmd_new(&root, &target, &config)?,
        args::Command::Input => commands::input::download_input(&root, &target, &config)?,
        args::Command::Example => commands::example::cmd_example(&root, &target, &config)?,
        args::Command::Run { debug, log } => {
            let code = commands::run::cmd_run(&target, debug, log)?;
            return Ok(ExitCode::from(u8::try_from(code).unwrap_or(1)));
        }
        args::Command::Submit {
            ref part,
            ref answer,
        } => {
            let ok =
                commands::submit::cmd_submit(&root, &target, &config, part, answer.as_deref())?;
            return Ok(if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            });
        }
        ref other => anyhow::bail!("{} is not implemented yet", command_name(other)),
    }
    Ok(ExitCode::SUCCESS)
}

fn command_name(c: &args::Command) -> &'static str {
    match c {
        args::Command::New => "new",
        args::Command::Input => "input",
        args::Command::Example => "example",
        args::Command::Run { .. } => "run",
        args::Command::Submit { .. } => "submit",
        args::Command::Leaderboard { .. } => "leaderboard",
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("aoc: {e}");
            ExitCode::FAILURE
        }
    }
}
