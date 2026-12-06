use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
#[allow(unused_imports)]
use itertools::Itertools;
use std::fs::File;
use std::io::{BufRead, BufReader};
use y2026::*;

const DAY: &str = "04";
const INPUT_DIR: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input");
const INPUT_FILE: &str = concatcp!(INPUT_DIR, "/", DAY, ".txt");

/// Returns the fewest printer instructions that reproduce `barcode`.
/// `?` matches any color.
///
/// The printer repeats its instructions from the start, so position `i` always
/// comes from instruction `i % p`. `p` works if, for each instruction, all known
/// colors at its positions are equal. `p == barcode.len()` always works.
fn min_instructions(barcode: &[u8]) -> usize {
    (1..=barcode.len())
        .find(|&p| {
            // Instruction j prints positions j, j + p, j + 2p, ...
            (0..p).all(|j| {
                barcode[j..]
                    .iter()
                    .step_by(p)
                    .filter(|&&c| c != b'?')
                    .all_equal()
            })
        })
        .unwrap_or(1)
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        reader
            .lines()
            .map(|line| Ok(min_instructions(line?.trim().as_bytes())))
            .sum()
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
        // The input is one barcode: join the lines without newlines.
        let barcode: String = reader
            .lines()
            .map(|line| Ok(line?.trim().to_owned()))
            .collect::<Result<_>>()?;
        Ok(min_instructions(barcode.as_bytes()))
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
