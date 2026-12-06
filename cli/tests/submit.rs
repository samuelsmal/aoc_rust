mod common;
use common::{Out, Sandbox, Server};

const ARGS: [&str; 6] = ["submit", "-y", "2099", "-d", "1", "1"];
const COOKIE: &str = "sekret-cookie-4711";

fn fixture(name: &str) -> &'static str {
    match name {
        "right" => include_str!("../../tests/fixtures/right.html"),
        "wrong_low" => include_str!("../../tests/fixtures/wrong_low.html"),
        "too_recent" => include_str!("../../tests/fixtures/too_recent.html"),
        "already" => include_str!("../../tests/fixtures/already.html"),
        "unknown" => include_str!("../../tests/fixtures/unknown.html"),
        _ => panic!("no fixture {name}"),
    }
}

fn server(fixture_name: &str) -> Server {
    Server::start(&[("/2099/day/1/answer", 200, fixture(fixture_name))])
}

fn submit(s: &Sandbox, srv: &Server, stdin: &str, extra: &[&str]) -> Out {
    let mut args = ARGS.to_vec();
    args.extend_from_slice(extra);
    let o = s
        .aoc()
        .server(srv)
        .env("AOC_SESSION", COOKIE)
        .stdin(stdin)
        .args(&args)
        .run();
    assert!(!o.stdout.contains(COOKIE), "{}", o.stdout);
    assert!(!o.stderr.contains(COOKIE), "{}", o.stderr);
    o
}

#[test]
fn submit_right() {
    let s = Sandbox::new();
    let srv = server("right");
    let o = submit(&s, &srv, "y\n", &["42"]);
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(
        o.stdout.contains("Submit 42 for 2099 day 1 part 1? [y/N] "),
        "{}",
        o.stdout
    );
    assert!(o.stdout.contains("right answer"), "{}", o.stdout);
    assert!(
        o.stdout.contains("wrote 01.solution1.txt: 42"),
        "{}",
        o.stdout
    );
    let reqs = srv.requests();
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].method, "POST");
    assert_eq!(reqs[0].path, "/2099/day/1/answer");
    assert!(reqs[0].body.contains("level=1"), "{}", reqs[0].body);
    assert!(reqs[0].body.contains("answer=42"), "{}", reqs[0].body);
    assert!(reqs[0].header("Cookie").unwrap().contains(COOKIE));
    assert_eq!(s.file("y2099/input/01.solution1.txt"), "42\n");
}

#[test]
fn submit_right_keeps_solution() {
    let s = Sandbox::new();
    s.write("y2099/input/01.solution1.txt", "7");
    let srv = server("right");
    let o = submit(&s, &srv, "y\n", &["42"]);
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(
        o.stderr
            .contains("kept 01.solution1.txt with '7', not the accepted '42'"),
        "{}",
        o.stderr
    );
    assert_eq!(s.file("y2099/input/01.solution1.txt"), "7");
}

#[test]
fn submit_right_same_solution_is_kept_quietly() {
    let s = Sandbox::new();
    s.write("y2099/input/01.solution1.txt", "42\n");
    let srv = server("right");
    let o = submit(&s, &srv, "y\n", &["42"]);
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(o.stdout.contains("kept 01.solution1.txt"), "{}", o.stdout);
    assert!(!o.stderr.contains("kept"), "{}", o.stderr);
    assert_eq!(s.file("y2099/input/01.solution1.txt"), "42\n");
}

#[test]
fn submit_wrong_writes_no_solution() {
    let s = Sandbox::new();
    let srv = server("wrong_low");
    let o = submit(&s, &srv, "y\n", &["42"]);
    assert_eq!(o.status, 1);
    assert!(o.stdout.contains("wrong answer (too low)"), "{}", o.stdout);
    assert!(!s.exists("y2099/input/01.solution1.txt"));
}

#[test]
fn submit_already_writes_no_solution() {
    let s = Sandbox::new();
    let srv = server("already");
    let o = submit(&s, &srv, "y\n", &["42"]);
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(o.stdout.contains("already solved"), "{}", o.stdout);
    assert!(!s.exists("y2099/input/01.solution1.txt"));
}

#[test]
fn submit_too_recent() {
    let s = Sandbox::new();
    let srv = server("too_recent");
    let o = submit(&s, &srv, "y\n", &["42"]);
    assert_eq!(o.status, 1);
    assert!(
        o.stdout.contains("too recent: You have 41s left to wait."),
        "{}",
        o.stdout
    );
}

#[test]
fn submit_unknown() {
    let s = Sandbox::new();
    let srv = server("unknown");
    let o = submit(&s, &srv, "y\n", &["42"]);
    assert_eq!(o.status, 1);
    assert!(o.stdout.contains("unknown response"), "{}", o.stdout);
    assert!(!s.exists("y2099/input/01.solution1.txt"));
}

