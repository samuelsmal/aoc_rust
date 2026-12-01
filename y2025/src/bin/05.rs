use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use std::cmp::{max, min};
use std::fs::File;
use std::io::{BufRead, BufReader};
use y2025::*;

const DAY: &str = "05";
const INPUT_FILE: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input/", DAY, ".txt");

const TEST: &str = "\
3-5
10-14
16-20
12-18

1
5
8
11
17
32
";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let mut ranges = Vec::new();
        let mut ids: Vec<usize> = Vec::new();

        let lines: Vec<String> = reader.lines().collect::<Result<_, _>>()?;

        for line in lines {
            if line.is_empty() {
                continue;
            }
            if line.contains("-") {
                let (a, b) = line.split_once('-').unwrap();
                ranges.push((a.parse().unwrap(), b.parse().unwrap()));
            } else {
                ids.push(line.trim().parse().unwrap());
            }
        }

        Ok(ids
            .into_iter()
            .filter(|id| ranges.iter().any(|(r1, r2)| id >= r1 && id <= r2))
            .count())
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(3, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let mut ranges: Vec<(usize, usize)> = Vec::new();

        let lines: Vec<String> = reader.lines().collect::<Result<_, _>>()?;

        for line in lines {
            if line.is_empty() {
                continue;
            }
            if line.contains("-") {
                let (a, b) = line.split_once('-').unwrap();
                ranges.push((a.parse().unwrap(), b.parse().unwrap()));
            } else {
                break;
            }
        }

        ranges.sort_by_key(|(a, _)| *a);
        let mut overlap = 0;
        while overlap < ranges.len() - 1 {
            let (a1, b1) = ranges[overlap];
            let (a2, b2) = ranges[overlap + 1];

            if b1 < a2 {
                overlap += 1;
            } else {
                ranges[overlap] = (min(a1, a2), max(b1, b2));
                ranges.remove(overlap + 1);
            }
        }
        Ok(ranges.iter().map(|(a, b)| b - a + 1).sum::<usize>())
    }

    assert_eq!(14, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
