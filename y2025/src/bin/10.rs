use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufRead, BufReader};
use y2025::*;

const DAY: &str = "10";
const INPUT_FILE: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input/", DAY, ".txt");

const TEST: &str = "\
[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}
";

#[derive(Debug)]
struct Machine {
    #[expect(dead_code, reason = "parsed for the unfinished part 2")]
    size: usize,
    lights: Vec<bool>,
    buttons: Vec<Vec<usize>>,
    #[expect(dead_code, reason = "parsed for the unfinished part 2")]
    joltage: Vec<usize>,
}

impl From<&str> for Machine {
    fn from(value: &str) -> Self {
        let parts = value.split_ascii_whitespace().collect::<Vec<_>>();

        let light_part = parts[0];
        let lights = light_part[1..light_part.len() - 1]
            .chars()
            .map(|c| c == '#')
            .collect::<Vec<_>>();

        let size = lights.len();

        let button_parts = &parts[1..parts.len() - 1];
        let buttons = button_parts
            .iter()
            .map(|button| {
                button[1..button.len() - 1]
                    .split(',')
                    .map(|v| v.parse::<usize>().unwrap())
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        let joltage_part = parts[parts.len() - 1];
        let joltage = joltage_part[1..joltage_part.len() - 1]
            .split(',')
            .map(|v| v.parse::<usize>().unwrap())
            .collect::<Vec<_>>();

        Self {
            size,
            lights,
            buttons,
            joltage,
        }
    }
}

impl Machine {
    fn solve_lights(&self) -> usize {
        let binary_buttons = self
            .buttons
            .iter()
            .map(|b| b.iter().map(|n| 1u32 << n).sum::<u32>())
            .collect::<Vec<_>>();

        let binary_lights = self
            .lights
            .iter()
            .enumerate()
            .filter(|(_, n)| **n)
            .map(|(i, _)| 1u32 << i)
            .sum::<u32>();

        let mut queue = VecDeque::new();
        queue.push_back((0, 0));

        while let Some((presses, lights)) = queue.pop_front() {
            for button in binary_buttons.iter() {
                let new_lights = lights ^ button;

                if new_lights == binary_lights {
                    return presses + 1;
                }

                queue.push_back((presses + 1, new_lights));
            }
        }

        unreachable!("no solution found");
    }
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        Ok(reader
            .lines()
            .map(|l| Machine::from(l.unwrap().as_str()))
            .map(|l| l.solve_lights())
            .sum::<usize>())
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(7, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        Ok(reader
            .lines()
            .map(|l| Machine::from(l.unwrap().as_str()))
            .map(|m| {
                let binary_buttons = m
                    .buttons
                    .iter()
                    .map(|b| b.iter().map(|n| 1u32 << n).sum::<u32>())
                    .collect::<Vec<_>>();

                let binary_lights = m
                    .lights
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| **n)
                    .map(|(i, _)| 1u32 << i)
                    .sum::<u32>();

                let mut queue = VecDeque::new();
                queue.push_back((0, 0));

                while let Some((presses, lights)) = queue.pop_front() {
                    for button in binary_buttons.iter() {
                        let new_lights = lights ^ button;

                        if new_lights == binary_lights {
                            return presses + 1;
                        }

                        queue.push_back((presses + 1, new_lights));
                    }
                }

                unreachable!("no solution found");
            })
            .sum::<usize>())
    }

    assert_eq!(33, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
