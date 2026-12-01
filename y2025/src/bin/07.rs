use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use std::fs::File;
use std::io::{BufRead, BufReader};
use y2025::grid::Grid;
use y2025::*;

const DAY: &str = "07";
const INPUT_FILE: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input/", DAY, ".txt");

const TEST: &str = "\
.......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............
";

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Tile {
    Start,
    Split,
    Empty,
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(mut reader: R) -> Result<usize> {
        let mut contents = String::new();
        reader.read_to_string(&mut contents)?;

        let g = Grid::read(&contents, |c| match c {
            'S' => Tile::Start,
            '^' => Tile::Split,
            '.' => Tile::Empty,
            _ => unreachable!(),
        });

        let start_pos = g
            .iter()
            .find_map(|(x, _, t)| if t == Tile::Start { Some(x) } else { None })
            .unwrap();

        let mut lasers = vec![false; g.width() as usize];
        lasers[start_pos as usize] = true;

        let mut buffer = vec![false; g.width() as usize];
        let mut split_count = 0;

        for y in 1..g.height() {
            buffer.fill(false);

            for x in 0..g.width() {
                let i = x as usize;
                if !lasers[i] {
                    continue;
                }

                match g.get(x, y).unwrap() {
                    Tile::Start | Tile::Empty => {
                        buffer[i] = lasers[i];
                    }
                    Tile::Split => {
                        split_count += 1;

                        if x > 0 {
                            buffer[i - 1] = true;
                        }
                        if x < g.width() - 1 {
                            buffer[i + 1] = true;
                        }
                    }
                }
            }

            std::mem::swap(&mut lasers, &mut buffer);
        }

        Ok(split_count)
    }

    assert_eq!(21, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(mut reader: R) -> Result<usize> {
        let mut contents = String::new();
        reader.read_to_string(&mut contents)?;

        let g = Grid::read(&contents, |c| match c {
            'S' => Tile::Start,
            '^' => Tile::Split,
            '.' => Tile::Empty,
            _ => unreachable!(),
        });

        let start_pos = g
            .iter()
            .find_map(|(x, _, t)| if t == Tile::Start { Some(x) } else { None })
            .unwrap();

        let mut lasers = vec![0_usize; g.width() as usize];
        lasers[start_pos as usize] = 1;

        let mut buffer = vec![0_usize; g.width() as usize];

        for y in 1..g.height() {
            buffer.fill(0_usize);

            for x in 0..g.width() {
                let i = x as usize;
                if !lasers[i] == 0 {
                    continue;
                }

                match g.get(x, y).unwrap() {
                    Tile::Start | Tile::Empty => {
                        buffer[i] += lasers[i];
                    }
                    Tile::Split => {
                        if x > 0 {
                            buffer[i - 1] += lasers[i];
                        }
                        if x < g.width() - 1 {
                            buffer[i + 1] += lasers[i];
                        }
                    }
                }
            }

            std::mem::swap(&mut lasers, &mut buffer);
        }

        Ok(lasers.iter().sum())
    }

    assert_eq!(40, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
