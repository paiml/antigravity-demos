//! The real curl against a small server in this test. No network, and a key that is made up.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::process::Command;
use std::thread::{self, JoinHandle};
use workout_agent::transport::{Curl, Transport};

const KEY: &str = "made-up_key.1";

/// Serve one request with `answer`. Gives the address, and later what came: the head, the body, and
/// the list of processes at that moment.
fn serve(answer: &'static str) -> (String, JoinHandle<(String, Value, String)>) {
    let server = TcpListener::bind("127.0.0.1:0").expect("server");
    let url = format!("https://{}/", server.local_addr().expect("address"));
    let served = thread::spawn(move || {
        let (mut stream, _) = server.accept().expect("a request");
        let mut reader = BufReader::new(stream.try_clone().expect("stream"));
        let mut head = String::new();
        while !head.ends_with("\r\n\r\n") {
            reader.read_line(&mut head).expect("head");
        }
        let long = head.split_once("Content-Length: ").expect("length").1;
        let long = long
            .lines()
            .next()
            .expect("number")
            .parse()
            .expect("number");
        let mut body = vec![0; long];
        reader.read_exact(&mut body).expect("body");
        let list = Command::new("ps").args(["-ww", "-eo", "args"]).output();
        let list = String::from_utf8_lossy(&list.expect("ps").stdout).into_owned();
        stream.write_all(answer.as_bytes()).expect("answer");
        (head, serde_json::from_slice(&body).expect("json"), list)
    });
    (url, served)
}

/// The client with another program in the place of `curl`.
fn client(url: &str, program: &str) -> Curl {
    let mut curl = Curl::new(url, KEY).expect("client");
    curl.program = program.to_string();
    curl
}

const OVER_HTTP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/over-http/curl");

#[test]
fn the_request_arrives_and_the_key_is_not_in_the_list_of_processes() {
    let (url, served) = serve("HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}");
    let request = json!({"input": "a \"word\", a \\ and \\n and\na new line, é, @file"});
    let answer = client(&url, OVER_HTTP).send(&request);
    assert_eq!(answer.as_deref(), Ok("{}"));
    let (head, body, list) = served.join().expect("server");
    assert_eq!(body, request);
    assert!(head.starts_with("POST / HTTP/1.1\r\n"), "{head}");
    assert!(head.contains(&format!("x-goog-api-key: {KEY}\r\n")));
    assert!(head.contains("Content-Type: application/json\r\n"));
    assert!(list.contains("curl --disable --config -"), "{list}");
    assert!(!list.contains(KEY));
}

#[test]
fn a_failed_request_is_an_error_without_the_key() {
    let said = "HTTP/1.1 400 Bad\r\nContent-Length: 21\r\n\r\nmade-up_key.1 made up";
    let (url, served) = serve(said);
    let fault = client(&url, OVER_HTTP).send(&json!({}));
    let fault = fault.expect_err("400");
    assert!(
        fault.contains("400") && fault.ends_with("<key> made up"),
        "{fault}"
    );
    assert!(!fault.contains(KEY));
    served.join().expect("server");
}

/// `ls` does not know our words, and `true` says nothing: both stop before they have read a request
/// that is longer than a pipe holds.
#[test]
fn a_curl_that_stops_early_is_an_error_with_its_own_message() {
    let long = json!({ "input": "x".repeat(80_000) });
    let fault = |program| client("https://127.0.0.1:1/", program).send(&long);
    let said = fault("ls").expect_err("ls");
    assert!(said.contains("--disable"), "{said}");
    let said = fault("true").expect_err("true");
    assert!(said.starts_with("curl: Broken pipe"), "{said}");
    let said = fault("no-such-program").expect_err("nothing");
    assert!(said.starts_with("curl: No such file"), "{said}");
}

#[test]
fn a_wrong_address_or_a_wrong_key_makes_no_client() {
    for url in [
        "http://127.0.0.1/",
        "https://",
        "file:///etc/hosts",
        "https://a/\"b",
        "https://a/\nverbose",
        "https://a/\\",
    ] {
        let fault = Curl::new(url, KEY).err();
        let said = "the address is not a plain https address";
        assert_eq!(fault.as_deref(), Some(said), "{url}");
    }
    for key in ["", "a b", "a\"\nurl = \"b"] {
        let fault = Curl::new("https://127.0.0.1:1/", key).err();
        let said = "GEMINI_API_KEY is empty or not a key";
        assert_eq!(fault.as_deref(), Some(said), "{key}");
    }
}

/// The line in the settings has 29 signs more than this text.
#[test]
fn the_longest_request_arrives_whole_and_a_longer_one_is_not_sent() {
    let (url, served) = serve("HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}");
    let request = |long| json!({ "input": "x".repeat(long) });
    let mut client = client(&url, OVER_HTTP);
    assert!(client.send(&request(90_000 - 29)).is_ok());
    assert_eq!(served.join().expect("server").1, request(90_000 - 29));
    let fault = client.send(&request(90_000 - 28));
    assert_eq!(fault, Err("the request is too long".to_string()));
}
