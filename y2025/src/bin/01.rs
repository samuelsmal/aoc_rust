use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};
use y2025::*;

const DAY: &str = "01";
const INPUT_FILE: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input/", DAY, ".txt");

const TEST: &str = "\
L68
L30
R48
L5
R60
L55
L1
L99
R14
L82
";

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct Turn {
    direction: Direction,
    steps: usize,
}

impl From<&str> for Turn {
    fn from(s: &str) -> Self {
        let (dir_str, steps_str) = s.split_at(1);
        let direction = match dir_str {
            "L" => Direction::Left,
            "R" => Direction::Right,
            _ => panic!("Invalid direction: {}", dir_str),
        };
        let steps = steps_str
            .parse::<usize>()
            .unwrap_or_else(|_| panic!("Invalid steps: {}", steps_str));

        Turn { direction, steps }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct Dial {
    size: usize,
    position: usize,
    zeros: usize,
}

impl Dial {
    fn new(size: usize, position: usize) -> Self {
        Dial {
            size,
            position,
            zeros: 0,
        }
    }

    fn apply(&self, turn: Turn) -> Self {
        let mut new_dial = *self;

        match turn.direction {
            Direction::Left => {
                new_dial.position = (new_dial.position + new_dial.size
                    - (turn.steps % new_dial.size))
                    % new_dial.size;
            }
            Direction::Right => {
                new_dial.position = (new_dial.position + turn.steps) % new_dial.size;
            }
        }

        if new_dial.position == 0 {
            new_dial.zeros += 1;
        }

        new_dial
    }
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        Ok(reader
            .lines()
            .map(|l| l.unwrap())
            .map(|l| Turn::from(l.as_str()))
            .fold(Dial::new(100, 50), |dial, turn| dial.apply(turn))
            .zeros)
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
        Ok(reader
            .lines()
            .map(|l| l.unwrap())
            .map(|l| Turn::from(l.as_str()))
            .flat_map(|turn| {
                std::iter::repeat_n(
                    Turn {
                        direction: turn.direction,
                        steps: 1,
                    },
                    turn.steps,
                )
            })
            .fold(Dial::new(100, 50), |dial, turn| dial.apply(turn))
            .zeros)
    }

    assert_eq!(6, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
