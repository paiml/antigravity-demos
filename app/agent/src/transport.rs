//! How a request reaches the API. The loop knows only the trait, so a test or a replay needs no
//! network.

use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};

pub const URL: &str = "https://generativelanguage.googleapis.com/v1beta/interactions";

pub trait Transport {
    /// Can this request be sent? Nothing is sent here.
    ///
    /// # Errors
    /// It is too long.
    fn check(&self, _request: &Value) -> Result<(), String> {
        Ok(())
    }

    /// Send one request. Gives the answer as it came.
    ///
    /// # Errors
    /// No answer, or one that says the request failed.
    fn send(&mut self, request: &Value) -> Result<String, String>;
}

/// The program `curl`. It reads the key and the request from standard input, so neither is in the
/// list of processes.
pub struct Curl {
    /// `curl`, or in a test what stands in for it.
    pub program: String,
    url: String,
    key: String,
}

/// curl drops a line of its settings that is longer than 100 KiB and says nothing, so we stop
/// before that.
const LONGEST: usize = 90_000;

/// Letters, digits and the `more` signs. So nothing in it can end a line or a pair of quotes.
fn plain(text: &str, more: &str) -> bool {
    let known = |c: char| c.is_ascii_alphanumeric() || more.contains(c);
    !text.is_empty() && text.chars().all(known)
}

impl Curl {
    /// # Errors
    /// An address that is not https, or a key that is empty; or a sign in them that has no place
    /// there. The key is not in the message.
    pub fn new(url: &str, key: &str) -> Result<Self, String> {
        let rest = url.strip_prefix("https://").unwrap_or_default();
        if !plain(rest, "-_.:/") {
            return Err("the address is not a plain https address".to_string());
        }
        if !plain(key, "-_.") {
            return Err("GEMINI_API_KEY is empty or not a key".to_string());
        }
        let (url, key) = (url.to_string(), key.to_string());
        let program = "curl".to_string();
        Ok(Self { program, url, key })
    }

    /// The settings for curl. In quotes, `\` gives the sign behind it a meaning, as in `\n`, and `"`
    /// is the end. So each `\` of the request is doubled first, and then each `"` gets one.
    fn settings(&self, request: &Value) -> Result<String, String> {
        let body = request.to_string().replace('\\', "\\\\");
        let data = format!("data-raw = \"{}\"", body.replace('"', "\\\""));
        if data.len() > LONGEST {
            return Err("the request is too long".to_string());
        }
        let Self { url, key, .. } = self;
        Ok(format!(
            "url = \"{url}\"\nproto = \"=https\"\nheader = \"x-goog-api-key: {key}\"\n\
             header = \"Content-Type: application/json\"\n{data}\n\
             silent\nshow-error\nfail-with-body\nconnect-timeout = 30\nmax-time = 900\n"
        ))
    }

    /// Run curl to its end. When it stops before it has read all, its own message says why, so that
    /// one comes first. There is no second try: each call is paid, and the first one may have run.
    fn call(&self, settings: &str) -> Result<String, String> {
        let mut curl = Command::new(&self.program);
        curl.args(["--disable", "--config", "-"]); // --disable: no settings of the user
        curl.env_remove("GEMINI_API_KEY").stdin(Stdio::piped());
        curl.stdout(Stdio::piped()).stderr(Stdio::piped());
        let failed = |e: std::io::Error| format!("curl: {e}");
        let mut child = curl.spawn().map_err(failed)?;
        let input = child.stdin.as_mut();
        let written = input.map_or(Ok(()), |input| input.write_all(settings.as_bytes()));
        let done = child.wait_with_output().map_err(failed)?;
        let text = String::from_utf8_lossy(&done.stdout).into_owned();
        if done.status.success() {
            return written.map(|()| text).map_err(failed);
        }
        Err(format!("{}{text}", String::from_utf8_lossy(&done.stderr)))
    }
}

impl Transport for Curl {
    fn check(&self, request: &Value) -> Result<(), String> {
        self.settings(request).map(drop)
    }

    fn send(&mut self, request: &Value) -> Result<String, String> {
        let answer = self.call(&self.settings(request)?);
        answer.map_err(|fault| fault.replace(&self.key, "<key>"))
    }
}
