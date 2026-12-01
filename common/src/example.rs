//! Check a part against the example that `./aoc` downloads to `input/`.

use std::fmt::Display;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

/// The result of a successful example check.
#[derive(Debug)]
pub enum ExampleCheck {
    /// There is no example file, so the part was not run on an example.
    NoExample,
    /// There is no answer file; holds the result for the example.
    NoAnswer(String),
    /// The result for the example is equal to the answer file.
    Match(String),
}

/// Run `solve` on the example of `part` and compare the result with the answer file.
///
/// Example: `{input_dir}/{day}.example.txt` (part 2 prefers `{day}.example2.txt`).
/// Answer: `{input_dir}/{day}.answer{part}.txt`, compared without surrounding whitespace.
/// Returns an error if the result is not equal to the answer.
pub fn check_example<T: Display>(
    input_dir: &str,
    day: &str,
    part: u8,
    solve: impl FnOnce(BufReader<File>) -> anyhow::Result<T>,
) -> anyhow::Result<ExampleCheck> {
    let dir = Path::new(input_dir);
    let example2 = dir.join(format!("{day}.example2.txt"));
    let example = if part == 2 && example2.exists() {
        example2
    } else {
        dir.join(format!("{day}.example.txt"))
    };
    let Ok(file) = File::open(&example) else {
        println!("Example: none ({})", example.display());
        return Ok(ExampleCheck::NoExample);
    };
    let result = solve(BufReader::new(file))?.to_string();
    let answer_file = dir.join(format!("{day}.answer{part}.txt"));
    let Ok(answer) = std::fs::read_to_string(&answer_file) else {
        println!("Example = {result} (no {})", answer_file.display());
        return Ok(ExampleCheck::NoAnswer(result));
    };
    let answer = answer.trim();
    if result != answer {
        anyhow::bail!(
            "example for part {part}: got {result}, expected {answer} (from {})",
            answer_file.display()
        );
    }
    println!("Example = {result} (ok)");
    Ok(ExampleCheck::Match(result))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufRead;
    use std::path::{Path, PathBuf};

    fn dir(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("aoc_example_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (file, content) in files {
            std::fs::write(dir.join(file), content).unwrap();
        }
        dir
    }

    fn check(dir: &Path, day: &str, part: u8) -> anyhow::Result<ExampleCheck> {
        check_example(dir.to_str().unwrap(), day, part, |r| Ok(r.lines().count()))
    }

    #[test]
    fn matches_trimmed_answer() {
        let d = dir(
            "match",
            &[("01.example.txt", "a\nb\nc\n"), ("01.answer1.txt", "3\n")],
        );
        assert!(matches!(check(&d, "01", 1), Ok(ExampleCheck::Match(r)) if r == "3"));
    }

    #[test]
    fn mismatch_is_error() {
        let d = dir(
            "mismatch",
            &[("01.example.txt", "a\nb\nc\n"), ("01.answer1.txt", "4")],
        );
        let e = check(&d, "01", 1).unwrap_err().to_string();
        assert!(
            e.contains("got 3, expected 4") && e.contains("01.answer1.txt"),
            "{e}"
        );
    }

    #[test]
    fn no_example() {
        let d = dir("none", &[]);
        let result = check_example(d.to_str().unwrap(), "01", 1, |_| -> anyhow::Result<usize> {
            panic!("solver must not run without an example")
        });
        assert!(matches!(result, Ok(ExampleCheck::NoExample)));
    }

    #[test]
    fn no_answer() {
        let d = dir("noanswer", &[("01.example.txt", "a\nb\nc\n")]);
        assert!(matches!(check(&d, "01", 1), Ok(ExampleCheck::NoAnswer(r)) if r == "3"));
    }

    #[test]
    fn part2_prefers_example2() {
        let d = dir(
            "ex2",
            &[
                ("01.example.txt", "a\nb\nc\n"),
                ("01.example2.txt", "a\nb\n"),
                ("01.answer2.txt", "2"),
            ],
        );
        assert!(matches!(check(&d, "01", 2), Ok(ExampleCheck::Match(r)) if r == "2"));
    }

    #[test]
    fn part2_falls_back_to_example() {
        let d = dir(
            "ex2fallback",
            &[("01.example.txt", "a\nb\nc\n"), ("01.answer2.txt", "3")],
        );
        assert!(matches!(check(&d, "01", 2), Ok(ExampleCheck::Match(r)) if r == "3"));
    }
}
