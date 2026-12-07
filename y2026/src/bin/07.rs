use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
#[allow(unused_imports)]
use itertools::Itertools;
use std::fs::File;
use std::io::{BufRead, BufReader};
use y2026::linear::LinearSystem;
use y2026::*;

const DAY: &str = "07";
const INPUT_DIR: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input");
const INPUT_FILE: &str = concatcp!(INPUT_DIR, "/", DAY, ".txt");

fn parse_pos(s: &str) -> Result<(i64, i64)> {
    let (x, y) = s
        .split_once(',')
        .ok_or_else(|| anyhow!("no comma in {s:?}"))?;
    Ok((x.trim().parse()?, y.trim().parse()?))
}

/// Reads the rules into one linear system, with x and y as the two right-hand sides.
///
/// Each rule is an equation. A chain of rules can fix a point that no single rule
/// fixes, in the forward direction (as the puzzle input states the rules) or in the
/// backward direction (by "flipping" the stated rules). Some points have more than
/// one rule. Stops with an error if two rules contradict each other.
fn read_system<R: BufRead>(reader: R) -> Result<LinearSystem<String, 2>> {
    let mut system = LinearSystem::new();
    for line in reader.lines() {
        let line = line?;
        let words = line.split_whitespace().collect_vec();
        let added = match words.as_slice() {
            [] => continue,
            // `P is at x,y`: P = (x, y)
            [p, "is", "at", pos] => {
                let (x, y) = parse_pos(pos)?;
                system.add([(p.to_string(), 1)], [x, y])
            }
            // `P is +dx,+dy from Q`: P - Q = (dx, dy)
            [p, "is", delta, "from", q] => {
                let (dx, dy) = parse_pos(delta)?;
                system.add([(p.to_string(), 1), (q.to_string(), -1)], [dx, dy])
            }
            // `P is between A and B`: 2 P - A - B = 0
            [p, "is", "between", a, "and", b] => system.add(
                [(p.to_string(), 2), (a.to_string(), -1), (b.to_string(), -1)],
                [0, 0],
            ),
            _ => bail!("unknown rule in line {line:?}"),
        };
        added.with_context(|| format!("rule {line:?}"))?;
    }
    Ok(system)
}

/// Reads the rules, solves them, and returns the position of `name` as `x,y`.
fn position_of<R: BufRead>(reader: R, name: &str) -> Result<String> {
    let system = read_system(reader)?;
    log::debug!("{} points have a unique position", system.values().count());
    let [x, y] = system
        .value(name)
        .with_context(|| format!("the rules do not fix point {name}"))?;
    Ok(format!("{x},{y}"))
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<String> {
        position_of(reader, "SHOVEL")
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

    fn part2<R: BufRead>(reader: R) -> Result<String> {
        position_of(reader, "X")
    }

    // The example has no point X, and part 2 gives no example answer.
    // check_example(INPUT_DIR, DAY, 2, part2)?;

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    check_solution(INPUT_DIR, DAY, 2, &result)?;
    //endregion

    Ok(())
}
