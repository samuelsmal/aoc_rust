mod common;
use common::{Sandbox, Server};
use std::os::unix::fs::PermissionsExt;

const FAIL: &str = "download failed";

#[test]
fn input_downloads() {
    let s = Sandbox::new();
    let srv = Server::start(&[("/2099/day/1/input", 200, "1\n2\n")]);
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "testcookie")
        .args(&["input", "-y", "2099", "-d", "1"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert_eq!(s.file("y2099/input/01.txt"), "1\n2\n");
    let r = &srv.requests()[0];
    assert_eq!(r.header("cookie"), Some("session=testcookie"));
    assert_eq!(r.header("user-agent"), Some("aoc_rust cargo aoc"));
    assert!(!o.stdout.contains("testcookie") && !o.stderr.contains("testcookie"));
}

#[test]
fn input_custom_user_agent() {
    let s = Sandbox::new();
    let srv = Server::start(&[("/2099/day/1/input", 200, "x")]);
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .env("AOC_USER_AGENT", "me-agent")
        .args(&["input", "-y", "2099", "-d", "1"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert_eq!(srv.requests()[0].header("user-agent"), Some("me-agent"));
}

#[test]
fn input_failure_leaves_no_file() {
    let s = Sandbox::new();
    let srv = Server::start(&[("/2099/day/1/input", 500, "Please log in")]);
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .args(&["input", "-y", "2099", "-d", "1"])
        .run();
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains(FAIL), "{}", o.stderr);
    assert!(o.stderr.contains("HTTP status 500"), "{}", o.stderr);
    assert!(!s.exists("y2099/input/01.txt"));
    assert!(!s.exists("y2099/input/01.txt.part"));
}

#[test]
fn input_redirect_is_failure() {
    let s = Sandbox::new();
    let srv = Server::start(&[("/2099/day/1/input", 302, "login")]);
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .args(&["input", "-y", "2099", "-d", "1"])
        .run();
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains(FAIL), "{}", o.stderr);
    assert!(!s.exists("y2099/input/01.txt"));
    assert_eq!(srv.requests().len(), 1);
}

#[test]
fn input_existing_not_downloaded() {
    let s = Sandbox::new();
    s.write("y2099/Cargo.toml", "x");
    s.write("y2099/input/01.txt", "old");
    let srv = Server::start(&[("/2099/day/1/input", 200, "new")]);
    let o = s
        .aoc()
        .server(&srv)
        .args(&["input", "-y", "2099", "-d", "1"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(o.stdout.contains("input exists"), "{}", o.stdout);
    assert!(srv.requests().is_empty());
    assert_eq!(s.file("y2099/input/01.txt"), "old");
}

#[test]
fn input_missing_session() {
    let s = Sandbox::new();
    let srv = Server::start(&[("/2099/day/1/input", 200, "x")]);
    let o = s
        .aoc()
        .server(&srv)
        .args(&["input", "-y", "2099", "-d", "1"])
        .run();
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("AOC_SESSION is missing"), "{}", o.stderr);
    assert!(srv.requests().is_empty());
}

#[test]
fn input_env_file() {
    let s = Sandbox::new();
    let srv = Server::start(&[("/2099/day/1/input", 200, "x")]);
    s.write("envfile", "AOC_SESSION=fromfile\n");
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_ENV_FILE", s.path().join("envfile"))
        .args(&["input", "-y", "2099", "-d", "1"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert_eq!(srv.requests()[0].header("cookie"), Some("session=fromfile"));
}

/// Writes `$XDG/aoc/config` with `mode` and returns the XDG dir.
fn global(s: &Sandbox, text: &str, mode: u32) -> std::path::PathBuf {
    let xdg = s.path().join("xdg");
    s.write("xdg/aoc/config", text);
    let f = xdg.join("aoc/config");
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(mode)).unwrap();
    xdg
}

#[test]
fn input_global_config() {
    let s = Sandbox::new();
    let xdg = global(&s, "AOC_SESSION=global\n", 0o600);
    let srv = Server::start(&[("/2099/day/1/input", 200, "x")]);
    let o = s
        .aoc()
        .server(&srv)
        .env("XDG_CONFIG_HOME", &xdg)
        .args(&["input", "-y", "2099", "-d", "1"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert_eq!(srv.requests()[0].header("cookie"), Some("session=global"));
    assert!(!o.stderr.contains("readable"), "{}", o.stderr);
}

#[test]
fn env_wins_over_env_file_wins_over_global() {
    let s = Sandbox::new();
    let xdg = global(&s, "AOC_SESSION=C\n", 0o600);
    s.write("envfile", "AOC_SESSION=B\n");
    let srv = Server::start(&[
        ("/2099/day/1/input", 200, "x"),
        ("/2099/day/2/input", 200, "x"),
    ]);
    let o = s
        .aoc()
        .server(&srv)
        .env("XDG_CONFIG_HOME", &xdg)
        .env("AOC_ENV_FILE", s.path().join("envfile"))
        .env("AOC_SESSION", "A")
        .args(&["input", "-y", "2099", "-d", "1"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    let o = s
        .aoc()
        .server(&srv)
        .env("XDG_CONFIG_HOME", &xdg)
        .env("AOC_ENV_FILE", s.path().join("envfile"))
        .args(&["input", "-y", "2099", "-d", "2"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    let r = srv.requests();
    assert_eq!(r[0].header("cookie"), Some("session=A"));
    assert_eq!(r[1].header("cookie"), Some("session=B"));
}

#[test]
fn global_config_mode_warning() {
    let s = Sandbox::new();
    let xdg = global(&s, "AOC_SESSION=global\n", 0o644);
    let srv = Server::start(&[("/2099/day/1/input", 200, "x")]);
    let o = s
        .aoc()
        .server(&srv)
        .env("XDG_CONFIG_HOME", &xdg)
        .args(&["input", "-y", "2099", "-d", "1"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(
        o.stderr.contains("is readable by other users"),
        "{}",
        o.stderr
    );
}

#[test]
fn input_before_new_in_new_year() {
    let s = Sandbox::new();
    let srv = Server::start(&[("/2099/day/1/input", 200, "x")]);
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .args(&["input", "-y", "2099", "-d", "1"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(s.exists("y2099/Cargo.toml"));
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .args(&["new", "-y", "2099", "-d", "1"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(s.exists("y2099/src/bin/01.rs"));
}

#[test]
fn new_downloads_input() {
    let s = Sandbox::new();
    let srv = Server::start(&[("/2099/day/3/input", 200, "body3")]);
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .args(&["new", "-y", "2099", "-d", "3"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert_eq!(s.file("y2099/input/03.txt"), "body3");
}

#[test]
fn new_download_failure_hints_input() {
    let s = Sandbox::new();
    let srv = Server::start(&[("/2099/day/3/input", 500, "no")]);
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", "c")
        .args(&["new", "-y", "2099", "-d", "3"])
        .run();
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("cargo aoc input"), "{}", o.stderr);
}
