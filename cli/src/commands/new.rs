use super::write_new;
use crate::args::Target;
use crate::config::Config;
use anyhow::{Context, Result, bail};
use std::path::Path;

/// Make the year crate from the `y2025` shape if it does not exist.
pub fn ensure_year(root: &Path, t: &Target) -> Result<()> {
    let krate = root.join(t.crate_name());
    if krate.join("Cargo.toml").is_file() {
        return Ok(());
    }
    std::fs::create_dir_all(krate.join("src/bin"))?;
    std::fs::create_dir_all(krate.join("input"))?;
    let manifest = std::fs::read_to_string(root.join("y2025/Cargo.toml"))
        .context("cannot read y2025/Cargo.toml")?
        .replacen(
            "name = \"y2025\"",
            &format!("name = \"{}\"", t.crate_name()),
            1,
        );
    let lib = std::fs::read_to_string(root.join("y2025/src/lib.rs"))
        .context("cannot read y2025/src/lib.rs")?
        .replacen(
            "Advent of Code 2025",
            &format!("Advent of Code {}", t.year),
            1,
        );
    std::fs::write(krate.join("src/lib.rs"), lib)?;
    std::fs::write(krate.join("Cargo.toml"), manifest)?;
    println!("created crate {}", t.crate_name());
    Ok(())
}

pub fn day_file(t: &Target) -> String {
    format!("{}/src/bin/{}.rs", t.crate_name(), t.day2())
}

pub fn cmd_new(root: &Path, t: &Target, cfg: &Config) -> Result<()> {
    let file = day_file(t);
    if root.join(&file).exists() {
        bail!("{file} exists; not overwritten");
    }
    ensure_year(root, t)?;
    let template =
        std::fs::read_to_string(root.join("template.rs")).context("cannot read template.rs")?;
    let text = template
        .replace("YEAR_PLACEHOLDER", &t.year.to_string())
        .replace("DAY_PLACEHOLDER", &t.day2());
    write_new(&root.join(&file), text.as_bytes())?;
    println!("created {file}");
    super::input::download_input(root, t, cfg)?;
    if let Err(e) = super::example::download_example(root, t, cfg) {
        eprintln!("aoc: example download failed ({e:#}); run cargo aoc example to retry");
    }
    Ok(())
}
