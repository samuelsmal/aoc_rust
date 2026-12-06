pub mod example;
pub mod input;
pub mod leaderboard;
pub mod new;
pub mod run;
pub mod submit;

use anyhow::{Result, bail};
use std::io::Write;
use std::path::Path;

/// Write `bytes` to a new file: into `<path>.part`, then linked to `path`. An existing
/// file is never overwritten, and no `.part` file stays behind on an error.
pub fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let part = std::path::PathBuf::from(part);
    let result = (|| {
        if path.exists() {
            bail!("{} exists; not overwritten", path.display());
        }
        let mut f = std::fs::File::create(&part)
            .map_err(|e| anyhow::anyhow!("cannot write {}: {e}", path.display()))?;
        f.write_all(bytes)
            .map_err(|e| anyhow::anyhow!("cannot write {}: {e}", path.display()))?;
        // A hard link fails if `path` appeared meanwhile, where a rename would replace it.
        std::fs::hard_link(&part, path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                anyhow::anyhow!("{} exists; not overwritten", path.display())
            } else {
                anyhow::anyhow!("cannot write {}: {e}", path.display())
            }
        })
    })();
    let _ = std::fs::remove_file(&part);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn write_new_keeps_existing() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("f");
        write_new(&p, b"one").unwrap();
        let e = write_new(&p, b"two").unwrap_err().to_string();
        assert!(e.ends_with("f exists; not overwritten"), "{e}");
        assert_eq!(std::fs::read(&p).unwrap(), b"one");
        assert!(!d.path().join("f.part").exists());
    }
}
