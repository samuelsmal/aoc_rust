use y2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
#[allow(unused_imports)]
use counter::Counter;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "01";
const INPUT_FILE: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input/", DAY, ".txt");

const TEST: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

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

    assert_eq!(186276, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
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

    assert_eq!(193050, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
