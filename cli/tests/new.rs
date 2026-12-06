mod common;
use common::Sandbox;

#[test]
fn new_creates_year_crate() {
    let s = Sandbox::new();
    let o = s.aoc().args(&["new", "-y", "2099", "-d", "1"]).run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(s.file("y2099/Cargo.toml").contains("name = \"y2099\""));
    assert!(s.file("y2099/src/bin/01.rs").contains("use y2099::*;"));
    assert!(
        s.file("y2099/src/bin/01.rs")
            .contains("const DAY: &str = \"01\";")
    );
    assert!(s.file("y2099/src/lib.rs").contains("Advent of Code 2099"));
    assert!(s.exists("y2099/input"));
    assert!(o.stdout.contains("created crate y2099"));
    assert!(o.stdout.contains("created y2099/src/bin/01.rs"));
}

#[test]
fn new_refuses_overwrite() {
    let s = Sandbox::new();
    let args = ["new", "-y", "2099", "-d", "1"];
    assert_eq!(s.aoc().args(&args).run().status, 0);
    let path = "y2099/src/bin/01.rs";
    s.write(path, &format!("{}// mine\n", s.file(path)));
    let o = s.aoc().args(&args).run();
    assert_eq!(o.status, 1);
    assert!(
        o.stderr
            .contains("y2099/src/bin/01.rs exists; not overwritten")
    );
    assert!(s.file(path).contains("// mine"));
}

#[test]
fn options_any_position() {
    let s = Sandbox::new();
    let o = s.aoc().args(&["-d", "2", "-y", "2099", "new"]).run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(s.exists("y2099/src/bin/02.rs"));
}

#[test]
fn leading_zero_day() {
    let s = Sandbox::new();
    let o = s.aoc().args(&["new", "-y", "2099", "-d", "09"]).run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(s.exists("y2099/src/bin/09.rs"));
}

#[test]
fn default_day_out_of_range() {
    let s = Sandbox::new();
    let o = s
        .aoc()
        .env("AOC_TODAY", "2026-11-30")
        .args(&["new", "-y", "2099"])
        .run();
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("day 30 is not in 1-25"));
    assert!(!s.exists("y2099/src/bin/30.rs"));
}

#[test]
fn usage_without_command() {
    let s = Sandbox::new();
    let o = s.aoc().run();
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("usage: cargo aoc"));
}

#[test]
fn relative_aoc_root_works() {
    let s = Sandbox::new();
    let parent = s.path().parent().unwrap();
    let name = s.path().file_name().unwrap();
    let o = s
        .aoc()
        .env("AOC_ROOT", name)
        .cwd(parent)
        .args(&["new", "-y", "2099", "-d", "1"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(s.exists("y2099/src/bin/01.rs"));
}

#[test]
fn run_missing_input() {
    let s = Sandbox::new();
    s.aoc().args(&["new", "-y", "2099", "-d", "1"]).run();
    let o = s.aoc().args(&["run", "-y", "2099", "-d", "1"]).run();
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("missing input"));
}

#[test]
fn run_missing_day_file() {
    let s = Sandbox::new();
    let o = s.aoc().args(&["run", "-y", "2099", "-d", "1"]).run();
    assert_eq!(o.status, 1);
    assert!(
        o.stderr
            .contains("missing y2099/src/bin/01.rs: run cargo aoc new")
    );
}

#[test]
fn run_bad_flag() {
    let s = Sandbox::new();
    let o = s
        .aoc()
        .args(&["run", "--nope", "-y", "2099", "-d", "1"])
        .run();
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("run takes only --debug and --log"));
}