#[test]
fn submit_declined() {
    let s = Sandbox::new();
    let srv = server("right");
    let o = submit(&s, &srv, "n\n", &["42"]);
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(o.stdout.contains("not submitted"), "{}", o.stdout);
    assert!(srv.requests().is_empty());
    assert!(!s.exists("y2099/input/01.solution1.txt"));
}

#[test]
fn submit_no_reply_is_no() {
    let s = Sandbox::new();
    let srv = server("right");
    let o = submit(&s, &srv, "", &["42"]);
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(o.stdout.contains("not submitted"), "{}", o.stdout);
    assert!(srv.requests().is_empty());
}

#[test]
fn submit_bad_part() {
    let s = Sandbox::new();
    let srv = server("right");
    let o = s
        .aoc()
        .server(&srv)
        .env("AOC_SESSION", COOKIE)
        .stdin("y\n")
        .args(&["submit", "-y", "2099", "-d", "1", "3", "42"])
        .run();
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("part must be 1 or 2"), "{}", o.stderr);
    assert!(srv.requests().is_empty());
}

#[test]
fn submit_without_session() {
    let s = Sandbox::new();
    let srv = server("right");
    let o = s
        .aoc()
        .server(&srv)
        .stdin("y\n")
        .args(&ARGS)
        .args(&["42"])
        .run();
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("AOC_SESSION is missing"), "{}", o.stderr);
    assert!(srv.requests().is_empty());
}

#[test]
fn submit_answer_is_form_encoded() {
    let s = Sandbox::new();
    let srv = server("wrong_low");
    submit(&s, &srv, "y\n", &["1 2&x"]);
    let body = srv.requests()[0].body.clone();
    assert!(
        body.contains("answer=1+2%26x") || body.contains("answer=1%202%26x"),
        "{body}"
    );
}

#[test]
fn submit_http_failure() {
    let s = Sandbox::new();
    let srv = Server::start(&[]);
    let o = submit(&s, &srv, "y\n", &["42"]);
    assert_eq!(o.status, 1);
    assert!(o.stderr.contains("submit request failed"), "{}", o.stderr);
    assert!(o.stderr.contains("HTTP status 404"), "{}", o.stderr);
}

fn submit_args(s: &Sandbox, srv: &Server, args: &[&str]) -> Out {
    s.aoc()
        .server(srv)
        .env("AOC_SESSION", COOKIE)
        .stdin("y\n")
        .args(&["submit", "-y", "2099", "-d", "1"])
        .args(args)
        .run()
}

#[test]
fn submit_without_part_is_part1() {
    let s = Sandbox::new();
    let srv = server("right");
    let o = submit_args(&s, &srv, &["42"]);
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(
        o.stdout.contains("Submit 42 for 2099 day 1 part 1? [y/N] "),
        "{}",
        o.stdout
    );
    assert!(srv.requests()[0].body.contains("level=1"));
    assert_eq!(s.file("y2099/input/01.solution1.txt"), "42\n");
}

#[test]
fn submit_without_part_after_part1_is_part2() {
    let s = Sandbox::new();
    s.write("y2099/input/01.solution1.txt", "7\n");
    let srv = server("right");
    let o = submit_args(&s, &srv, &["42"]);
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(
        o.stdout.contains("Submit 42 for 2099 day 1 part 2? [y/N] "),
        "{}",
        o.stdout
    );
    assert!(srv.requests()[0].body.contains("level=2"));
    assert_eq!(s.file("y2099/input/01.solution2.txt"), "42\n");
}

#[test]
fn submit_without_part_when_both_solved() {
    let s = Sandbox::new();
    s.write("y2099/input/01.solution1.txt", "7\n");
    s.write("y2099/input/01.solution2.txt", "8\n");
    let srv = server("right");
    let o = submit_args(&s, &srv, &["42"]);
    assert_eq!(o.status, 1);
    assert!(
        o.stderr.contains("both parts of 2099 day 1 are solved"),
        "{}",
        o.stderr
    );
    assert!(srv.requests().is_empty());
}

#[test]
fn submit_single_argument_is_the_answer() {
    let s = Sandbox::new();
    let srv = server("wrong_low");
    submit_args(&s, &srv, &["2"]);
    let body = srv.requests()[0].body.clone();
    assert!(
        body.contains("level=1") && body.contains("answer=2"),
        "{body}"
    );
}

#[test]
fn submit_part_overrides_solution_files() {
    let s = Sandbox::new();
    s.write("y2099/input/01.solution1.txt", "7\n");
    s.write("y2099/input/01.solution2.txt", "8\n");
    let srv = server("already");
    let o = submit_args(&s, &srv, &["1", "42"]);
    assert_eq!(o.status, 0, "{}", o.stderr);
    assert!(srv.requests()[0].body.contains("level=1"));
}

#[test]
fn submit_too_many_arguments() {
    let s = Sandbox::new();
    let srv = server("right");
    let o = submit_args(&s, &srv, &["1", "42", "x"]);
    assert_eq!(o.status, 1);
    assert!(srv.requests().is_empty());
}
