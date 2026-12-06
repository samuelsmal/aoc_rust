use super::{new::ensure_year, write_new};
use crate::args::Target;
use crate::config::Config;
use crate::http::Client;
use crate::page::extract;
use anyhow::{Result, bail};
use std::path::Path;

/// Download the puzzle page and write the example and answer files that do not exist yet.
pub fn download_example(root: &Path, t: &Target, cfg: &Config) -> Result<()> {
    cfg.require_session()?;
    ensure_year(root, t)?;
    let dir = root.join(t.crate_name()).join("input");
    std::fs::create_dir_all(&dir)?;
    let client = Client::new(cfg)?;
    let page = client
        .get(&format!("/{}/day/{}", t.year, t.day))
        .map_err(|e| anyhow::anyhow!("page download failed for {} day {} ({e})", t.year, t.day))?;
    let e = extract(&String::from_utf8_lossy(&page));
    let day = t.day2();
    let files = [
        (e.example1, "example.txt", false),
        (e.answer1, "answer1.txt", true),
        (e.example2, "example2.txt", false),
        (e.answer2, "answer2.txt", true),
    ];
    let mut found = false;
    for (content, suffix, is_answer) in files {
        let Some(mut content) = content else { continue };
        found = true;
        let name = format!("{day}.{suffix}");
        let path = dir.join(&name);
        if path.exists() {
            println!("kept {name}");
            continue;
        }
        if is_answer {
            content.push('\n');
        }
        write_new(&path, content.as_bytes())?;
        if is_answer {
            println!("wrote {name}: {}", content.trim_end_matches('\n'));
        } else {
            println!("wrote {name} ({} lines)", content.matches('\n').count());
        }
    }
    if !found {
        eprintln!("aoc: no example found on the page");
    }
    Ok(())
}

pub fn cmd_example(root: &Path, t: &Target, cfg: &Config) -> Result<()> {
    cfg.require_session()?;
    if let Err(e) = download_example(root, t, cfg) {
        bail!("{e:#}; run cargo aoc example to retry");
    }
    Ok(())
}
