//! Check a part's result against the accepted answer in `input/`.

use std::fmt::Display;
use std::path::Path;

/// The result of a successful solution check.
#[derive(Debug, PartialEq, Eq)]
pub enum SolutionCheck {
    /// There is no solution file, so the result was not checked.
    NoSolution,
    /// The result is equal to the solution file.
    Match,
}

/// Compare the result of `part` with the accepted answer.
///
/// Solution: `{input_dir}/{day}.solution{part}.txt`, compared without surrounding whitespace.
/// Returns an error if the result is not equal to the solution.
pub fn check_solution<T: Display>(
    input_dir: &str,
    day: &str,
    part: u8,
    result: &T,
) -> anyhow::Result<SolutionCheck> {
    let file = Path::new(input_dir).join(format!("{day}.solution{part}.txt"));
    let Ok(solution) = std::fs::read_to_string(&file) else {
        println!("Solution = none (no {})", file.display());
        return Ok(SolutionCheck::NoSolution);
    };
    let (result, solution) = (result.to_string(), solution.trim());
    if result != solution {
        anyhow::bail!(
            "part {part}: got {result}, expected {solution} (from {})",
            file.display()
        );
    }
    println!("Solution = {result} (ok)");
    Ok(SolutionCheck::Match)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn dir(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("aoc_solution_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (file, content) in files {
            std::fs::write(dir.join(file), content).unwrap();
        }
        dir
    }

    #[test]
    fn matches_trimmed_solution() {
        let d = dir("match", &[("01.solution2.txt", "28,53\n")]);
        let check = check_solution(d.to_str().unwrap(), "01", 2, &"28,53");
        assert_eq!(check.unwrap(), SolutionCheck::Match);
    }

    #[test]
    fn mismatch_is_error() {
        let d = dir("mismatch", &[("01.solution1.txt", "4")]);
        let e = check_solution(d.to_str().unwrap(), "01", 1, &3)
            .unwrap_err()
            .to_string();
        assert!(
            e.contains("got 3, expected 4") && e.contains("01.solution1.txt"),
            "{e}"
        );
    }

    #[test]
    fn no_solution() {
        let d = dir("none", &[]);
        let check = check_solution(d.to_str().unwrap(), "01", 1, &3);
        assert_eq!(check.unwrap(), SolutionCheck::NoSolution);
    }
}
