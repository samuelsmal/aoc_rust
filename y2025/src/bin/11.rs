use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use y2025::*;

const DAY: &str = "11";
const INPUT_FILE: &str = concatcp!(env!("CARGO_MANIFEST_DIR"), "/input/", DAY, ".txt");

const TEST: &str = "\
aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out
";

const TEST2: &str = "\
svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out
";
fn paths(outputs: &HashMap<String, Vec<String>>, src: &str, dst: &str) -> usize {
    if src == dst {
        return 1;
    }

    let mut total = 0;
    if let Some(dsts) = outputs.get(src) {
        for next in dsts {
            total += paths(outputs, next, dst);
        }
    }

    total
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let mut outputs: HashMap<String, Vec<String>> = HashMap::new();

        for line in reader.lines() {
            let line = line.unwrap();
            let (src, dsts) = line.split_once(":").unwrap();
            for dst in dsts.split_ascii_whitespace() {
                outputs
                    .entry(src.to_string())
                    .or_insert_with(Vec::new)
                    .push(dst.to_string());
            }
        }

        Ok(paths(&outputs, "you", "out"))
    }

    // TODO: Set the expected answer for the test input
    assert_eq!(5, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let mut outputs: HashMap<String, Vec<String>> = HashMap::new();

        for line in reader.lines() {
            let line = line.unwrap();
            let (src, dsts) = line.split_once(":").unwrap();
            for dst in dsts.split_ascii_whitespace() {
                outputs
                    .entry(src.to_string())
                    .or_insert_with(Vec::new)
                    .push(dst.to_string());
            }
        }

        let p1: usize = [
            paths(&outputs, "svr", "fft"),
            paths(&outputs, "fft", "dac"),
            paths(&outputs, "dac", "out"),
        ]
        .iter()
        .product();

        let p2: usize = [
            paths(&outputs, "svr", "dac"),
            paths(&outputs, "dac", "fft"),
            paths(&outputs, "fft", "out"),
        ]
        .iter()
        .product();

        Ok(p1 + p2)
    }

    assert_eq!(2, part2(BufReader::new(TEST2.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
