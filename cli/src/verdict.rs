//! The answer of adventofcode.com to a submission, and the result lines of a run.

use regex::Regex;
use std::sync::LazyLock;

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Right,
    /// "too high" or "too low", if the page says so.
    Wrong(Option<&'static str>),
    TooRecent(String),
    Already,
    Unknown(String),
}

impl Verdict {
    pub fn line(&self) -> String {
        match self {
            Verdict::Right => "right answer".into(),
            Verdict::Wrong(Some(how)) => format!("wrong answer ({how})"),
            Verdict::Wrong(None) => "wrong answer".into(),
            Verdict::TooRecent(wait) => format!("too recent: {wait}"),
            Verdict::Already => "already solved".into(),
            Verdict::Unknown(text) => format!("unknown response:\n{text}"),
        }
    }

    /// Right and already solved are not failures.
    pub fn ok(&self) -> bool {
        matches!(self, Verdict::Right | Verdict::Already)
    }
}

static ARTICLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<article>(.*)</article>").unwrap());
static TAGS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
static WAIT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"You have [^.]* left to wait\.").unwrap());

/// Classify the page that answers a submission. Its text is the `<article>` with the
/// newlines replaced by spaces and the tags removed.
pub fn parse_verdict(html: &str) -> Verdict {
    let flat = html.replace('\n', " ");
    let text = ARTICLE
        .captures(&flat)
        .map(|c| TAGS.replace_all(&c[1], "").into_owned())
        .unwrap_or_default();
    if text.contains("That's the right answer") {
        Verdict::Right
    } else if text.contains("That's not the right answer") {
        Verdict::Wrong(if text.contains("too high") {
            Some("too high")
        } else if text.contains("too low") {
            Some("too low")
        } else {
            None
        })
    } else if text.contains("You gave an answer too recently") {
        let wait = WAIT.find(&text).map_or("", |m| m.as_str());
        Verdict::TooRecent(wait.to_string())
    } else if text.contains("Did you already complete it") {
        Verdict::Already
    } else {
        Verdict::Unknown(text)
    }
}

/// The value of the `part`-th (1-based) `Result = ` line, trimmed.
pub fn result_line(stdout: &str, part: usize) -> Option<String> {
    stdout
        .lines()
        .filter_map(|l| l.strip_prefix("Result = "))
        .nth(part.checked_sub(1)?)
        .map(|v| v.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn right() {
        let v = parse_verdict(include_str!("../../tests/fixtures/right.html"));
        assert_eq!(v.line(), "right answer");
        assert!(v.ok());
    }
    #[test]
    fn wrong_low() {
        let v = parse_verdict(include_str!("../../tests/fixtures/wrong_low.html"));
        assert_eq!(v.line(), "wrong answer (too low)");
        assert!(!v.ok());
    }
    #[test]
    fn wrong_without_hint() {
        let v = parse_verdict("<article><p>That's not the right answer.</p></article>");
        assert_eq!(v.line(), "wrong answer");
    }
    #[test]
    fn too_recent() {
        let v = parse_verdict(include_str!("../../tests/fixtures/too_recent.html"));
        assert_eq!(v.line(), "too recent: You have 41s left to wait.");
        assert!(!v.ok());
    }
    #[test]
    fn already() {
        let v = parse_verdict(include_str!("../../tests/fixtures/already.html"));
        assert_eq!(v.line(), "already solved");
        assert!(v.ok());
    }
    #[test]
    fn unknown() {
        let v = parse_verdict(include_str!("../../tests/fixtures/unknown.html"));
        assert!(v.line().starts_with("unknown response:"));
        assert!(v.line().contains("Something new happened."));
        assert!(!v.ok());
    }
    #[test]
    fn result_lines() {
        assert_eq!(
            result_line("Result = 7 \r\nx\nResult = 8\n", 1).as_deref(),
            Some("7")
        );
        assert_eq!(
            result_line("Result = 7 \r\nx\nResult = 8\n", 2).as_deref(),
            Some("8")
        );
        assert_eq!(result_line("Result = 5\n", 2), None);
    }
}
