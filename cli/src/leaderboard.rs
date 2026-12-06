//! Private leaderboard JSON and the two text tables printed from it.

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::Deserialize;
use std::collections::{BTreeSet, HashMap};

/// A missing field is the default (`#[serde(default)]`); so is a null one.
fn or_default<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

#[derive(Deserialize)]
pub struct Board {
    #[serde(default, deserialize_with = "or_default")]
    pub event: String,
    pub members: HashMap<String, Member>,
}

#[derive(Deserialize)]
pub struct Member {
    #[serde(default, deserialize_with = "or_default")]
    pub id: u64,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "or_default")]
    pub local_score: u64,
    #[serde(default, deserialize_with = "or_default")]
    pub stars: u64,
    #[serde(default, deserialize_with = "or_default")]
    pub last_star_ts: i64,
    #[serde(default, deserialize_with = "or_default")]
    pub completion_day_level: HashMap<String, HashMap<String, Star>>,
}

#[derive(Deserialize)]
pub struct Star {
    pub get_star_ts: i64,
}

/// The board, or None unless `bytes` is a JSON object with an object `members` (a login
/// page is not).
pub fn parse(bytes: &[u8]) -> Option<Board> {
    serde_json::from_slice(bytes).ok()
}

fn utc(t: i64) -> String {
    format_time(t, &TimeZone::UTC, "%Y-%m-%dT%H:%M:%SZ")
}

fn local(t: i64, tz: &TimeZone) -> String {
    format_time(t, tz, "%Y-%m-%dT%H:%M:%S%:z")
}

/// `-` for a zero (or unrepresentable) time.
fn format_time(t: i64, tz: &TimeZone, fmt: &str) -> String {
    if t == 0 {
        return "-".into();
    }
    match Timestamp::from_second(t) {
        Ok(ts) => ts.to_zoned_datetime(tz.clone()).strftime(fmt).to_string(),
        Err(_) => "-".into(),
    }
}

fn name(m: &Member) -> String {
    match &m.name {
        Some(n) if !n.is_empty() => n.clone(),
        _ => format!("(anonymous user #{})", m.id),
    }
}

/// A missing (zero) time sorts last.
fn late(t: i64) -> i64 {
    if t == 0 { i64::MAX } else { t }
}

fn star_ts(m: &Member, day: &str, part: &str) -> i64 {
    m.completion_day_level
        .get(day)
        .and_then(|d| d.get(part))
        .map_or(0, |s| s.get_star_ts)
}

/// `align` has one letter per column, `l` or `r`. The first row is the header; a dash
/// row follows it. Widths count chars, columns are two spaces apart, lines are
/// right-trimmed.
fn table(align: &str, rows: Vec<Vec<String>>) -> String {
    let cols = rows[0].len();
    let width: Vec<usize> = (0..cols)
        .map(|i| rows.iter().map(|r| r[i].chars().count()).max().unwrap_or(0))
        .collect();
    let dashes: Vec<String> = width.iter().map(|w| "-".repeat(*w)).collect();
    let mut all = rows;
    all.insert(1, dashes);
    let aligns: Vec<char> = align.chars().collect();
    let mut out = String::new();
    for row in &all {
        let cells: Vec<String> = row
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let pad = " ".repeat(width[i] - c.chars().count());
                if aligns[i] == 'r' {
                    format!("{pad}{c}")
                } else {
                    format!("{c}{pad}")
                }
            })
            .collect();
        out.push_str(cells.join("  ").trim_end());
        out.push('\n');
    }
    out
}

