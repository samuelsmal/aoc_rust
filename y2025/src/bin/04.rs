use std::arch::aarch64::vaba_s8;
use y2025::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::io::Read;
use y2025::grid::Grid;

const DAY: &str = "04";
const INPUT_FILE: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input/", DAY, ".txt");

const TEST: &str = "\
..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.
";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(mut reader: R) -> Result<usize> {
        let mut contents = String::new();
        reader.read_to_string(&mut contents)?;

        let g = Grid::read(&contents, |c| c == '@');

        Ok(g.iter()
            .filter(|(x, y, r)| *r && g.neighbors(*x, *y).filter(|v| *v == Some(true)).count() < 4)
            .count()
            )
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(13, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(mut reader: R) -> Result<usize> {
        let mut contents = String::new();
        reader.read_to_string(&mut contents)?;

        let mut g = Grid::read(&contents, |c| c == '@');

        let initial_count = g.iter().filter(|(_, _, r)| *r).count();
        let mut previous_count = initial_count;

        loop {
            let g_prime = g.map(|x, y, r|
                r && g.neighbors(x, y).filter(|v| *v == Some(true)).count() >= 4);

            let count_prime = g_prime.iter().filter(|(_, _, r)| *r).count();
            if previous_count == count_prime {
                return Ok(initial_count - count_prime);
            }

            g = g_prime;
            previous_count = count_prime;
        }
    }

    assert_eq!(43, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
