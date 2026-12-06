#![allow(dead_code)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tempfile::TempDir;

pub struct Out {
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
}

/// The repository root: the parent of the `cli` crate directory.
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

pub struct Aoc {
    cmd: Command,
    stdin: Option<String>,
    // Keeps the temporary config and cache directories alive until `run` returns.
    _dirs: TempDir,
}

impl Aoc {
    pub fn new() -> Aoc {
        let dirs = TempDir::new().unwrap();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_aoc"));
        for k in [
            "AOC_SESSION",
            "AOC_USER_AGENT",
            "AOC_LEADERBOARDS",
            "AOC_BASE_URL",
            "AOC_ROOT",
            "RUST_LOG",
            "HTTP_PROXY",
            "HTTPS_PROXY",
            "ALL_PROXY",
            "NO_PROXY",
            "http_proxy",
            "https_proxy",
            "all_proxy",
            "no_proxy",
        ] {
            cmd.env_remove(k);
        }
        cmd.env("XDG_CONFIG_HOME", dirs.path().join("config"))
            .env("AOC_CACHE_DIR", dirs.path().join("cache"))
            .env("AOC_ENV_FILE", "/dev/null")
            .env("AOC_TODAY", "2026-12-01")
            // A dead local port: a test that forgets `.server()` never reaches the internet.
            .env("AOC_BASE_URL", "http://127.0.0.1:9");
        Aoc {
            cmd,
            stdin: None,
            _dirs: dirs,
        }
    }
    pub fn args(mut self, args: &[&str]) -> Aoc {
        self.cmd.args(args);
        self
    }
    pub fn env(mut self, k: &str, v: impl AsRef<std::ffi::OsStr>) -> Aoc {
        self.cmd.env(k, v);
        self
    }
    pub fn env_remove(mut self, k: &str) -> Aoc {
        self.cmd.env_remove(k);
        self
    }
    pub fn server(self, s: &Server) -> Aoc {
        self.env("AOC_BASE_URL", s.url())
    }
    pub fn stdin(mut self, text: &str) -> Aoc {
        self.stdin = Some(text.to_string());
        self
    }
    pub fn cwd(mut self, dir: &Path) -> Aoc {
        self.cmd.current_dir(dir);
        self
    }
    pub fn run(mut self) -> Out {
        let mut child = self
            .cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        if let Some(text) = self.stdin.take() {
            // The child may exit without reading its input.
            let _ = stdin.write_all(text.as_bytes());
        }
        drop(stdin);
        let o = child.wait_with_output().unwrap();
        Out {
            status: o.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
        }
    }
}

/// A temporary repository root with the files the helper copies from: `template.rs` and
/// the `y2025` crate shape. Runs with `AOC_ROOT` set to it.
pub struct Sandbox {
    dir: TempDir,
}

impl Sandbox {
    pub fn new() -> Sandbox {
        let s = Sandbox {
            dir: TempDir::new().unwrap(),
        };
        let root = repo_root();
        for rel in ["template.rs", "y2025/Cargo.toml", "y2025/src/lib.rs"] {
            let to = s.dir.path().join(rel);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::copy(root.join(rel), to).unwrap();
        }
        s
    }
    pub fn path(&self) -> &Path {
        self.dir.path()
    }
    pub fn file(&self, rel: &str) -> String {
        std::fs::read_to_string(self.dir.path().join(rel))
            .unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
    }
    pub fn write(&self, rel: &str, text: &str) {
        let p = self.dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    pub fn exists(&self, rel: &str) -> bool {
        self.dir.path().join(rel).exists()
    }
    pub fn aoc(&self) -> Aoc {
        Aoc::new().env("AOC_ROOT", self.dir.path())
    }
}

/// One request the test server received.
#[derive(Clone, Debug)]
pub struct Req {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Req {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// A local HTTP server for the tests: one thread, `Connection: close`. An unknown path
/// answers 404.
pub struct Server {
    port: u16,
    requests: std::sync::Arc<std::sync::Mutex<Vec<Req>>>,
}

fn read_request(stream: &mut std::net::TcpStream) -> Option<Req> {
    use std::io::{BufRead, BufReader, Read};
    let mut r = BufReader::new(stream);
    let mut line = String::new();
    r.read_line(&mut line).ok()?;
    let mut parts = line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();
    let mut headers = Vec::new();
    loop {
        let mut h = String::new();
        r.read_line(&mut h).ok()?;
        let h = h.trim_end();
        if h.is_empty() {
            break;
        }
        let (k, v) = h.split_once(':')?;
        headers.push((k.trim().to_string(), v.trim().to_string()));
    }
    let len = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.parse::<usize>().ok())
        .unwrap_or(0);
    let mut body = vec![0; len];
    r.read_exact(&mut body).ok()?;
    Some(Req {
        method,
        path,
        headers,
        body: String::from_utf8_lossy(&body).into_owned(),
    })
}

impl Server {
    pub fn start(routes: &[(&str, u16, &str)]) -> Server {
        let routes: Vec<(String, u16, String)> = routes
            .iter()
            .map(|(p, s, b)| (p.to_string(), *s, b.to_string()))
            .collect();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let requests = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let seen = requests.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                // A stuck client must not hang the server thread.
                let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));
                let Some(req) = read_request(&mut stream) else {
                    continue;
                };
                let (status, body) = routes
                    .iter()
                    .find(|(p, _, _)| *p == req.path)
                    .map(|(_, s, b)| (*s, b.clone()))
                    .unwrap_or((404, "not found".into()));
                seen.lock().unwrap().push(req);
                let reason = match status {
                    200 => "OK",
                    302 => "Found",
                    404 => "Not Found",
                    _ => "Status",
                };
                let location = if status == 302 {
                    "Location: /auth/login\r\n"
                } else {
                    ""
                };
                let resp = format!(
                    "HTTP/1.1 {status} {reason}\r\n{location}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(resp.as_bytes());
            }
        });
        Server { port, requests }
    }
    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }
    pub fn requests(&self) -> Vec<Req> {
        self.requests.lock().unwrap().clone()
    }
}
