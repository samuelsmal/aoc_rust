use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
#[allow(unused_imports)]
use itertools::Itertools;
use std::collections::BTreeMap;
use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;
use y2026::*;

const DAY: &str = "05";
const INPUT_DIR: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input");
const INPUT_FILE: &str = concatcp!(INPUT_DIR, "/", DAY, ".txt");

type Value = u128;

/// One microwave button. A and B are kept as their digit strings, because
/// `[A]` and `[A->B]` work on the digits of the display.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Button {
    Append(String),
    Mul(Value),
    Div(Value),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    /// Returns the display after a press, or `None` if the press is not defined
    /// (division by zero, or a result that does not fit in `Value`).
    fn press(&self, value: Value) -> Option<Value> {
        match self {
            Button::Append(a) if value == 0 => a.parse().ok(),
            Button::Append(a) => format!("{value}{a}").parse().ok(),
            Button::Mul(a) => value.checked_mul(*a),
            Button::Div(a) => value.checked_div(*a),
            Button::Replace(a, b) => value.to_string().replace(a, b).parse().ok(),
            Button::Oct => format!("{value:o}").parse().ok(),
            Button::Bksp => Some(value / 10),
        }
    }
}

impl FromStr for Button {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let inner = s
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| anyhow!("button '{s}' has no brackets"))?;
        Ok(match inner {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            _ if inner.starts_with('*') => Button::Mul(inner[1..].parse()?),
            _ if inner.starts_with('/') => Button::Div(inner[1..].parse()?),
            _ => match inner.split_once("->") {
                Some((a, b)) => Button::Replace(a.to_owned(), b.to_owned()),
                None => {
                    ensure!(
                        !inner.is_empty() && inner.bytes().all(|c| c.is_ascii_digit()),
                        "unknown button '{s}'"
                    );
                    Button::Append(inner.to_owned())
                }
            },
        })
    }
}

impl fmt::Display for Button {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Button::Append(a) => write!(f, "[{a}]"),
            Button::Mul(a) => write!(f, "[*{a}]"),
            Button::Div(a) => write!(f, "[/{a}]"),
            Button::Replace(a, b) => write!(f, "[{a}->{b}]"),
            Button::Oct => write!(f, "[oct]"),
            Button::Bksp => write!(f, "[bksp]"),
        }
    }
}

fn parse_buttons<R: BufRead>(reader: R) -> Result<Vec<Button>> {
    let mut buttons = Vec::new();
    for line in reader.lines() {
        for token in line?.split_whitespace() {
            buttons.push(token.parse()?);
        }
    }
    Ok(buttons)
}

/// Finds each distinct value reachable from 0, with one shortest path to it.
///
/// Breadth-first search, one layer per press. `seen` is the visited set: a value
/// found again is never expanded again, so the cycles end. The search stops after
/// `max_presses` layers (`None`: no limit) or when a layer makes no new value.
/// A press with a result above `max_value` does nothing, so it makes no new value.
fn reachable(
    buttons: &[Button],
    max_presses: Option<usize>,
    max_value: Value,
) -> BTreeMap<Value, Vec<&Button>> {
    let mut seen: BTreeMap<Value, Vec<&Button>> = BTreeMap::from([(0, Vec::new())]);
    let mut frontier: Vec<Value> = vec![0];
    let mut presses = 0;
    while !frontier.is_empty() && max_presses.is_none_or(|max| presses < max) {
        let mut next_frontier = Vec::new();
        for value in frontier {
            for button in buttons {
                let Some(next) = button.press(value).filter(|&n| n <= max_value) else {
                    continue;
                };
                if !seen.contains_key(&next) {
                    let mut path = seen[&value].clone();
                    path.push(button);
                    seen.insert(next, path);
                    next_frontier.push(next);
                }
            }
        }
        frontier = next_frontier;
        presses += 1;
    }
    seen
}

/// Logs each value with its path, in the format of the puzzle example.
fn log_paths(values: &BTreeMap<Value, Vec<&Button>>) {
    if log::log_enabled!(log::Level::Debug) {
        for (value, path) in values {
            log::debug!("{value}: {}", path.iter().join(""));
        }
    }
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<Value> {
        let buttons = parse_buttons(reader)?;
        let values = reachable(&buttons, Some(3), Value::MAX);
        log_paths(&values);
        Ok(values.keys().sum())
    }

    // Checks part1 against input/DD.example.txt and input/DD.answer1.txt
    check_example(INPUT_DIR, DAY, 1, part1)?;

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    check_solution(INPUT_DIR, DAY, 1, &result)?;
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<Value> {
        // The screen shows at most four digits.
        let buttons = parse_buttons(reader)?;
        let values = reachable(&buttons, None, 9999);
        log_paths(&values);
        Ok(values.keys().sum())
    }

    // Checks part2 against input/DD.example2.txt (or DD.example.txt) and input/DD.answer2.txt
    check_example(INPUT_DIR, DAY, 2, part2)?;

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    check_solution(INPUT_DIR, DAY, 2, &result)?;
    //endregion

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(button: &str, value: Value) -> Option<Value> {
        button.parse::<Button>().unwrap().press(value)
    }

    #[test]
    fn buttons_match_the_puzzle_text() {
        assert_eq!(press("[3]", 0), Some(3));
        assert_eq!(press("[3]", 3), Some(33));
        assert_eq!(press("[*11]", 0), Some(0));
        assert_eq!(press("[*11]", 123), Some(1353));
        assert_eq!(press("[/7]", 118), Some(16));
        assert_eq!(press("[/7]", 16), Some(2));
        assert_eq!(press("[1->8]", 101), Some(808));
        assert_eq!(press("[0->8]", 0), Some(8));
        assert_eq!(press("[oct]", 123), Some(173));
        assert_eq!(press("[oct]", 173), Some(255));
        assert_eq!(press("[bksp]", 26), Some(2));
        assert_eq!(press("[bksp]", 2), Some(0));
        assert_eq!(press("[bksp]", 0), Some(0));
    }

    #[test]
    fn example_reachable_set() {
        let buttons = parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]".as_bytes()).unwrap();
        let values: Vec<Value> = reachable(&buttons, Some(3), Value::MAX)
            .into_keys()
            .collect();
        assert_eq!(
            values,
            [
                0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
                999
            ]
        );
    }

    #[test]
    fn example_part2_sum() {
        let buttons = parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]".as_bytes()).unwrap();
        assert_eq!(
            reachable(&buttons, None, 9999).keys().sum::<Value>(),
            35332647
        );
    }
}
