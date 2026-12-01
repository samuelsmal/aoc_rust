use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};
use y2025::*;

const DAY: &str = "12";
const INPUT_FILE: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input/", DAY, ".txt");

#[expect(dead_code, reason = "the assert that uses it is commented out")]
const TEST: &str = "\
0:
###
##.
##.

1:
###
##.
.##

2:
.##
###
##.

3:
##.
###
##.

4:
###
#..
###

5:
###
.#.
###

4x4: 0 0 0 0 2 0
12x5: 1 0 1 0 2 2
12x5: 1 0 1 0 3 2
";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Tile {
    id: usize,
    width: usize,
    height: usize,
    data: Vec<bool>,
}

impl From<&str> for Tile {
    fn from(value: &str) -> Self {
        let mut lines = value.lines();
        let id = lines
            .next()
            .unwrap()
            .strip_suffix(':')
            .unwrap()
            .parse::<usize>()
            .unwrap();

        let mut data = Vec::new();

        let mut height = 0;
        while let Some(line) = lines.next()
            && !line.trim().is_empty()
        {
            height += 1;

            for c in line.chars() {
                data.push(c == '#');
            }
        }
        let width = data.len() / height;

        Tile {
            id,
            width,
            height,
            data,
        }
    }
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(mut reader: R) -> Result<usize> {
        let mut tiles = Vec::new();

        let mut contents = String::new();
        reader.read_to_string(&mut contents)?;

        let mut remaining_input = contents;
        while let Some(next_end) = remaining_input.find("\n\n") {
            let tile_str = &remaining_input[..next_end];
            let tile = Tile::from(tile_str);
            tiles.push(tile);
            remaining_input = remaining_input[next_end + 2..].parse()?;
        }

        // This is the case for given input, this won't generalize to all possible sizes
        assert!(
            tiles.iter().all(|t| t.width == 3 && t.height == 3),
            "Only trivial 3x3 tiles supported"
        );

        let mut count = 0;

        for (line_index, line) in remaining_input.lines().enumerate() {
            let (size, rest) = line.split_once(": ").unwrap();
            let (width, height) = size.split_once('x').unwrap();
            let width: usize = width.parse().unwrap();
            let height: usize = height.parse().unwrap();

            log::info!("Line {line_index}: {width}x{height}");

            let counts: Vec<usize> = rest.split(' ').map(|part| part.parse().unwrap()).collect();

            // Trivially allowed: all tiles fit into their own 3x3 cell
            let tiles_allowed = (width / 3) * (height / 3);
            let total_tiles_requested: usize = counts.iter().sum();
            if total_tiles_requested <= tiles_allowed {
                count += 1;
                continue;
            }

            // Trivially impossible: not enough cells to hold the tiles no matter what
            let total_hashes_requested: usize = counts
                .iter()
                .zip(tiles.iter())
                .map(|(&c, t)| c * t.data.iter().filter(|&&b| b).count())
                .sum();
            let total_hashes_possible = width * height;
            if total_hashes_requested > total_hashes_possible {
                continue;
            }

            panic!("Required non-trivial check for line {line_index}");
        }

        Ok(count)
    }

    // TODO: Set the expected answer for the test input
    //assert_eq!(2, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
