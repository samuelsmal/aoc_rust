mod common;
use common::repo_root;
use std::process::Command;

/// `git check-ignore -q` exits 0 when the path is ignored.
fn ignored(path: &str) -> bool {
    Command::new("git")
        .args(["check-ignore", "-q", path])
        .current_dir(repo_root())
        .status()
        .unwrap()
        .success()
}

#[test]
fn part_file_ignored_by_git() {
    assert!(ignored("y2099/input/01.txt.part"));
}

#[test]
fn leaderboard_cache_ignored_by_git() {
    assert!(ignored(".cache/leaderboard/2026-1.json"));
}

#[test]
fn agent_files_ignored_by_git() {
    for f in [
        "docs/superpowers/plans/x.md",
        "docs/superpowers/specs/x.md",
        ".superpowers/x",
        ".claude/x",
        "CLAUDE.md",
        "AGENTS.md",
        ".cursor/x",
        ".codex/x",
        ".aider.conf.yml",
        ".gemini/x",
        "GEMINI.md",
    ] {
        assert!(ignored(f), "{f} is not ignored");
    }
}
