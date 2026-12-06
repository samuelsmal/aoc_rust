//! Example and answers from the HTML of a puzzle page.

use regex::Regex;
use std::sync::LazyLock;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Extracted {
    pub example1: Option<String>,
    pub answer1: Option<String>,
    pub example2: Option<String>,
    pub answer2: Option<String>,
}

static TAGS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
static ARTICLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)<article class="day-desc">(.*?)</article>"#).unwrap());
static BLOCK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<pre><code>(.*?)</code></pre>").unwrap());
static PRE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<pre>.*?</pre>").unwrap());
static CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"</?code>").unwrap());
static EM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<em>([^<\s]+)</em>").unwrap());

fn text(s: &str) -> String {
    TAGS.replace_all(s, "")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

/// Example and answer of each part. The example of a part is the first `<pre><code>`
/// block of its `<article class="day-desc">`. The answer is the last `<em>` without
/// spaces outside `<pre>`, with `<code>` tags removed (so both `<code><em>3</em></code>`
/// and `<em><code>3</code></em>` match). A part 2 block that is the start of the part 1
/// example is an excerpt, not a new example.
pub fn extract(html: &str) -> Extracted {
    let mut parts = [(None, None), (None, None)];
    for (i, cap) in ARTICLE.captures_iter(html).take(2).enumerate() {
        let a = &cap[1];
        parts[i].0 = BLOCK.captures(a).map(|c| text(&c[1]));
        let prose = CODE.replace_all(&PRE.replace_all(a, ""), "").into_owned();
        parts[i].1 = EM.captures_iter(&prose).last().map(|c| text(&c[1]));
    }
    let [(example1, answer1), (example2, answer2)] = parts;
    let example2 = example2.filter(|e2| {
        !example1
            .as_deref()
            .is_some_and(|e1| e1.starts_with(e2.as_str()))
    });
    Extracted {
        example1,
        answer1,
        example2,
        answer2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_part() {
        let e = extract(include_str!("../../tests/fixtures/page_one_part.html"));
        assert_eq!(e.example1.as_deref(), Some("1 < 2\nx & y\n"));
        assert_eq!(e.answer1.as_deref(), Some("12"));
        assert!(e.example2.is_none() && e.answer2.is_none());
    }
    #[test]
    fn two_parts_same_example() {
        let e = extract(include_str!("../../tests/fixtures/page_two_parts.html"));
        assert_eq!(e.answer1.as_deref(), Some("12"));
        assert_eq!(e.answer2.as_deref(), Some("34"));
        assert!(e.example2.is_none());
    }
    #[test]
    fn new_part2_example() {
        let e = extract(include_str!("../../tests/fixtures/page_new_example.html"));
        assert_eq!(e.example2.as_deref(), Some("5\n6\n"));
        assert_eq!(e.answer2.as_deref(), Some("56"));
    }
    #[test]
    fn part2_excerpt() {
        let e = extract(include_str!("../../tests/fixtures/page_part2_excerpt.html"));
        assert!(e.example2.is_none());
        assert_eq!(e.answer2.as_deref(), Some("78"));
    }
    #[test]
    fn no_article() {
        assert_eq!(extract("x"), Extracted::default());
    }
    #[test]
    fn em_inside_code_and_code_inside_em() {
        for em in ["<em><code>3</code></em>", "<code><em>3</em></code>"] {
            let html = format!("<article class=\"day-desc\"><p>is {em}.</p></article>");
            assert_eq!(extract(&html).answer1.as_deref(), Some("3"), "{em}");
        }
    }
}
