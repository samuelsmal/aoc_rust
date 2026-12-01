use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use y2025::grid::Grid;
use y2025::point2d::Point2D;
use y2025::*;

const DAY: &str = "09";
const INPUT_FILE: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input/", DAY, ".txt");

const TEST: &str = "\
7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3
";

struct Compressed {
    map: HashMap<usize, usize>,
    sizes: Vec<usize>,
}

#[expect(dead_code, reason = "used only by the commented-out part 2 approach")]
impl Compressed {
    fn new(points: &[usize]) -> Self {
        let gapped = points.iter().flat_map(|&p| [p, p + 1]).collect_vec();

        let map: HashMap<usize, usize> = gapped
            .iter()
            .copied()
            .enumerate()
            .map(|(p, c)| (c, p))
            .collect();

        let sizes: Vec<_> = gapped
            .iter()
            .copied()
            .tuple_windows()
            .map(|(a, b)| b - a)
            .collect();

        Self { map, sizes }
    }

    fn get(&self, point: usize) -> usize {
        self.map[&point]
    }

    fn len(&self) -> usize {
        self.sizes.len()
    }
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let tiles: Vec<Point2D> = reader
            .lines()
            .map(|l| Point2D::from(l.unwrap().as_str()))
            .collect();

        Ok(tiles
            .iter()
            .array_combinations()
            .map(|[p1, p2]| (p1.x.abs_diff(p2.x) + 1) * (p1.y.abs_diff(p2.y) + 1))
            .max()
            .unwrap())