/// The ranking, then the part times of `day` (0: none) or, with `all`, of every day that
/// has stars. `downloaded` is the Unix time of the download.
pub fn render(
    board: &Board,
    id: &str,
    downloaded: i64,
    day: u8,
    all: bool,
    tz: &TimeZone,
) -> String {
    let mut out = format!(
        "Leaderboard {id}, {} (downloaded {} = {})\n\n",
        board.event,
        utc(downloaded),
        local(downloaded, tz)
    );
    let mut members: Vec<&Member> = board.members.values().collect();

    // Same order as the Advent of Code page: score, then the earlier last star.
    members.sort_by(|a, b| {
        b.local_score
            .cmp(&a.local_score)
            .then(late(a.last_star_ts).cmp(&late(b.last_star_ts)))
            .then_with(|| name(a).cmp(&name(b)))
    });
    let mut rows = vec![
        [
            "#",
            "Name",
            "Score",
            "Stars",
            "Last star (UTC)",
            "Last star (local)",
        ]
        .map(String::from)
        .to_vec(),
    ];
    for (i, m) in members.iter().enumerate() {
        rows.push(vec![
            format!("{})", i + 1),
            name(m),
            m.local_score.to_string(),
            m.stars.to_string(),
            utc(m.last_star_ts),
            local(m.last_star_ts, tz),
        ]);
    }
    out.push_str(&table("rlrrll", rows));

    let days: Vec<String> = if all {
        let set: BTreeSet<u32> = board
            .members
            .values()
            .flat_map(|m| m.completion_day_level.keys())
            .filter_map(|k| k.parse().ok())
            .collect();
        set.iter().map(u32::to_string).collect()
    } else if day > 0 {
        vec![day.to_string()]
    } else {
        vec![]
    };
    for d in &days {
        out.push_str(&format!("\nDay {d}\n"));
        let mut solvers: Vec<&Member> = board
            .members
            .values()
            .filter(|m| star_ts(m, d, "1") != 0)
            .collect();
        if solvers.is_empty() {
            out.push_str("no stars yet\n");
            continue;
        }
        // Part 2 done first, then part 1 done first.
        solvers.sort_by(|a, b| {
            late(star_ts(a, d, "2"))
                .cmp(&late(star_ts(b, d, "2")))
                .then(star_ts(a, d, "1").cmp(&star_ts(b, d, "1")))
        });
        let mut rows = vec![
            [
                "#",
                "Name",
                "Part 1 (UTC)",
                "Part 1 (local)",
                "Part 2 (UTC)",
                "Part 2 (local)",
            ]
            .map(String::from)
            .to_vec(),
        ];
        for (i, m) in solvers.iter().enumerate() {
            let (p1, p2) = (star_ts(m, d, "1"), star_ts(m, d, "2"));
            rows.push(vec![
                format!("{})", i + 1),
                name(m),
                utc(p1),
                local(p1, tz),
                utc(p2),
                local(p2, tz),
            ]);
        }
        out.push_str(&table("rlllll", rows));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &[u8] = include_bytes!("../../tests/fixtures/leaderboard.json");

    fn show(downloaded: i64, day: u8, all: bool) -> String {
        let tz = TimeZone::get("Asia/Kolkata").unwrap();
        render(
            &parse(FIXTURE).unwrap(),
            "3001400",
            downloaded,
            day,
            all,
            &tz,
        )
    }

    fn pos(s: &str, needle: &str) -> usize {
        s.find(needle)
            .unwrap_or_else(|| panic!("no {needle:?} in:\n{s}"))
    }

    #[test]
    fn ranking_order() {
        let s = show(1796101923, 0, false);
        assert!(pos(&s, "Bőb Smith") < pos(&s, "Alice"));
        assert!(pos(&s, "Alice") < pos(&s, "(anonymous user #333)"));
        assert!(!s.contains("Day "));
    }

    #[test]
    fn header() {
        let s = show(1796101923, 0, false);
        assert_eq!(
            s.lines().next().unwrap(),
            "Leaderboard 3001400, 2099 (downloaded 2026-12-01T05:12:03Z = 2026-12-01T10:42:03+05:30)"
        );
        assert_eq!(s.lines().nth(1), Some(""));
    }

    #[test]
    fn day_times_utc_and_local() {
        let s = show(0, 1, false);
        let day = &s[pos(&s, "Day 1")..];
        assert!(day.contains("2026-12-01T05:12:03Z"));
        assert!(day.contains("2026-12-01T10:42:03+05:30"));
        assert!(day.contains("2026-12-01T11:00:00+05:30"));
        assert!(pos(day, "Bőb Smith") < pos(day, "Alice"));
        assert!(!day.contains("anonymous"));
    }

    #[test]
    fn all_days() {
        let s = show(0, 0, true);
        assert!(pos(&s, "Day 1") < pos(&s, "Day 2"));
    }

    #[test]
    fn day_without_stars() {
        assert!(show(0, 5, false).contains("Day 5\nno stars yet"));
    }

    #[test]
    fn columns_align_with_non_ascii_names() {
        let s = show(0, 0, false);
        let lines: Vec<Vec<char>> = s
            .lines()
            .skip(2)
            .take(5)
            .map(|l| l.chars().collect())
            .collect();
        let header: String = lines[0].iter().collect();
        let end = header.split("Score").next().unwrap().chars().count() + "Score".len();
        for row in &lines {
            assert_eq!(row[end], ' ', "row {row:?}");
            assert_ne!(row[end - 1], ' ', "row {row:?}");
        }
    }

    fn board(members: &str) -> Board {
        parse(format!("{{\"members\":{members}}}").as_bytes()).unwrap()
    }

    fn member(id: u64, score: u64, last: i64) -> String {
        format!(
            "\"{id}\":{{\"id\":{id},\"name\":\"m{id}\",\"local_score\":{score},\"stars\":1,\"last_star_ts\":{last},\"completion_day_level\":{{}}}}"
        )
    }

    fn render_utc(b: &Board, day: u8) -> String {
        render(b, "1", 0, day, false, &TimeZone::UTC)
    }

    #[test]
    fn lenient_member_without_optional_fields() {
        let b = parse(br#"{"members":{"7":{"id":7},"8":{"name":null,"stars":null}}}"#).unwrap();
        assert_eq!(b.event, "");
        let s = render_utc(&b, 0);
        assert!(s.contains("(anonymous user #7)"), "{s}");
        assert!(s.contains("(anonymous user #0)"), "{s}");
    }

    #[test]
    fn ties_order_by_earlier_last_star() {
        let b = board(&format!(
            "{{{},{}}}",
            member(1, 5, 2000),
            member(2, 5, 1000)
        ));
        let s = render_utc(&b, 0);
        assert!(pos(&s, "m2") < pos(&s, "m1"), "{s}");
    }

    #[test]
    fn last_star_zero_sorts_after_real_time() {
        let b = board(&format!(
            "{{{},{}}}",
            member(1, 5, 0),
            member(2, 5, 9_999_999_999)
        ));
        let s = render_utc(&b, 0);
        assert!(pos(&s, "m2") < pos(&s, "m1"), "{s}");
    }

    #[test]
    fn day_without_part_2_sorts_after_part_2() {
        let day = |id: u64, p1: i64, p2: Option<i64>| {
            let part2 = p2
                .map(|t| format!(",\"2\":{{\"get_star_ts\":{t}}}"))
                .unwrap_or_default();
            format!(
                "\"{id}\":{{\"id\":{id},\"name\":\"m{id}\",\"completion_day_level\":{{\"1\":{{\"1\":{{\"get_star_ts\":{p1}}}{part2}}}}}}}"
            )
        };
        // m1 solved part 1 first but has no part 2; m2 has part 2.
        let b = board(&format!(
            "{{{},{}}}",
            day(1, 100, None),
            day(2, 200, Some(300))
        ));
        let s = render_utc(&b, 1);
        let table = &s[pos(&s, "Day 1")..];
        assert!(pos(table, "m2") < pos(table, "m1"), "{s}");
    }

    #[test]
    fn rejects_login_page() {
        assert!(parse(b"<html>log in</html>").is_none());
        assert!(parse(b"{\"members\":[]}").is_none());
    }
}
