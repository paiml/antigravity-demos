//! How a request reaches the API. The loop knows only the trait, so a test or a replay needs no
//! network.

use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};

pub const URL: &str = "https://generativelanguage.googleapis.com/v1beta/interactions";

pub trait Transport {
    /// Send one request. Gives the answer as it came.
    ///
    /// # Errors
    /// No answer, or one that says the request failed.
    fn send(&mut self, request: &Value) -> Result<String, String>;
}

/// The program `curl`. It reads the key and the request from standard input, so neither is in the
/// list of processes.
pub struct Curl {
    url: String,
    key: String,
}

/// curl drops a longer line of its settings and says nothing, so we stop before that.
const LONGEST: usize = 90_000;

impl Curl {
    /// # Errors
    /// A key that is empty or has a sign that no key has. The key is not in the message.
    pub fn new(url: &str, key: &str) -> Result<Self, String> {
        let known = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
        if key.is_empty() || !key.chars().all(known) {
            return Err("GEMINI_API_KEY is empty or not a key".to_string());
        }
        let (url, key) = (url.to_string(), key.to_string());
        Ok(Self { url, key })
    }

    /// The settings for curl. In quotes, only `\` and `"` have a meaning.
    fn settings(&self, request: &Value) -> Result<String, String> {
        let body = request.to_string().replace('\\', "\\\\");
        let body = body.replace('"', "\\\"");
        if body.len() > LONGEST {
            return Err("the request is too long".to_string());
        }
        let Self { url, key } = self;
        Ok(format!(
            "url = \"{url}\"\nheader = \"x-goog-api-key: {key}\"\n\
             header = \"Content-Type: application/json\"\ndata-raw = \"{body}\"\n\
             silent\nshow-error\nfail-with-body\nmax-time = 900\n"
        ))
    }
}

impl Transport for Curl {
    fn send(&mut self, request: &Value) -> Result<String, String> {
        let settings = self.settings(request)?;
        let mut curl = Command::new("curl");
        curl.args(["--disable", "--config", "-"]); // --disable: no settings of the user
        curl.stdin(Stdio::piped()).stdout(Stdio::piped());
        let done = curl.stderr(Stdio::piped()).spawn().and_then(|mut child| {
            let mut input = child.stdin.take().into_iter();
            input.try_for_each(|mut input| input.write_all(settings.as_bytes()))?;
            child.wait_with_output()
        });
        let done = done.map_err(|e| format!("curl: {e}"))?;
        let text = String::from_utf8_lossy(&done.stdout).into_owned();
        if done.status.success() {
            return Ok(text);
        }
        Err(format!("{}{text}", String::from_utf8_lossy(&done.stderr)))
    }
}
