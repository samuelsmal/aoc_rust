use crate::config::Config;
use anyhow::Result;
use std::time::Duration;

/// A failed request. It never contains the cookie.
#[derive(Debug)]
pub enum HttpError {
    /// The server answered with a status other than 2xx (a redirect counts).
    Status(u16),
    /// No answer: connection, timeout or a broken body.
    Transport(String),
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HttpError::Status(s) => write!(f, "HTTP status {s}"),
            HttpError::Transport(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for HttpError {}

pub struct Client {
    agent: ureq::Agent,
    base: String,
    cookie: String,
}

impl Client {
    /// A client for adventofcode.com (or `AOC_BASE_URL`). Needs the session.
    pub fn new(cfg: &Config) -> Result<Client> {
        let session = cfg.require_session()?;
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .max_redirects(0)
            .max_redirects_will_error(false)
            .http_status_as_error(false)
            .user_agent(cfg.user_agent.as_str())
            .timeout_global(Some(Duration::from_secs(30)))
            .build()
            .into();
        let base = match std::env::var("AOC_BASE_URL") {
            Ok(b) if !b.is_empty() => b.trim_end_matches('/').to_string(),
            _ => "https://adventofcode.com".to_string(),
        };
        Ok(Client {
            agent,
            base,
            cookie: format!("session={session}"),
        })
    }

    fn finish(
        resp: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    ) -> Result<Vec<u8>, HttpError> {
        let mut resp = resp.map_err(|e| HttpError::Transport(e.to_string()))?;
        let status = resp.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(HttpError::Status(status));
        }
        resp.body_mut()
            .read_to_vec()
            .map_err(|e| HttpError::Transport(e.to_string()))
    }

    /// GET `path` (starts with `/`); the whole body, only for a 2xx answer.
    pub fn get(&self, path: &str) -> Result<Vec<u8>, HttpError> {
        let url = format!("{}{path}", self.base);
        Self::finish(self.agent.get(&url).header("Cookie", &self.cookie).call())
    }

    // Used by `submit` (Task 5).
    #[allow(dead_code)]
    /// POST a form to `path`; the body as text, only for a 2xx answer.
    pub fn post_form(&self, path: &str, form: &[(&str, &str)]) -> Result<String, HttpError> {
        let url = format!("{}{path}", self.base);
        let bytes = Self::finish(
            self.agent
                .post(&url)
                .header("Cookie", &self.cookie)
                .send_form(form.iter().copied()),
        )?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}
