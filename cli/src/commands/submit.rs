use super::run::run_day;
use super::write_new;
use crate::args::Target;
use crate::config::Config;
use crate::http::Client;
use crate::verdict::{parse_verdict, result_line};
use anyhow::{Result, bail};
use std::io::{BufRead, Write};
use std::path::Path;

/// Run the day, show its output on stderr and return the `part`-th result. A run that
/// failed after it printed that result (for example in the next part) still counts: a
/// part prints its result only after its own checks passed.
fn answer_from_run(t: &Target, part: usize) -> Result<String> {
    let (status, out) = run_day(t, false, false, true)?;
    if out.ends_with('\n') {
        eprint!("{out}");
    } else {
        eprintln!("{out}");
    }
    let answer = result_line(&out, part);
    if !status.success() {
        if answer.is_none() {
            bail!("run failed; nothing submitted");
        }
        eprintln!("aoc: run failed after part {part}; using its result");
    }
    answer.ok_or_else(|| {
        anyhow::anyhow!("no result for part {part} in the output; nothing submitted")
    })
}

/// Write an accepted answer to `input/DD.solutionPART.txt`. An existing file is kept,
/// and a different answer in it gets a warning.
pub fn save_solution(root: &Path, t: &Target, part: &str, answer: &str) -> Result<()> {
    let name = format!("{}.solution{part}.txt", t.day2());
    let dir = root.join(t.crate_name()).join("input");
    let file = dir.join(&name);
    if file.exists() {
        let old = std::fs::read_to_string(&file)
            .map_err(|e| anyhow::anyhow!("cannot read {}: {e}", file.display()))?;
        let old = old.trim_end();
        if old == answer {
            println!("kept {name}");
        } else {
            eprintln!("aoc: kept {name} with '{old}', not the accepted '{answer}'; check it");
        }
        return Ok(());
    }
    std::fs::create_dir_all(&dir)
        .map_err(|e| anyhow::anyhow!("cannot write {}: {e}", file.display()))?;
    write_new(&file, format!("{answer}\n").as_bytes())?;
    println!("wrote {name}: {answer}");
    Ok(())
}

/// The next part to submit: 1, or 2 if `DD.solution1.txt` exists. An error if
/// `DD.solution2.txt` also exists.
fn next_part(root: &Path, t: &Target) -> Result<&'static str> {
    let dir = root.join(t.crate_name()).join("input");
    let solved = |part: u8| {
        dir.join(format!("{}.solution{part}.txt", t.day2()))
            .exists()
    };
    match (solved(1), solved(2)) {
        (false, _) => Ok("1"),
        (true, false) => Ok("2"),
        (true, true) => bail!(
            "both parts of {} day {} are solved (input/{}.solution1.txt and \
             {}.solution2.txt exist); use cargo aoc submit PART ANSWER to submit again",
            t.year,
            t.day,
            t.day2(),
            t.day2()
        ),
    }
}

/// Submit an answer. Without `part`, submit the next part (see `next_part`). Returns
/// false for a verdict that is not ok (exit status 1).
pub fn cmd_submit(
    root: &Path,
    t: &Target,
    cfg: &Config,
    part: Option<&str>,
    answer: Option<&str>,
) -> Result<bool> {
    let part = match part {
        Some(p) => p,
        None => next_part(root, t)?,
    };
    if part != "1" && part != "2" {
        bail!("part must be 1 or 2");
    }
    cfg.require_session()?;
    let answer = match answer {
        Some(a) if !a.is_empty() => a.to_string(),
        _ => answer_from_run(t, part.parse()?)?,
    };
    print!(
        "Submit {answer} for {} day {} part {part}? [y/N] ",
        t.year, t.day
    );
    std::io::stdout().flush()?;
    let mut reply = String::new();
    // No input (end of file) is a no.
    let _ = std::io::stdin().lock().read_line(&mut reply);
    println!();
    if !matches!(reply.trim(), "y" | "Y") {
        println!("not submitted");
        return Ok(true);
    }
    let client = Client::new(cfg)?;
    let response = client
        .post_form(
            &format!("/{}/day/{}/answer", t.year, t.day),
            &[("level", part), ("answer", &answer)],
        )
        .map_err(|e| anyhow::anyhow!("submit request failed ({e})"))?;
    let verdict = parse_verdict(&response);
    println!("{}", verdict.line());
    // "already solved" does not say if this answer is the accepted one, so only a
    // right answer is saved.
    if verdict == crate::verdict::Verdict::Right {
        save_solution(root, t, part, &answer)?;
    }
    Ok(verdict.ok())
}
