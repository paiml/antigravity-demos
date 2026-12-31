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
    let url = format!("http://{}/", server.local_addr().expect("address"));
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

#[test]
fn the_request_arrives_and_the_key_is_not_in_the_list_of_processes() {
    let (url, served) = serve("HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}");
    let request = json!({"input": "a \"word\", a \\ and\na new line, é, @file"});
    let answer = Curl::new(&url, KEY).expect("key").send(&request);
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
fn a_failed_request_is_an_error_with_what_the_server_said() {
    let (url, served) = serve("HTTP/1.1 400 Bad\r\nContent-Length: 7\r\n\r\nmade up");
    let fault = Curl::new(&url, KEY).expect("key").send(&json!({}));
    let fault = fault.expect_err("400");
    assert!(
        fault.contains("400") && fault.ends_with("made up"),
        "{fault}"
    );
    assert!(!fault.contains(KEY));
    served.join().expect("server");
}

#[test]
fn a_wrong_key_or_a_long_request_is_never_sent() {
    for key in ["", "a b", "a\"\nurl = \"b"] {
        let fault = Curl::new("http://127.0.0.1:1/", key).err();
        assert_eq!(
            fault.as_deref(),
            Some("GEMINI_API_KEY is empty or not a key")
        );
    }
    let long = json!({ "input": "x".repeat(90_000) });
    let fault = Curl::new("http://127.0.0.1:1/", KEY)
        .expect("key")
        .send(&long);
    assert_eq!(fault, Err("the request is too long".to_string()));
}
