use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
#[allow(unused_imports)]
use itertools::Itertools;
use std::fs::File;
use std::io::{BufRead, BufReader};
use y2026::grid::Grid;
use y2026::*;

const DAY: &str = "03";
const INPUT_DIR: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input");
const INPUT_FILE: &str = concatcp!(INPUT_DIR, "/", DAY, ".txt");

/// Reads the puzzle grid. `#` is `true`, `.` is `false`.
fn parse<R: BufRead>(mut reader: R) -> Result<Grid<bool>> {
    let mut contents = String::new();
    reader.read_to_string(&mut contents)?;
    Ok(Grid::read(&contents, |c| c == '#'))
}

/// Counts the squares whose four corners are all `#`.
/// With `rotated == false`, only axis-aligned squares count.
fn count_squares(g: &Grid<bool>, rotated: bool) -> usize {
    // Grid::iter is row-major: a cell B comes after a cell A when dy > 0,
    // or when dy == 0 and dx > 0.
    let cells: Vec<(isize, isize)> = g.iter().filter(|c| c.2).map(|(x, y, _)| (x, y)).collect();
    let mut squares = 0;

    // A is a corner, B is the next corner along an edge.
    // Exactly one of the four edges of a square has dx > 0 and dy >= 0,
    // so each square counts one time.
    for (i, &(ax, ay)) in cells.iter().enumerate() {
        // The corner A + (-dy, dx) must be in the grid, so dy <= ax.
        // Without rotation, dy is 0.
        let max_by = if rotated { ay + ax } else { ay };

        for &(bx, by) in &cells[i + 1..] {
            if by > max_by {
                break;
            }
            let (dx, dy) = (bx - ax, by - ay);
            // Turn (dx, dy) by 90° to get the other two corners.
            if dx > 0
                && g.get(ax - dy, ay + dx) == Some(true)
                && g.get(bx - dy, by + dx) == Some(true)
            {
                squares += 1;
            }
        }
    }

    squares
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        Ok(count_squares(&parse(reader)?, false))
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
        Ok(count_squares(&parse(reader)?, true))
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
