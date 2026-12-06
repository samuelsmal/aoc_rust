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
    _guard: MutexGuard<'static, ()>,
}

impl Scratch {
    fn new() -> Scratch {
        let guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let root = repo_root();
        let s = Scratch {
            lock_bak: std::fs::read(root.join("Cargo.lock")).unwrap(),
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
        let lock = self.root.join("Cargo.lock");
        if std::fs::read(&lock).ok().as_deref() != Some(&self.lock_bak[..]) {
            let _ = std::fs::write(lock, &self.lock_bak);
        }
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

const RIGHT: &str = include_str!("../../tests/fixtures/right.html");
const COOKIE: &str = "sekret-cookie-4711";

const FIXED_DAY: &str = r#"fn main() {
    y2098::start_day("01");
    println!("=== Part 1 ===");
    println!("Result = 7");
    println!("\n=== Part 2 ===");
    println!("Result = 8");
}
"#;

const PART2_PANICS_DAY: &str = r#"fn main() {
    y2098::start_day("01");
    println!("=== Part 1 ===");
    println!("Result = 7");
    println!("\n=== Part 2 ===");
    panic!("part 2 example check");
}
"#;

const NO_RESULT_DAY: &str = r#"fn main() {
    y2098::start_day("01");
    println!("=== Part 1 ===");
    println!("Result = 7");
}
"#;

impl Scratch {
    /// Submit from a run. The part comes from the solution files: part 2 writes
    /// `01.solution1.txt` first.
    fn submit(&self, srv: &common::Server, stdin: &str, part: &str) -> Out {
        if part == "2" {
            self.write("y2098/input/01.solution1.txt", "7\n");
        }
        let o = self
            .aoc()
            .server(srv)
            .env("AOC_SESSION", COOKIE)
            .stdin(stdin)
            .args(&["submit", "-y", "2098", "-d", "1"])
            .run();
        assert!(!o.stdout.contains(COOKIE), "{}", o.stdout);
        assert!(!o.stderr.contains(COOKIE), "{}", o.stderr);
        o
    }
}

fn answer_server() -> common::Server {
    common::Server::start(&[("/2098/day/1/answer", 200, RIGHT)])
}

#[test]
fn submit_from_run() {
    let s = Scratch::new();
    s.new_day();
    s.write("y2098/src/bin/01.rs", FIXED_DAY);
    let srv = answer_server();
    let o = s.submit(&srv, "y\n", "2");
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(
        o.stdout.contains("Submit 8 for 2098 day 1 part 2?"),
        "{}",
        o.stdout
    );
    // The run's own output goes to stderr.
    assert!(!o.stdout.contains("Result = "), "{}", o.stdout);
    assert!(o.stderr.contains("Result = 7"), "{}", o.stderr);
    let reqs = srv.requests();
    assert_eq!(reqs.len(), 1);
    assert!(reqs[0].body.contains("answer=8"), "{}", reqs[0].body);
    assert_eq!(s.file("y2098/input/01.solution2.txt"), "8\n");
}

#[test]
fn submit_run_panics() {
    let s = Scratch::new();
    s.new_day();
    s.write(
        "y2098/src/bin/01.rs",
        &PART2_PANICS_DAY.replace("println!(\"Result = 7\");", ""),
    );
    let srv = answer_server();
    let o = s.submit(&srv, "y\n", "1");
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("run failed"), "{}", o.stderr);
    assert!(srv.requests().is_empty());
}

#[test]
fn submit_part1_when_part2_fails() {
    let s = Scratch::new();
    s.new_day();
    s.write("y2098/src/bin/01.rs", PART2_PANICS_DAY);
    let srv = answer_server();
    let o = s.submit(&srv, "y\n", "1");
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(
        o.stdout.contains("Submit 7 for 2098 day 1 part 1?"),
        "{}",
        o.stdout
    );
    assert!(o.stderr.contains("run failed after part 1"), "{}", o.stderr);
    assert!(srv.requests()[0].body.contains("answer=7"));
}

#[test]
fn submit_part2_when_part2_fails() {
    let s = Scratch::new();
    s.new_day();
    s.write("y2098/src/bin/01.rs", PART2_PANICS_DAY);
    let srv = answer_server();
    let o = s.submit(&srv, "y\n", "2");
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("run failed"), "{}", o.stderr);
    assert!(srv.requests().is_empty());
}

#[test]
fn submit_no_result_line() {
    let s = Scratch::new();
    s.new_day();
    s.write("y2098/src/bin/01.rs", NO_RESULT_DAY);
    let srv = answer_server();
    let o = s.submit(&srv, "y\n", "2");
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("no result for part 2"), "{}", o.stderr);
    assert!(srv.requests().is_empty());
}
