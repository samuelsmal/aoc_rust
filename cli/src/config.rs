use anyhow::{Result, bail};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// Parse the lines of an env file: `KEY=VALUE`, with CRLF line ends, an `export ` prefix,
/// quoted values and ` # comments`. Lines with a bad key are skipped.
pub fn parse_env(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim_end_matches('\r').trim_start();
        let line = line.strip_prefix("export ").unwrap_or(line);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let mut chars = key.chars();
        let key_ok = chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && chars.all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !key_ok {
            continue;
        }
        let value = match value.chars().next() {
            Some(q @ ('"' | '\'')) => {
                let rest = &value[1..];
                rest.split(q).next().unwrap_or(rest).to_string()
            }
            _ => {
                let cut = [" #", "\t#"]
                    .iter()
                    .filter_map(|p| value.find(p))
                    .min()
                    .unwrap_or(value.len());
                value[..cut].trim_end().to_string()
            }
        };
        out.push((key.to_string(), value));
    }
    out
}

/// `$XDG_CONFIG_HOME/aoc/config`, else `~/.config/aoc/config` (also on macOS).
pub fn global_path(xdg_config_home: Option<&str>, home: &Path) -> PathBuf {
    match xdg_config_home {
        Some(x) if !x.is_empty() => Path::new(x).join("aoc/config"),
        _ => home.join(".config/aoc/config"),
    }
}

pub struct Config {
    pub session: Option<String>,
    pub user_agent: String,
    pub leaderboards: Option<String>,
    pub global_path: PathBuf,
}

impl std::fmt::Debug for Config {
    // The cookie must never reach a log or an error message through `{:?}`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("session", &self.session.as_ref().map(|_| "<redacted>"))
            .field("user_agent", &self.user_agent)
            .field("leaderboards", &self.leaderboards)
            .field("global_path", &self.global_path)
            .finish()
    }
}

/// The value of `key` in the first of the layers that has it; in one file the first
/// occurrence wins.
fn lookup(layers: &[Vec<(String, String)>], key: &str) -> Option<String> {
    layers
        .iter()
        .find_map(|l| l.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()))
}

impl Config {
    fn from_get(get: impl Fn(&str) -> Option<String>, global_path: PathBuf) -> Config {
        Config {
            session: get("AOC_SESSION").filter(|s| !s.trim().is_empty()),
            user_agent: get("AOC_USER_AGENT")
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "aoc_rust cargo aoc".into()),
            leaderboards: get("AOC_LEADERBOARDS"),
            global_path,
        }
    }

    /// Precedence, first wins: process environment, `<root>/.env` (or `AOC_ENV_FILE`),
    /// the global file.
    pub fn load(root: &Path) -> Result<Config> {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        let global = global_path(std::env::var("XDG_CONFIG_HOME").ok().as_deref(), &home);
        let env_file = std::env::var_os("AOC_ENV_FILE")
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join(".env"));
        let mut layers: Vec<Vec<(String, String)>> = Vec::new();
        for path in [&env_file, &global] {
            if path.is_file() {
                let text = std::fs::read_to_string(path)
                    .map_err(|e| anyhow::anyhow!("cannot read {}: {e}", path.display()))?;
                layers.push(parse_env(&text));
            }
        }
        if let Ok(meta) = std::fs::metadata(&global)
            && meta.is_file()
            && meta.permissions().mode() & 0o077 != 0
        {
            let p = global.display();
            eprintln!("aoc: {p} is readable by other users; run chmod 600 {p}");
        }
        Ok(Config::from_get(
            |key| std::env::var(key).ok().or_else(|| lookup(&layers, key)),
            global,
        ))
    }

    pub fn require_session(&self) -> Result<&str> {
        match &self.session {
            Some(s) => Ok(s),
            None => bail!(
                "AOC_SESSION is missing (set it in {} or .env; it is the 'session' cookie of adventofcode.com)",
                self.global_path.display()
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    #[test]
    fn env_formats() {
        let v = parse_env(
            "export AOC_SESSION=\"abc\" # mine\r\n# c\r\nAOC_USER_AGENT=me   # x\nA='q r'\nBAD KEY=1\n\nAOC_LEADERBOARDS=1, 2\n",
        );
        assert_eq!(
            v,
            vec![
                ("AOC_SESSION".into(), "abc".into()),
                ("AOC_USER_AGENT".into(), "me".into()),
                ("A".into(), "q r".into()),
                ("AOC_LEADERBOARDS".into(), "1, 2".into())
            ]
        );
    }
    fn layer(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }
    #[test]
    fn first_occurrence_in_a_file_wins() {
        let layers = vec![layer(&[("A", "1"), ("A", "2")])];
        assert_eq!(lookup(&layers, "A").as_deref(), Some("1"));
    }
    #[test]
    fn earlier_layer_wins() {
        let layers = vec![layer(&[("A", "1")]), layer(&[("A", "2"), ("B", "3")])];
        assert_eq!(lookup(&layers, "A").as_deref(), Some("1"));
        assert_eq!(lookup(&layers, "B").as_deref(), Some("3"));
    }
    #[test]
    fn debug_redacts_session() {
        let c = Config::from_get(
            |k| (k == "AOC_SESSION").then(|| "s3cret".to_string()),
            PathBuf::from("/g"),
        );
        let d = format!("{c:?}");
        assert!(d.contains("Some(\"<redacted>\")"), "{d}");
        assert!(!d.contains("s3cret"));
        let none = Config::from_get(|_| None, PathBuf::from("/g"));
        assert!(format!("{none:?}").contains("session: None"));
    }
    #[test]
    fn empty_user_agent_uses_default() {
        let c = Config::from_get(
            |k| (k == "AOC_USER_AGENT").then(String::new),
            PathBuf::from("/g"),
        );
        assert_eq!(c.user_agent, "aoc_rust cargo aoc");
        let c = Config::from_get(
            |k| (k == "AOC_USER_AGENT").then(|| "me".to_string()),
            PathBuf::from("/g"),
        );
        assert_eq!(c.user_agent, "me");
    }
    #[test]
    fn global_path_xdg() {
        assert_eq!(
            global_path(Some("/x"), Path::new("/h")),
            PathBuf::from("/x/aoc/config")
        );
    }
    #[test]
    fn global_path_home() {
        assert_eq!(
            global_path(None, Path::new("/h")),
            PathBuf::from("/h/.config/aoc/config")
        );
    }
    #[test]
    fn global_path_empty_xdg_is_unset() {
        assert_eq!(
            global_path(Some(""), Path::new("/h")),
            PathBuf::from("/h/.config/aoc/config")
        );
    }
}
