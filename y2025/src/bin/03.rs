use y2025::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "03";
const INPUT_FILE: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input/", DAY, ".txt");

const TEST: &str = "\
987654321111111
811111111111119
234234234234278
818181911112111
";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        Ok(reader
            .lines()
            .map(|line| line.unwrap())
            .filter(|line| !line.is_empty())
            .map(|line| {
                let digits = line
                    .chars()
                    .map(|c| ((c as u8) - b'0') as usize)
                    .collect_vec();

                let mut max_v = 0;
                for (i, a) in digits.iter().enumerate() {
                    for (j, b) in digits.iter().enumerate() {
                        if i >= j {
                            continue;
                        }

                        let v = *a * 10 + *b;
                        max_v = v.max(max_v);
                    }
                }

                max_v
            })
            .sum::<usize>())
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(357, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        fn max_digits(digits: &[u8], count: usize) -> Option<usize> {
            if count > digits.len() {
                return None;
            }

            if count == 0 {
                return Some(0);
            }

            for target in (0..=9u8).rev() {
                for (index, digit) in digits.iter().enumerate() {
                    if *digit != target {
                        continue;
                    }

                    if let Some(recur) = max_digits(&digits[index + 1..], count - 1) {
                        return Some((*digit as usize) * 10_usize.pow((count as u32) - 1) + recur);
                    }
                }
            }
            None
        }

        Ok(reader
            .lines()
            .map(|line| line.unwrap())
            .filter(|line| !line.is_empty())
            .map(|line| {
                let digits = line
                    .chars()
                    .map(|c| ((c as u8) - b'0') as u8)
                    .collect_vec();

                max_digits(&digits, 12).unwrap()
            })
            .sum::<usize>())
    }

    assert_eq!(3121910778619, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
