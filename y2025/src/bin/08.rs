use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use itertools::sorted;
use std::cmp::Reverse;
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use y2025::point3d::Point3D;
use y2025::*;

const DAY: &str = "08";
const INPUT_FILE: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input/", DAY, ".txt");

const TEST: &str = "\
#10
162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689
";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let lines: Vec<String> = reader.lines().collect::<Result<Vec<_>, _>>()?;
        let mut lines = lines.iter().peekable();

        let joint_count = if lines.peek().unwrap().starts_with('#') {
            lines.next().unwrap()[1..].trim().parse::<usize>().unwrap()
        } else {
            1000
        };

        let points = lines.map(|s| Point3D::from(s.as_str())).collect_vec();
        let points_len = points.len();

        let mut distances = vec![];
        for i in 0..points_len {
            for j in i + 1..points_len {
                distances.push((points[i].distance_squared(&points[j]), (i, j)));
            }
        }
        distances.sort_by_key(|(d, _)| *d);

        let mut regions = (0..points_len).collect_vec();

        let mut distances = distances.iter();
        for _i in 0..joint_count {
            let (_, (i, j)) = distances.next().unwrap();

            let region_to_keep = regions[*i];
            let region_to_replace = regions[*j];
            for region in regions.iter_mut() {
                if *region == region_to_replace {
                    *region = region_to_keep;
                }
            }
        }

        Ok(
            sorted((0..points_len).map(|r_id| regions.iter().filter(|r| **r == r_id).count()))
                .rev()
                .take(3)
                .product::<usize>(),
        )
    }

    assert_eq!(40, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let lines: Vec<String> = reader.lines().collect::<Result<Vec<_>, _>>()?;
        let mut lines = lines.iter().peekable();

        // Remove the first line in the test case
        if lines.peek().unwrap().starts_with('#') {
            lines.next();
        }

        let points = lines.map(|s| Point3D::from(s.as_str())).collect_vec();
        let points_len = points.len();

        let mut distances = vec![];
        for i in 0..points_len {
            for j in i + 1..points_len {
                distances.push((points[i].distance_squared(&points[j]), (i, j)));
            }
        }
        distances.sort_by_key(|(d, _)| *d);

        let mut regions = (0..points_len).collect_vec();

        let mut distances = distances.iter();
        loop {
            let (_, (i, j)) = distances.next().unwrap();

            if regions[*i] == regions[*j] {
                continue;
            }

            let region_to_keep = regions[*i];
            let region_to_replace = regions[*j];
            for region in regions.iter_mut() {
                if *region == region_to_replace {
                    *region = region_to_keep;
                }
            }

            // If there's only one region, we're done
            // The answer is the product of the two points' x
            if regions.iter().all(|r| *r == region_to_keep) {
                return Ok((points[*i].x * points[*j].x) as usize);
            }
        }
    }

    assert_eq!(25272, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
