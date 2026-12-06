use crate::args::Target;
use crate::config::Config;
use crate::http::Client;
use crate::leaderboard::{parse, render};
use anyhow::{Result, bail};
use jiff::tz::TimeZone;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Advent of Code asks for at most one private leaderboard download in 15 minutes.
const MAX_AGE: Duration = Duration::from_secs(15 * 60);

fn mtime(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn is_fresh(path: &Path) -> bool {
    mtime(path).is_some_and(|t| t.elapsed().is_ok_and(|age| age < MAX_AGE))
}

/// Put `bytes` at `path`, replacing an old copy: write `<path>.part`, then rename it.
/// No `.part` file stays behind on an error.
fn replace_file(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    let result = std::fs::write(&part, bytes)
        .and_then(|()| std::fs::rename(&part, path))
        .map_err(|e| anyhow::anyhow!("cannot write {}: {e}", path.display()));
    if result.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    result
}

/// The cache file of leaderboard `id`, at most 15 minutes old. Downloads only if the
/// copy is older; if that fails and an old copy exists, the old copy is used.
fn fetch(root: &Path, t: &Target, cfg: &Config, id: &str) -> Result<PathBuf> {
    let dir = match std::env::var_os("AOC_CACHE_DIR") {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => root.join(".cache"),
    }
    .join("leaderboard");
    let file = dir.join(format!("{}-{id}.json", t.year));
    if is_fresh(&file) {
        return Ok(file);
    }
    let client = Client::new(cfg)?;
    let downloaded = client
        .get(&format!("/{}/leaderboard/private/view/{id}.json", t.year))
        .ok()
        .filter(|body| parse(body).is_some());
    let why = format!(
        "download failed for leaderboard {id} ({}): no access, or session expired?",
        t.year
    );
    match downloaded {
        Some(body) => {
            std::fs::create_dir_all(&dir)
                .map_err(|e| anyhow::anyhow!("cannot create {}: {e}", dir.display()))?;
            replace_file(&file, &body)?;
        }
        None if file.is_file() => eprintln!("aoc: {why}; printing the old copy"),
        None => bail!("{why}"),
    }
    Ok(file)
}

pub fn cmd_leaderboard(
    root: &Path,
    t: &Target,
    cfg: &Config,
    all: bool,
    ids: Vec<String>,
) -> Result<()> {
    let ids: Vec<String> = if ids.is_empty() {
        let list = cfg.leaderboards.as_deref().unwrap_or("");
        let ids: Vec<String> = list
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect();
        if ids.is_empty() {
            bail!(
                "no leaderboard: set AOC_LEADERBOARDS in {} or .env, or run cargo aoc leaderboard ID",
                cfg.global_path.display()
            );
        }
        if let Some(bad) = ids.iter().find(|i| !i.bytes().all(|b| b.is_ascii_digit())) {
            bail!("leaderboard ID '{bad}' in AOC_LEADERBOARDS is not a number");
        }
        ids
    } else {
        ids
    };
    let tz = TimeZone::system();
    let mut out = std::io::stdout().lock();
    for (n, id) in ids.iter().enumerate() {
        let file = fetch(root, t, cfg, id)?;
        let bytes = std::fs::read(&file)
            .map_err(|e| anyhow::anyhow!("cannot read {}: {e}", file.display()))?;
        let Some(board) = parse(&bytes) else {
            bail!("{} is not leaderboard JSON; remove it", file.display());
        };
        let downloaded = mtime(&file)
            .and_then(|m| m.duration_since(SystemTime::UNIX_EPOCH).ok())
            .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
        if n > 0 {
            writeln!(out)?;
        }
        write!(out, "{}", render(&board, id, downloaded, t.day, all, &tz))?;
    }
    Ok(())
}
