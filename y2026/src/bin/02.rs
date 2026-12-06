use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
#[allow(unused_imports)]
use counter::Counter;
use std::fs::File;
use std::io::{BufRead, BufReader};
use y2026::*;

const DAY: &str = "02";
const INPUT_DIR: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input");
const INPUT_FILE: &str = concatcp!(INPUT_DIR, "/", DAY, ".txt");

fn to_index(b: u8) -> usize {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

fn dist(current: usize, target: usize) -> usize {
    if current == target {
        6
    } else {
        if current > target {
            (target + 6) - current
        } else {
            target - current
        }
    }
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let line = reader.lines().next().context("input is empty")??;
        let waypoints = line.trim().as_bytes();

        let mut current_index = 0;
        let mut total = 0;

        for &i in waypoints {
            let ii = to_index(i);
            total += dist(current_index, ii);
            current_index = ii;
        }

        Ok(total)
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

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let line = reader.lines().next().context("input is empty")??;
        let waypoints = line.trim().chars().collect::<Counter<_>>();

        Ok(waypoints.into_iter().map(|(_k, v)| 6 * v - 1).sum())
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
