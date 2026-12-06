use super::new::day_file;
use crate::args::Target;
use anyhow::{Context, Result, bail};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

pub fn input_file(t: &Target) -> String {
    format!("{}/input/{}.txt", t.crate_name(), t.day2())
}

/// Run the day with cargo from the current directory (the root). Stdout is captured
/// only if `capture`, else it goes through; stderr always goes through.
pub fn run_day(t: &Target, debug: bool, log: bool, capture: bool) -> Result<(ExitStatus, String)> {
    let day_file = day_file(t);
    let input_file = input_file(t);
    if !Path::new(&day_file).is_file() {
        bail!("missing {day_file}: run cargo aoc new");
    }
    if !Path::new(&input_file).is_file() {
        bail!("missing input {input_file}: run cargo aoc input");
    }
    let mut cmd = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    cmd.args(["run", "--quiet"]);
    if !debug {
        cmd.arg("--release");
    }
    cmd.args(["-p", &t.crate_name(), "--bin", &t.day2()]);
    if log {
        cmd.env("RUST_LOG", "debug");
    }
    if capture {
        cmd.stdout(Stdio::piped());
        let out = cmd
            .spawn()
            .context("cannot run cargo")?
            .wait_with_output()?;
        Ok((
            out.status,
            String::from_utf8_lossy(&out.stdout).into_owned(),
        ))
    } else {
        Ok((cmd.status().context("cannot run cargo")?, String::new()))
    }
}

/// Run the day and return the exit code of the child.
pub fn cmd_run(t: &Target, debug: bool, log: bool) -> Result<i32> {
    let (status, _) = run_day(t, debug, log, false)?;
    Ok(status.code().unwrap_or(1))
}
