//! Tests that make the helper run cargo on the scratch year 2098 in the real workspace.
//! They share one lock, and the guard removes the scratch crate afterwards.
mod common;
use common::{Aoc, Out, repo_root};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

static LOCK: Mutex<()> = Mutex::new(());

struct Scratch {
    root: PathBuf,
    lock_bak: Vec<u8>,
    manifest_bak: Vec<u8>,
    _guard: MutexGuard<'static, ()>,
}

impl Scratch {
    fn new() -> Scratch {
        let guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let root = repo_root();
        let s = Scratch {
            lock_bak: std::fs::read(root.join("Cargo.lock")).unwrap(),
            manifest_bak: std::fs::read(root.join("Cargo.toml")).unwrap(),
            root,
            _guard: guard,
        };
        // A crate left over from an aborted run.
        let _ = std::fs::remove_dir_all(s.root.join("y2098"));
        s
    }
    fn aoc(&self) -> Aoc {
        Aoc::new().env(
            "CARGO_TARGET_DIR",
            self.root.join("target").join("cli-tests"),
        )
    }
    fn file(&self, rel: &str) -> String {
        std::fs::read_to_string(self.root.join(rel)).unwrap()
    }
    fn write(&self, rel: &str, text: &str) {
        let p = self.root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    fn new_day(&self) {
        // With the input in place `new` needs no session and no network.
        self.write("y2098/input/01.txt", "a\nb\nc\n");
        let o = self.aoc().args(&["new", "-y", "2098", "-d", "1"]).run();
        assert_eq!(o.status, 0, "{}", o.stderr);
    }
    fn run(&self, extra: &[&str]) -> Out {
        let mut args = vec!["run", "-y", "2098", "-d", "1"];
        args.extend_from_slice(extra);
        self.aoc().args(&args).run()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.root.join("y2098"));
        let _ = std::fs::write(self.root.join("Cargo.lock"), &self.lock_bak);
        let _ = std::fs::write(self.root.join("Cargo.toml"), &self.manifest_bak);
    }
}

#[test]
fn run_template() {
    let s = Scratch::new();
    s.new_day();
    s.write("y2098/input/01.txt", "a\nb\nc\n");
    let o = s.run(&[]);
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(o.stdout.contains("Advent of Code 2098 - Day 01"));
    assert_eq!(o.stdout.matches("Result = 3").count(), 2, "{}", o.stdout);
}

#[test]
fn run_log() {
    let s = Scratch::new();
    s.new_day();
    s.write("y2098/input/01.txt", "a\n");
    let p = "y2098/src/bin/01.rs";
    let text = s.file(p).replace(
        "start_day(DAY);",
        "start_day(DAY);\n    log::debug!(\"hello from the log\");",
    );
    s.write(p, &text);
    let o = s.run(&[]);
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(!o.stderr.contains("hello from the log"));
    let o = s.run(&["--log"]);
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(o.stderr.contains("hello from the log"), "{}", o.stderr);
}

#[test]
fn run_from_subdirectory() {
    let s = Scratch::new();
    s.new_day();
    s.write("y2098/input/01.txt", "a\n");
    let o = s
        .aoc()
        .cwd(&s.root.join("y2025"))
        .args(&["run", "-y", "2098", "-d", "1"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
}

#[test]
fn template_builds_without_warnings() {
    let s = Scratch::new();
    s.new_day();
    s.write("y2098/input/01.txt", "x\n");
    let o = s.run(&[]);
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(!o.stderr.contains("warning"), "{}", o.stderr);
}

#[test]
fn template_clippy_clean() {
    let s = Scratch::new();
    s.new_day();
    let st = std::process::Command::new("cargo")
        .args([
            "clippy",
            "--quiet",
            "-p",
            "y2098",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ])
        .current_dir(&s.root)
        .env("CARGO_TARGET_DIR", s.root.join("target").join("cli-tests"))
        .output()
        .unwrap();
    assert!(
        st.status.success(),
        "{}",
        String::from_utf8_lossy(&st.stderr)
    );
}

#[test]
fn template_checks_example() {
    let s = Scratch::new();
    s.new_day();
    s.write("y2098/input/01.txt", "a\nb\nc\nd\n");
    s.write("y2098/input/01.example.txt", "a\nb\nc\n");
    s.write("y2098/input/01.answer1.txt", "3");
    let o = s.run(&[]);
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(o.stdout.contains("Example = 3 (ok)"), "{}", o.stdout);
    assert!(o.stdout.contains("Example = 3 (no "), "{}", o.stdout);
    assert_eq!(o.stdout.matches("Result = 4").count(), 2, "{}", o.stdout);
}

#[test]
fn template_mismatch_stops_before_input() {
    let s = Scratch::new();
    s.new_day();
    s.write("y2098/input/01.txt", "a\nb\nc\nd\n");
    s.write("y2098/input/01.example.txt", "a\nb\nc\n");
    s.write("y2098/input/01.answer1.txt", "9");
    let o = s.run(&[]);
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("got 3, expected 9"), "{}", o.stderr);
    assert!(!o.stdout.contains("Result ="));
}

#[test]
fn example_end_to_end() {
    let s = Scratch::new();
    let srv = common::Server::start(&[
        ("/2098/day/1/input", 200, "a\nb\nc\n"),
        (
            "/2098/day/1",
            200,
            include_str!("../../tests/fixtures/page_one_part.html"),
        ),
    ]);
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .args(&["new", "-y", "2098", "-d", "1"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    let o = s.run(&[]);
    assert_eq!(o.status, 1, "{}", o.stdout);
    assert!(o.stderr.contains("got 2, expected 12"), "{}", o.stderr);
}
