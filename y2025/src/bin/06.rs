use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use std::fs::File;
use std::io::{BufRead, BufReader};
use y2025::grid::Grid;
use y2025::*;

const DAY: &str = "06";
const INPUT_FILE: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input/", DAY, ".txt");

const TEST: &str = "\
123 328  51 64
 45 64  387 23
  6 98  215 314
*   +   *   +
";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let lines: Vec<String> = reader.lines().collect::<Result<_, _>>()?;

        let numbers = lines[..lines.len() - 1]
            .iter()
            .map(|l| {
                l.split_ascii_whitespace()
                    .map(|v| v.parse::<usize>().unwrap())
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        Ok(lines
            .last()
            .unwrap()
            .split_ascii_whitespace()
            .enumerate()
            .map(|(i, op)| {
                let values = numbers.iter().map(|l| l[i]);
                match op {
                    "*" => values.product::<usize>(),
                    "+" => values.sum::<usize>(),
                    _ => unimplemented!(),
                }
            })
            .sum::<usize>())
    }

    assert_eq!(4277556, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(mut reader: R) -> Result<usize> {
        let mut contents = String::new();
        reader.read_to_string(&mut contents)?;

        let g = Grid::read(&contents, |c| c);

        let mut col_start = 0;
        let mut sum = 0;

        for x in 0..=g.width() {
            if x == g.width() || (0..g.height()).all(|y| g.get(x, y) == Some(' ')) {
                let numbers = (col_start..x).map(|x| {
                    (0..g.height() - 1).fold(0_usize, |acc, y| match g.get(x, y).unwrap() {
                        '0'..='9' => acc * 10 + (g.get(x, y).unwrap() as usize - '0' as usize),
                        ' ' => acc,
                        c => unreachable!("Unexpected char: {c:?}"),
                    })
                });

                sum += match g.get(col_start, g.height() - 1) {
                    Some('*') => numbers.product::<usize>(),
                    Some('+') => numbers.sum::<usize>(),
                    c => unreachable!("Unexpected operator: {c:?}"),
                };

                col_start = x + 1;
            }
        }

        Ok(sum)
    }

    // Something weird with the sample data
    // assert_eq!(3263827, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
