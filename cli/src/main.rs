mod args;
mod commands;
mod config;
mod http;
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
        args::Command::Submit { ref args } => {
            let (part, answer) = match args.as_slice() {
                [] => (None, None),
                [answer] => (None, Some(answer.as_str())),
                [part, answer, ..] => (Some(part.as_str()), Some(answer.as_str())),
            };
            let ok = commands::submit::cmd_submit(&root, &target, &config, part, answer)?;
            return Ok(if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            });
        }
        args::Command::Leaderboard { all, ref ids } => {
            commands::leaderboard::cmd_leaderboard(&root, &target, &config, all, ids.clone())?
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("aoc: {e:#}");
            ExitCode::FAILURE
        }
    }
}
