use super::{new::ensure_year, write_new};
use crate::args::Target;
use crate::config::Config;
use crate::http::Client;
use anyhow::{Result, bail};
use std::path::Path;

pub fn download_input(root: &Path, t: &Target, cfg: &Config) -> Result<()> {
    let file = format!("{}/input/{}.txt", t.crate_name(), t.day2());
    if root.join(&file).is_file() {
        println!("input exists: {file}");
        return Ok(());
    }
    cfg.require_session()?;
    ensure_year(root, t)?;
    let client = Client::new(cfg)?;
    // The whole body is in memory before any file is written.
    let body = match client.get(&format!("/{}/day/{}/input", t.year, t.day)) {
        Ok(b) => b,
        Err(e) => bail!(
            "download failed for {} day {} (puzzle not open yet, or session expired?); run cargo aoc input to retry ({e})",
            t.year,
            t.day
        ),
    };
    std::fs::create_dir_all(root.join(t.crate_name()).join("input"))?;
    write_new(&root.join(&file), &body)?;
    println!("downloaded {file}");
    Ok(())
}
