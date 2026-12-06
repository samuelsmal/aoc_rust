use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
#[allow(unused_imports)]
use itertools::Itertools;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use y2026::*;

const DAY: &str = "06";
const INPUT_DIR: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input");
const INPUT_FILE: &str = concatcp!(INPUT_DIR, "/", DAY, ".txt");

type Id = u32;
type Pos = (isize, isize);

/// Three lights and the coordinates they must have after the grid is oriented.
type Anchors = [(Id, Pos); 3];

const EXAMPLE_ANCHORS: Anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
const EXAMPLE_QUERY: Id = 7;
const ANCHORS: Anchors = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
const QUERY: Id = 2026;

/// The 8 rotations and flips of the plane (the symmetries of a square).
const ORIENTATIONS: [fn(Pos) -> Pos; 8] = [
    |(x, y)| (x, y),
    |(x, y)| (-y, x),
    |(x, y)| (-x, -y),
    |(x, y)| (y, -x),
    |(x, y)| (-x, y),
    |(x, y)| (y, x),
    |(x, y)| (x, -y),
    |(x, y)| (-y, -x),
];

/// Each light ID and the set of lights it is connected to (both directions).
type Graph = HashMap<Id, HashSet<Id>>;

fn read_graph<R: BufRead>(reader: R) -> Result<Graph> {
    let mut graph = Graph::new();
    for line in reader.lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (id, others) = line
            .split_once('-')
            .ok_or_else(|| anyhow!("no dash in line {line:?}"))?;
        let id: Id = id.trim().parse()?;
        graph.entry(id).or_default();
        for other in others.split(',') {
            let other: Id = other.trim().parse()?;
            graph.entry(id).or_default().insert(other);
            graph.entry(other).or_default().insert(id);
        }
    }
    Ok(graph)
}

/// The lights laid out on an n x n grid, in one orientation of many.
struct Layout {
    n: isize,
    /// Light IDs in row-major order.
    cells: Vec<Id>,
    /// The grid position (x, y) of each light.
    pos: HashMap<Id, Pos>,
}

impl Layout {
    fn at(&self, x: isize, y: isize) -> Id {
        self.cells[(y * self.n + x) as usize]
    }
}

/// Lays the lights out on the grid, row by row.
///
/// Corners have 2 connections, boundary lights 3 and inner lights 4.
/// - (0, 0) is the corner with the smallest ID.
/// - Top row: the next light is the unplaced neighbor of the previous light that has
///   at most 3 connections. At (1, 0) there are two such lights; the smaller ID is
///   taken, which only sets the orientation of the grid.
/// - Other rows: the light at (x, y) is the only unplaced neighbor of the light at
///   (x, y - 1), because the left, right and upper neighbors of that light are placed.
///
/// At the end, each connection must join two adjacent cells, and the grid must have
/// all 2 n (n - 1) connections of a square grid.
fn assemble(graph: &Graph) -> Result<Layout> {
    let n = (graph.len() as f64).sqrt().round() as isize;
    ensure!(
        n * n == graph.len() as isize,
        "{} lights do not make a square grid",
        graph.len()
    );
    let corner = graph
        .iter()
        .filter(|(_, links)| links.len() == 2)
        .map(|(&id, _)| id)
        .min()
        .context("no corner (light with 2 connections)")?;

    let mut cells = Vec::with_capacity(graph.len());
    cells.push(corner);
    let mut placed = HashSet::from([corner]);

    for i in 1..n * n {
        let (x, y) = (i % n, i / n);
        let (from, on_top_row) = if y == 0 {
            (cells[(i - 1) as usize], true)
        } else {
            (cells[(i - n) as usize], false)
        };
        let candidates: Vec<Id> = graph[&from]
            .iter()
            .copied()
            .filter(|c| !placed.contains(c))
            .filter(|c| !on_top_row || graph[c].len() <= 3)
            .sorted()
            .collect();
        let id = match candidates.as_slice() {
            [only] => *only,
            [smallest, _] if (x, y) == (1, 0) => *smallest,
            [] => bail!("no light fits cell ({x}, {y})"),
            many => bail!("cell ({x}, {y}) has {} candidates: {many:?}", many.len()),
        };
        cells.push(id);
        placed.insert(id);
    }

    let pos: HashMap<Id, Pos> = cells
        .iter()
        .enumerate()
        .map(|(i, &id)| (id, (i as isize % n, i as isize / n)))
        .collect();

    let mut ends = 0;
    for (id, links) in graph {
        let (x, y) = pos[id];
        for other in links {
            let (ox, oy) = pos[other];
            ensure!(
                (x - ox).abs() + (y - oy).abs() == 1,
                "lights {id} and {other} are connected but not adjacent"
            );
        }
        ends += links.len();
    }
    ensure!(
        ends as isize == 4 * n * (n - 1),
        "{} connections, but a {n} x {n} grid has {}",
        ends / 2,
        2 * n * (n - 1)
    );

    let layout = Layout { n, cells, pos };
    if log::log_enabled!(log::Level::Debug) {
        for y in 0..n {
            log::debug!("{}", (0..n).map(|x| layout.at(x, y)).join(" "));
        }
    }
    Ok(layout)
}

/// Rotates and flips the grid, then shifts it, so that each anchor light is at its
/// coordinates. Returns the coordinates of `query` in that position.
fn orient(layout: &Layout, anchors: &Anchors, query: Id) -> Result<Pos> {
    let at = |id: Id| {
        layout
            .pos
            .get(&id)
            .copied()
            .with_context(|| format!("light {id} is not in the grid"))
    };
    let anchors: Vec<(Pos, Pos)> = anchors
        .iter()
        .map(|&(id, target)| Ok((at(id)?, target)))
        .collect::<Result<_>>()?;
    let query = at(query)?;
    let (first, (tx, ty)) = anchors[0];

    let found = ORIENTATIONS
        .iter()
        .filter_map(|turn| {
            let (fx, fy) = turn(first);
            let place = |p: Pos| {
                let (x, y) = turn(p);
                (x + tx - fx, y + ty - fy)
            };
            anchors
                .iter()
                .all(|&(grid_pos, target)| place(grid_pos) == target)
                .then(|| place(query))
        })
        .collect_vec();
    match found.as_slice() {
        [only] => Ok(*only),
        [] => bail!("no rotation or flip puts the anchor lights at their coordinates"),
        many => bail!(
            "{} orientations fit the anchor lights: {many:?}",
            many.len()
        ),
    }
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<Id> {
        let graph = read_graph(reader)?;
        let layout = assemble(&graph)?;
        let n = layout.n;
        ensure!(n % 2 == 1, "a {n} x {n} grid has no single middle light");
        Ok(layout.at(n / 2, n / 2))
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

    fn part2<R: BufRead>(reader: R, anchors: &Anchors, query: Id) -> Result<String> {
        let graph = read_graph(reader)?;
        let layout = assemble(&graph)?;
        let (x, y) = orient(&layout, anchors, query)?;
        Ok(format!("{x},{y}"))
    }

    // Checks part2 against input/DD.example2.txt (or DD.example.txt) and input/DD.answer2.txt
    check_example(INPUT_DIR, DAY, 2, |r| {
        part2(r, &EXAMPLE_ANCHORS, EXAMPLE_QUERY)
    })?;

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file, &ANCHORS, QUERY)?);
    println!("Result = {}", result);
    check_solution(INPUT_DIR, DAY, 2, &result)?;
    //endregion

    Ok(())
}
