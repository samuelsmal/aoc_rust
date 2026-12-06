mod common;
use common::{Sandbox, Server};

const ONE: &str = include_str!("../../tests/fixtures/page_one_part.html");
const TWO: &str = include_str!("../../tests/fixtures/page_two_parts.html");
const NEW_EXAMPLE: &str = include_str!("../../tests/fixtures/page_new_example.html");
const EXCERPT: &str = include_str!("../../tests/fixtures/page_part2_excerpt.html");
const NEW_ARGS: [&str; 5] = ["new", "-y", "2099", "-d", "1"];
const EX_ARGS: [&str; 5] = ["example", "-y", "2099", "-d", "1"];

fn routes(page_status: u16, page: &str) -> Server {
    Server::start(&[
        ("/2099/day/1/input", 200, "x"),
        ("/2099/day/1", page_status, page),
    ])
}

#[test]
fn new_downloads_example() {
    let s = Sandbox::new();
    let srv = routes(200, ONE);
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .args(&NEW_ARGS)
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert_eq!(s.file("y2099/input/01.example.txt"), "1 < 2\nx & y\n");
    assert_eq!(s.file("y2099/input/01.answer1.txt"), "12\n");
    assert!(!s.exists("y2099/input/01.answer2.txt"));
    assert!(!s.exists("y2099/input/01.example2.txt"));
    assert_eq!(s.file("y2099/input/01.txt"), "x");
    assert!(
        o.stdout.contains("wrote 01.answer1.txt: 12"),
        "{}",
        o.stdout
    );
    assert!(
        o.stdout.contains("wrote 01.example.txt (2 lines)"),
        "{}",
        o.stdout
    );
}

#[test]
fn example_adds_part2_keeps_part1() {
    let s = Sandbox::new();
    let srv = routes(200, ONE);
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .args(&NEW_ARGS)
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    s.write("y2099/input/01.answer1.txt", "99");
    let srv = routes(200, TWO);
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .args(&EX_ARGS)
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert_eq!(s.file("y2099/input/01.answer1.txt"), "99");
    assert_eq!(s.file("y2099/input/01.answer2.txt"), "34\n");
    assert!(!s.exists("y2099/input/01.example2.txt"));
    assert!(o.stdout.contains("kept 01.answer1.txt"), "{}", o.stdout);
}

#[test]
fn new_page_without_example_succeeds() {
    let s = Sandbox::new();
    let srv = routes(200, "x");
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .args(&NEW_ARGS)
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(o.stderr.contains("no example found"), "{}", o.stderr);
    assert!(!s.exists("y2099/input/01.example.txt"));
}

#[test]
fn new_page_download_failure_succeeds() {
    let s = Sandbox::new();
    let srv = routes(404, "no");
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .args(&NEW_ARGS)
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(o.stderr.contains("cargo aoc example"), "{}", o.stderr);
    assert!(s.exists("y2099/input/01.txt"));
}

#[test]
fn new_without_session_but_with_input_succeeds() {
    let s = Sandbox::new();
    s.write("y2099/Cargo.toml", "x");
    s.write("y2099/src/bin/.keep", "");
    s.write("y2099/input/01.txt", "x");
    let o = s.aoc().args(&NEW_ARGS).run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(o.stderr.contains("cargo aoc example"), "{}", o.stderr);
    assert!(s.exists("y2099/src/bin/01.rs"));
}

#[test]
fn example_creates_missing_input_dir() {
    let s = Sandbox::new();
    let srv = routes(200, ONE);
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .args(&NEW_ARGS)
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    std::fs::remove_dir_all(s.path().join("y2099/input")).unwrap();
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .args(&EX_ARGS)
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert_eq!(s.file("y2099/input/01.answer1.txt"), "12\n");
}

#[test]
fn example_failure_reports_cause_and_retry() {
    let s = Sandbox::new();
    let srv = routes(404, "no");
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "sekret-cookie-4711")
        .args(&EX_ARGS)
        .run();
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("HTTP status 404"), "{}", o.stderr);
    assert!(o.stderr.contains("cargo aoc example"), "{}", o.stderr);
    assert!(!o.stdout.contains("sekret-cookie-4711"), "{}", o.stdout);
    assert!(!o.stderr.contains("sekret-cookie-4711"), "{}", o.stderr);
}

#[test]
fn example_separate_part2_example() {
    let s = Sandbox::new();
    let srv = routes(200, NEW_EXAMPLE);
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .args(&NEW_ARGS)
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert_eq!(s.file("y2099/input/01.example2.txt"), "5\n6\n");
    assert_eq!(s.file("y2099/input/01.answer2.txt"), "56\n");
}

#[test]
fn example_part2_excerpt_is_not_example2() {
    let s = Sandbox::new();
    let srv = routes(200, EXCERPT);
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .args(&NEW_ARGS)
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(!s.exists("y2099/input/01.example2.txt"));
    assert_eq!(s.file("y2099/input/01.answer2.txt"), "78\n");
}
