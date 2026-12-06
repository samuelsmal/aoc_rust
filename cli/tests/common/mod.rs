#![allow(dead_code)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tempfile::TempDir;

pub struct Out {
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
}

/// The repository root: the parent of the `cli` crate directory.
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

pub struct Aoc {
    cmd: Command,
    stdin: Option<String>,
    // Keeps the temporary config and cache directories alive until `run` returns.
    _dirs: TempDir,
}

impl Aoc {
    pub fn new() -> Aoc {
        let dirs = TempDir::new().unwrap();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_aoc"));
        for k in [
            "AOC_SESSION",
            "AOC_USER_AGENT",
            "AOC_LEADERBOARDS",
            "AOC_BASE_URL",
            "AOC_ROOT",
            "RUST_LOG",
        ] {
            cmd.env_remove(k);
        }
        cmd.env("XDG_CONFIG_HOME", dirs.path().join("config"))
            .env("AOC_CACHE_DIR", dirs.path().join("cache"))
            .env("AOC_ENV_FILE", "/dev/null")
            .env("AOC_TODAY", "2026-12-01");
        Aoc {
            cmd,
            stdin: None,
            _dirs: dirs,
        }
    }
    pub fn args(mut self, args: &[&str]) -> Aoc {
        self.cmd.args(args);
        self
    }
    pub fn env(mut self, k: &str, v: impl AsRef<std::ffi::OsStr>) -> Aoc {
        self.cmd.env(k, v);
        self
    }
    pub fn stdin(mut self, text: &str) -> Aoc {
        self.stdin = Some(text.to_string());
        self
    }
    pub fn cwd(mut self, dir: &Path) -> Aoc {
        self.cmd.current_dir(dir);
        self
    }
    pub fn run(mut self) -> Out {
        let mut child = self
            .cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        if let Some(text) = self.stdin.take() {
            // The child may exit without reading its input.
            let _ = stdin.write_all(text.as_bytes());
        }
        drop(stdin);
        let o = child.wait_with_output().unwrap();
        Out {
            status: o.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
        }
    }
}

/// A temporary repository root with the files the helper copies from: `template.rs` and
/// the `y2025` crate shape. Runs with `AOC_ROOT` set to it.
pub struct Sandbox {
    dir: TempDir,
}

impl Sandbox {
    pub fn new() -> Sandbox {
        let s = Sandbox {
            dir: TempDir::new().unwrap(),
        };
        let root = repo_root();
        for rel in ["template.rs", "y2025/Cargo.toml", "y2025/src/lib.rs"] {
            let to = s.dir.path().join(rel);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::copy(root.join(rel), to).unwrap();
        }
        s
    }
    pub fn path(&self) -> &Path {
        self.dir.path()
    }
    pub fn file(&self, rel: &str) -> String {
        std::fs::read_to_string(self.dir.path().join(rel))
            .unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
    }
    pub fn write(&self, rel: &str, text: &str) {
        let p = self.dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    pub fn exists(&self, rel: &str) -> bool {
        self.dir.path().join(rel).exists()
    }
    pub fn aoc(&self) -> Aoc {
        Aoc::new().env("AOC_ROOT", self.dir.path())
    }
}
