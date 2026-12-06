use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
#[allow(unused_imports)]
use counter::Counter;
use std::fs::File;
use std::io::{BufRead, BufReader};
use y2026::*;

const DAY: &str = "01";
const INPUT_DIR: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input");
const INPUT_FILE: &str = concatcp!(INPUT_DIR, "/", DAY, ".txt");

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let counts = reader
            .lines()
            .map(|l| Ok(l?.trim().parse::<usize>()?))
            .collect::<Result<Counter<_>>>()?;
        // Assumptions not checked here:
        // - The input has at least 3 distinct values. With fewer, the product
        //   uses fewer than 3 factors and gives a wrong answer silently.
        // - On equal counts, k_most_common_ordered selects the smaller value.
        //   This must match the tie rule of the puzzle.
        Ok(counts
            .k_most_common_ordered(3)
            .into_iter()
            .map(|(value, _count)| value)
            .product())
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
        let counts = reader
            .lines()
            .map(|l| Ok(l?.trim().parse::<usize>()?))
            .collect::<Result<Counter<_>>>()?;
        // Same issue as above with ties.
        Ok(counts
            .most_common_ordered()
            .into_iter()
            .rev()
            .take(3)
            .map(|(value, _count)| value)
            .product())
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