        /*
        let mut max_area = 0_usize;
        for i in 0..tiles.len() {
            for j in i + 1..tiles.len() {
                let xd = (tiles[i].x - tiles[j].x).abs() + 1;
                let yd = (tiles[i].y - tiles[j].y).abs() + 1;
                let area = (xd * yd) as usize;

                if area > max_area {
                    max_area = area;
                }
            }
        }

        Ok(max_area)

             */
    }

    assert_eq!(50, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    assert_eq!(4758121828, result);

    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        /*
        let points: Vec<(usize, usize)> = reader.lines()
            .map(|l| {
                let (x, y) = l.unwrap().split_once(',).unwrap();
                (x.parse::<usize>().unwrap(), y.parse::<usize>().unwrap())
            })
            .collect_vec();

        let x_coords = points.iter()
            .map(|&(x, _)| x)
            .sorted()
            .dedup()
            .collect_vec();

        let y_coords = points.iter()
            .map(|&(_, y)| y)
            .sorted()
            .dedup()
            .collect_vec();

        let x_compressed = Compressed::new(&x_coords);
        let y_compressed = Compressed::new(&y_coords);

        let mut g = Grid

         */

        let points: Vec<Point2D> = reader
            .lines()
            .map(|l| Point2D::from(l.unwrap().as_str()))
            .collect();
        let x_points = points
            .iter()
            .map(|p| p.x)
            .sorted()
            .unique()
            .collect::<Vec<_>>();
        let y_points = points
            .iter()
            .map(|p| p.y)
            .sorted()
            .unique()
            .collect::<Vec<_>>();

        let compressed_points = points
            .iter()
            .map(|p| {
                Point2D::new(
                    x_points.iter().position(|&x| x == p.x).unwrap() as isize,
                    y_points.iter().position(|&y| y == p.y).unwrap() as isize,
                )
            })
            .collect::<Vec<_>>();

        #[derive(Debug, Copy, Clone, PartialEq, Eq)]
        enum Cell {
            Unknown,
            Outside,
            Inside,
            Wall,
        }

        let mut grid = Grid::new(
            (x_points.len() + 2) as isize,
            (y_points.len() + 2) as isize,
            Cell::Unknown,
        );

        // Each point is a corner as are all points bewtween them
        // This does assume that either x or y does not change
        for [p1, p2] in compressed_points.iter().array_combinations() {
            if p1.x == p2.x {
                let x = p1.x + 1;
                let y_start = p1.y.min(p2.y) + 1;
                let y_end = p1.y.max(p2.y) + 1;
                for y in y_start..=y_end {
                    grid.set(x, y, Cell::Wall);
                }
            } else if p1.y == p2.y {
                let y = p1.y + 1;
                let x_start = p1.x.min(p2.x) + 1;
                let x_end = p1.x.max(p2.x) + 1;
                for x in x_start..=x_end {
                    grid.set(x, y, Cell::Wall);
                }
            }
        }

        // Flood fill from (0,0) to mark outside
        let mut stack = vec![(0isize, 0isize)];
        while let Some((x, y)) = stack.pop() {
            if grid.get(x, y) != Some(Cell::Unknown) {
                continue;
            }
            grid.set(x, y, Cell::Outside);

            for nx in (x - 1)..=(x + 1) {
                for ny in (y - 1)..=(y + 1) {
                    if (nx == x || ny == y) && grid.get(nx, ny) == Some(Cell::Unknown) {
                        stack.push((nx, ny));
                    }
                }
            }
        }

        // Now any points that are still Unknown are Inside
        for x in 0..grid.width() {
            for y in 0..grid.height() {
                if grid.get(x, y) == Some(Cell::Unknown) {
                    grid.set(x, y, Cell::Inside);
                }
            }
        }

        // For each pair of points, verify that all points in the rectangle are Inside or Wall
        // Then calculate their area (uncompressed) and track the max
        let mut max_area = 0;
        for i in 0..compressed_points.len() {
            for j in i + 1..compressed_points.len() {
                let xd = (points[i].x - points[j].x).abs() + 1;
                let yd = (points[i].y - points[j].y).abs() + 1;
                let area = xd * yd;

                if area <= max_area {
                    continue;
                }

                let x_start = compressed_points[i].x.min(compressed_points[j].x) + 1;
                let x_end = compressed_points[i].x.max(compressed_points[j].x) + 1;
                let y_start = compressed_points[i].y.min(compressed_points[j].y) + 1;
                let y_end = compressed_points[i].y.max(compressed_points[j].y) + 1;

                let mut valid = true;
                'invalidate: for x in x_start..=x_end {
                    for y in y_start..=y_end {
                        match grid.get(x, y) {
                            Some(Cell::Inside) | Some(Cell::Wall) => {}
                            _ => {
                                valid = false;
                                break 'invalidate;
                            }
                        }
                    }
                }
                if !valid {
                    continue;
                }

                max_area = area;
            }
        }

        Ok(max_area.try_into().unwrap())

        /*
        let polygon = Polygon::new(points.clone());

        let mut max_area = 0_usize;

        for i in 0..points.len() {
            for j in i + 1..points.len() {
                // All four vertices must be within the polygon
                let vertices = [
                    Point2D::new(
                        points[i].x.min(points[j].x) + 1,
                        points[i].y.min(points[j].y) + 1,
                    ),
                    Point2D::new(
                        points[i].x.min(points[j].x) + 1,
                        points[i].y.max(points[j].y) - 1,
                    ),
                    Point2D::new(
                        points[i].x.max(points[j].x) - 1,
                        points[i].y.min(points[j].y) + 1,
                    ),
                    Point2D::new(
                        points[i].x.max(points[j].x) - 1,
                        points[i].y.max(points[j].y) - 1,
                    ),
                ];

                if !vertices.iter().all(|p| polygon.contains(p)) {
                    continue
                }

                // No edge of the rectangle can intersect with any edge of the polygon
                let rectangle_edges = vec![
                    Line2D::new(vertices[0], vertices[1]),
                    Line2D::new(vertices[1], vertices[3]),
                    Line2D::new(vertices[3], vertices[2]),
                    Line2D::new(vertices[2], vertices[0]),
                ];

                let mut intersects = false;
                'outer: for rect_edge in &rectangle_edges {
                    for i in 0..points.len() {
                        let poly_edge = Line2D::new(points[i], points[(i + 1) % points.len()]);
                        if rect_edge.intersects(&poly_edge) {
                            intersects = true;
                            break 'outer;
                        }
                    }
                }
                if intersects {
                    continue;
                }


                let xd = (points[i].x - points[j].x).abs() + 1;
                let yd = (points[i].y - points[j].y).abs() + 1;
                let area = (xd * yd) as usize;

                if area > max_area {
                    max_area = area;
                }
            }
        }
        Ok(max_area)

             */
    }

    assert_eq!(24, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
