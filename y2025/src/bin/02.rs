use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use std::fs::File;
use std::io::{BufRead, BufReader};
use y2025::*;

const DAY: &str = "02";
const INPUT_FILE: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input/", DAY, ".txt");

const TEST: &str = "\
11-22,95-115,998-1012,1188511880-1188511890,222220-222224,
1698522-1698528,446443-446449,38593856-38593862,565653-565659,
824824821-824824827,2121212118-2121212124
";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        Ok(reader
            .lines()
            .map(|line| line.unwrap().trim().to_string())
            .flat_map(|line| {
                line.split(",")
                    .map(|s| s.trim().to_string())
                    .collect::<Vec<_>>()
            })
            .filter(|s| !s.is_empty())
            .map(|s| {
                let (a, b) = s.split_once("-").expect("invalid range");
                (
                    a.parse::<usize>()
                        .unwrap_or_else(|_| panic!("failed to parse {}", a)),
                    b.parse::<usize>()
                        .unwrap_or_else(|_| panic!("failed to parse {}", b)),
                )
            })
            .flat_map(|(start, end)| start..=end)
            .filter(|num| {
                let s = num.to_string();
                let len = s.len();
                if len % 2 != 0 {
                    return false;
                }
                s[..len / 2] == s[len / 2..]
            })
            .sum::<usize>())
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(1227775554, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        fn is_repeated(s: &str, n: usize) -> bool {
            let len = s.len();
            if len % n != 0 {
                return false;
            }

            let chunk_size = len / n;
            let chunk = &s[0..chunk_size];
            for i in 0..n {
                if &s[i * chunk_size..(i + 1) * chunk_size] != chunk {
                    return false;
                }
            }

            true
        }

        Ok(reader
            .lines()
            .map(|line| line.unwrap().trim().to_string())
            .flat_map(|line| {
                line.split(",")
                    .map(|s| s.trim().to_string())
                    .collect::<Vec<_>>()
            })
            .filter(|s| !s.is_empty())
            .map(|s| {
                let (a, b) = s.split_once("-").expect("invalid range");
                (
                    a.parse::<usize>()
                        .unwrap_or_else(|_| panic!("failed to parse {}", a)),
                    b.parse::<usize>()
                        .unwrap_or_else(|_| panic!("failed to parse {}", b)),
                )
            })
            .flat_map(|(start, end)| start..=end)
            .filter(|num| {
                let s = num.to_string();
                (2..=s.len()).any(|chunk_size| is_repeated(&s, chunk_size))
            })
            .sum::<usize>())
    }

    assert_eq!(4174379265, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
