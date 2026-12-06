mod common;
use common::{Aoc, Server};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const BOARD: &str = include_str!("../../tests/fixtures/leaderboard.json");
const ROUTE: &str = "/2099/leaderboard/private/view/3001400.json";

/// An `Aoc` with a cache directory the test can see, the session and board 3001400.
fn aoc(cache: &Path, srv: &Server) -> Aoc {
    Aoc::new()
        .server(srv)
        .env("AOC_CACHE_DIR", cache)
        .env("AOC_SESSION", "testcookie")
        .env("AOC_LEADERBOARDS", "3001400")
}

fn cached(cache: &Path) -> PathBuf {
    cache.join("leaderboard/2099-3001400.json")
}

fn age(file: &Path) {
    let f = std::fs::File::options().write(true).open(file).unwrap();
    let t = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_577_836_800);
    f.set_modified(t).unwrap();
}

fn served() -> Server {
    Server::start(&[(ROUTE, 200, BOARD)])
}

fn pos(s: &str, needle: &str) -> usize {
    s.find(needle)
        .unwrap_or_else(|| panic!("no {needle:?} in:\n{s}"))
}

#[test]
fn leaderboard_ranking() {
    let (c, srv) = (TempDir::new().unwrap(), served());
    let o = aoc(c.path(), &srv)
        .args(&["leaderboard", "-y", "2099"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(o.stdout.contains("Bőb Smith") && o.stdout.contains("(anonymous user #333)"));
    assert!(pos(&o.stdout, "Bőb Smith") < pos(&o.stdout, "Alice"));
    assert!(pos(&o.stdout, "Alice") < pos(&o.stdout, "anonymous"));
    let r = &srv.requests()[0];
    assert_eq!(r.path, ROUTE);
    assert_eq!(r.header("cookie"), Some("session=testcookie"));
    assert!(!o.stdout.contains("testcookie") && !o.stderr.contains("testcookie"));
}

#[test]
fn leaderboard_all_days() {
    let (c, srv) = (TempDir::new().unwrap(), served());
    let o = aoc(c.path(), &srv)
        .args(&["leaderboard", "--all", "-y", "2099"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(pos(&o.stdout, "Day 1") < pos(&o.stdout, "Day 2"));
}

#[test]
fn leaderboard_default_day_is_today() {
    let (c, srv) = (TempDir::new().unwrap(), served());
    let o = aoc(c.path(), &srv)
        .env("AOC_TODAY", "2099-12-02")
        .args(&["leaderboard"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(o.stdout.contains("Day 2"));
    assert!(o.stdout.contains("2026-12-02T05:40:00Z"));
    assert!(!o.stdout.contains("Day 1"));
}

#[test]
fn leaderboard_out_of_season_default_day() {
    let (c, srv) = (TempDir::new().unwrap(), served());
    let o = aoc(c.path(), &srv)
        .env("AOC_TODAY", "2099-12-28")
        .args(&["leaderboard"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(o.stdout.contains("Alice") && !o.stdout.contains("Day "));
}

#[test]
fn leaderboard_bad_day_given() {
    let (c, srv) = (TempDir::new().unwrap(), served());
    let o = aoc(c.path(), &srv)
        .args(&["leaderboard", "-y", "2099", "-d", "30"])
        .run();
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("day 30 is not in 1-25"), "{}", o.stderr);
}

#[test]
fn leaderboard_uses_cache() {
    let (c, srv) = (TempDir::new().unwrap(), served());
    for _ in 0..2 {
        let o = aoc(c.path(), &srv)
            .args(&["leaderboard", "-y", "2099"])
            .run();
        assert_eq!(o.status, 0, "{}", o.stderr);
        assert!(o.stdout.contains("Alice"));
    }
    assert_eq!(srv.requests().len(), 1);
    assert_eq!(std::fs::read_to_string(cached(c.path())).unwrap(), BOARD);
}

#[test]
fn leaderboard_stale_cache_downloads() {
    let (c, srv) = (TempDir::new().unwrap(), served());
    let run = || {
        aoc(c.path(), &srv)
            .args(&["leaderboard", "-y", "2099"])
            .run()
    };
    assert_eq!(run().status, 0);
    age(&cached(c.path()));
    let o = run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert_eq!(srv.requests().len(), 2);
    assert!(!c.path().join("leaderboard/2099-3001400.json.part").exists());
    // The new copy is fresh again.
    assert_eq!(run().status, 0);
    assert_eq!(srv.requests().len(), 2);
}

#[test]
fn leaderboard_failure_keeps_old_cache() {
    let c = TempDir::new().unwrap();
    assert_eq!(
        aoc(c.path(), &served())
            .args(&["leaderboard", "-y", "2099"])
            .run()
            .status,
        0
    );
    age(&cached(c.path()));
    let bad = Server::start(&[(ROUTE, 200, "<html>log in</html>")]);
    let o = aoc(c.path(), &bad)
        .args(&["leaderboard", "-y", "2099"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(o.stdout.contains("Alice"));
    assert!(o.stderr.contains("old copy"), "{}", o.stderr);
    assert!(o.stderr.contains("3001400"), "{}", o.stderr);
    assert_eq!(std::fs::read_to_string(cached(c.path())).unwrap(), BOARD);
    assert!(!c.path().join("leaderboard/2099-3001400.json.part").exists());
}

fn assert_failed_without_cache(o: &common::Out, c: &Path) {
    assert_eq!(o.status, 1, "{}", o.stderr);
    assert!(o.stderr.contains("3001400"), "{}", o.stderr);
    assert!(
        o.stderr.contains("no access, or session expired?"),
        "{}",
        o.stderr
    );
    let n = std::fs::read_dir(c.join("leaderboard"))
        .map(|d| d.count())
        .unwrap_or(0);
    assert_eq!(n, 0, "cache dir is not empty");
}

#[test]
fn leaderboard_invalid_response() {
    let c = TempDir::new().unwrap();
    let srv = Server::start(&[(ROUTE, 200, "<html>log in</html>")]);
    let o = aoc(c.path(), &srv)
        .args(&["leaderboard", "-y", "2099"])
        .run();
    assert_failed_without_cache(&o, c.path());
}

#[test]
fn leaderboard_download_failure() {
    let c = TempDir::new().unwrap();
    let srv = Server::start(&[(ROUTE, 500, "oops")]);
    let o = aoc(c.path(), &srv)
        .args(&["leaderboard", "-y", "2099"])
        .run();
    assert_failed_without_cache(&o, c.path());
}

#[test]
fn leaderboard_no_id() {
    let (c, srv) = (TempDir::new().unwrap(), served());
    let o = aoc(c.path(), &srv)
        .env_remove("AOC_LEADERBOARDS")
        .args(&["leaderboard", "-y", "2099"])
        .run();
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("AOC_LEADERBOARDS"), "{}", o.stderr);
    assert!(
        o.stderr.contains("cargo aoc leaderboard ID"),
        "{}",
        o.stderr
    );
    assert!(srv.requests().is_empty());
}

#[test]
fn leaderboard_id_argument_and_list() {
    let c = TempDir::new().unwrap();
    let srv = Server::start(&[
        ("/2099/leaderboard/private/view/11.json", 200, BOARD),
        ("/2099/leaderboard/private/view/22.json", 200, BOARD),
        ("/2099/leaderboard/private/view/33.json", 200, BOARD),
    ]);
    let o = aoc(c.path(), &srv)
        .env("AOC_LEADERBOARDS", "11, 22")
        .args(&["leaderboard", "-y", "2099"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    let paths: Vec<String> = srv.requests().into_iter().map(|r| r.path).collect();
    assert_eq!(
        paths,
        [
            "/2099/leaderboard/private/view/11.json",
            "/2099/leaderboard/private/view/22.json"
        ]
    );
    // A blank line between the boards.
    assert!(
        o.stdout.contains("\n\nLeaderboard 22, 2099"),
        "{}",
        o.stdout
    );
    let o = aoc(c.path(), &srv)
        .env("AOC_LEADERBOARDS", "11, 22")
        .args(&["leaderboard", "33", "-y", "2099"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    let last = srv.requests().pop().unwrap().path;
    assert_eq!(srv.requests().len(), 3);
    assert_eq!(last, "/2099/leaderboard/private/view/33.json");
}

#[test]
fn leaderboard_bad_id_in_variable() {
    let (c, srv) = (TempDir::new().unwrap(), served());
    let o = aoc(c.path(), &srv)
        .env("AOC_LEADERBOARDS", "11,abc")
        .args(&["leaderboard", "-y", "2099"])
        .run();
    assert_eq!(o.status, 1);
    assert!(
        o.stderr
            .contains("leaderboard ID 'abc' in AOC_LEADERBOARDS is not a number"),
        "{}",
        o.stderr
    );
    assert!(srv.requests().is_empty());
}

#[test]
fn leaderboard_bad_argument() {
    let (c, srv) = (TempDir::new().unwrap(), served());
    let o = aoc(c.path(), &srv)
        .args(&["leaderboard", "abc", "-y", "2099"])
        .run();
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("leaderboard takes"), "{}", o.stderr);
    assert!(srv.requests().is_empty());
}

#[test]
fn leaderboard_missing_session() {
    let (c, srv) = (TempDir::new().unwrap(), served());
    let o = aoc(c.path(), &srv)
        .env_remove("AOC_SESSION")
        .args(&["leaderboard", "-y", "2099"])
        .run();
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("AOC_SESSION"), "{}", o.stderr);
    assert!(srv.requests().is_empty());
}

#[test]
fn leaderboard_cache_needs_no_session() {
    let (c, srv) = (TempDir::new().unwrap(), served());
    assert_eq!(
        aoc(c.path(), &srv)
            .args(&["leaderboard", "-y", "2099"])
            .run()
            .status,
        0
    );
    let o = aoc(c.path(), &srv)
        .env_remove("AOC_SESSION")
        .args(&["leaderboard", "-y", "2099"])
        .run();
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(o.stdout.contains("Alice"));
    assert_eq!(srv.requests().len(), 1);
}
