pub mod new;
pub mod run;

use anyhow::{Result, bail};
use std::io::Write;
use std::path::Path;

/// Write `bytes` to a new file. An existing file is never overwritten.
pub fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut f = match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
    {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            bail!("{} exists; not overwritten", path.display())
        }
        Err(e) => bail!("cannot write {}: {e}", path.display()),
    };
    f.write_all(bytes)
        .map_err(|e| anyhow::anyhow!("cannot write {}: {e}", path.display()))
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
    }
}
