//! End-to-end WebDriver protocol tests over real HTTP connections.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;

use serde_json::{Value, json};
use zip_webdriver::RunningServer;

struct Response {
    status: u16,
    body: Value,
}

fn request(addr: std::net::SocketAddr, method: &str, path: &str, body: Option<&str>) -> Response {
    let mut stream = TcpStream::connect(addr).expect("connect");
    let body = body.unwrap_or("");
    write!(
        stream,
        "{method} {path} HTTP/1.1\r\nHost: zip\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .expect("write request");
    stream.flush().expect("flush");

    let mut reader = BufReader::new(stream);
    let mut status_line = String::new();
    reader.read_line(&mut status_line).expect("status line");
    let status = status_line
        .split_whitespace()
        .nth(1)
        .expect("status code")
        .parse()
        .expect("numeric status");

    let mut content_length = 0usize;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).expect("header");
        if line == "\r\n" || line == "\n" || line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                content_length = value.trim().parse().expect("content length");
            }
        }
    }

    let mut payload = vec![0; content_length];
    reader.read_exact(&mut payload).expect("body");
    let body = serde_json::from_slice(&payload).expect("json body");

    Response { status, body }
}

#[test]
fn status_reports_ready() {
    let server = RunningServer::start("127.0.0.1:0").expect("start");
    let response = request(server.local_addr(), "GET", "/status", None);

    assert_eq!(response.status, 200);
    assert_eq!(response.body["value"]["ready"], true);
}

#[test]
fn session_lifecycle_and_navigation() {
    let server = RunningServer::start("127.0.0.1:0").expect("start");
    let addr = server.local_addr();

    let created = request(
        addr,
        "POST",
        "/session",
        Some(r#"{"capabilities":{"alwaysMatch":{"browserName":"zip"}}}"#),
    );
    assert_eq!(created.status, 200);
    let session_id = created.body["value"]["sessionId"]
        .as_str()
        .expect("session id")
        .to_owned();
    assert_eq!(created.body["value"]["capabilities"]["browserName"], "zip");

    let session_path = format!("/session/{session_id}");
    assert_eq!(request(addr, "GET", &session_path, None).status, 200);
    assert_eq!(
        request(addr, "GET", &format!("{session_path}/url"), None).body["value"],
        "about:blank"
    );

    let navigate = request(
        addr,
        "POST",
        &format!("{session_path}/url"),
        Some(r#"{"url":"https://example.com/"}"#),
    );
    assert_eq!(navigate.status, 200);
    assert_eq!(navigate.body["value"], Value::Null);
    assert_eq!(
        request(addr, "GET", &format!("{session_path}/url"), None).body["value"],
        "https://example.com/"
    );

    let source = request(addr, "GET", &format!("{session_path}/source"), None);
    assert!(
        source.body["value"]
            .as_str()
            .expect("source")
            .contains("<html>")
    );

    let deleted = request(addr, "DELETE", &session_path, None);
    assert_eq!(deleted.status, 200);
    assert_eq!(
        request(addr, "GET", &format!("{session_path}/url"), None).status,
        404
    );
}

#[test]
fn unsupported_browser_is_refused() {
    let server = RunningServer::start("127.0.0.1:0").expect("start");
    let response = request(
        server.local_addr(),
        "POST",
        "/session",
        Some(r#"{"capabilities":{"alwaysMatch":{"browserName":"chrome"}}}"#),
    );

    assert_eq!(response.status, 500);
    assert_eq!(response.body["value"]["error"], "session not created");
}

#[test]
fn malformed_body_is_invalid_argument() {
    let server = RunningServer::start("127.0.0.1:0").expect("start");
    let addr = server.local_addr();
    let created = request(addr, "POST", "/session", Some("{}"));
    let session_id = created.body["value"]["sessionId"]
        .as_str()
        .expect("session id");

    let response = request(
        addr,
        "POST",
        &format!("/session/{session_id}/url"),
        Some("{"),
    );

    assert_eq!(response.status, 400);
    assert_eq!(response.body["value"]["error"], "invalid argument");
}

#[test]
fn unknown_command_is_reported() {
    let server = RunningServer::start("127.0.0.1:0").expect("start");
    let response = request(server.local_addr(), "GET", "/nope", None);

    assert_eq!(response.status, 404);
    assert_eq!(response.body["value"]["error"], "unknown command");
}

#[test]
fn window_commands_list_switch_and_close() {
    let server = RunningServer::start("127.0.0.1:0").expect("start");
    let addr = server.local_addr();
    let created = request(addr, "POST", "/session", Some("{}"));
    let session_id = created.body["value"]["sessionId"]
        .as_str()
        .expect("session id")
        .to_owned();
    let path = format!("/session/{session_id}");

    let first = request(addr, "GET", &format!("{path}/window"), None);
    assert_eq!(first.status, 200);
    let first_handle = first.body["value"].as_str().expect("handle").to_owned();

    let handles = request(addr, "GET", &format!("{path}/window/handles"), None);
    assert_eq!(handles.body["value"], json!([first_handle.clone()]));

    let opened = request(addr, "POST", &format!("{path}/window/new"), Some("{}"));
    assert_eq!(opened.status, 200);
    assert_eq!(opened.body["value"]["type"], "tab");
    let second_handle = opened.body["value"]["handle"]
        .as_str()
        .expect("handle")
        .to_owned();
    assert_ne!(first_handle, second_handle);
    assert_eq!(
        request(addr, "GET", &format!("{path}/window"), None).body["value"],
        second_handle
    );

    let switched = request(
        addr,
        "POST",
        &format!("{path}/window"),
        Some(&json!({ "handle": first_handle }).to_string()),
    );
    assert_eq!(switched.status, 200);
    assert_eq!(
        request(addr, "GET", &format!("{path}/window"), None).body["value"],
        first_handle
    );

    let bad = request(
        addr,
        "POST",
        &format!("{path}/window"),
        Some(r#"{"handle":"missing"}"#),
    );
    assert_eq!(bad.status, 404);
    assert_eq!(bad.body["value"]["error"], "no such window");

    let closed = request(addr, "DELETE", &format!("{path}/window"), None);
    assert_eq!(closed.status, 200);
    assert_eq!(closed.body["value"], json!([second_handle]));
    assert_eq!(
        request(addr, "GET", &format!("{path}/window"), None).body["value"],
        second_handle
    );

    let closed_last = request(addr, "DELETE", &format!("{path}/window"), None);
    assert_eq!(closed_last.body["value"], json!([]));
    assert_eq!(
        request(addr, "GET", &format!("{path}/window"), None).status,
        404
    );
}

#[test]
fn windows_keep_separate_pages() {
    let server = RunningServer::start("127.0.0.1:0").expect("start");
    let addr = server.local_addr();
    let created = request(addr, "POST", "/session", Some("{}"));
    let session_id = created.body["value"]["sessionId"]
        .as_str()
        .expect("session id")
        .to_owned();
    let path = format!("/session/{session_id}");
    let first_handle = request(addr, "GET", &format!("{path}/window"), None).body["value"]
        .as_str()
        .expect("handle")
        .to_owned();

    assert_eq!(
        request(
            addr,
            "POST",
            &format!("{path}/url"),
            Some(r#"{"url":"https://first.example/"}"#)
        )
        .status,
        200
    );

    request(addr, "POST", &format!("{path}/window/new"), Some("{}"));
    request(
        addr,
        "POST",
        &format!("{path}/url"),
        Some(r#"{"url":"https://second.example/"}"#),
    );
    assert_eq!(
        request(addr, "GET", &format!("{path}/url"), None).body["value"],
        "https://second.example/"
    );

    request(
        addr,
        "POST",
        &format!("{path}/window"),
        Some(&json!({ "handle": first_handle }).to_string()),
    );
    assert_eq!(
        request(addr, "GET", &format!("{path}/url"), None).body["value"],
        "https://first.example/"
    );
}

fn new_session(addr: std::net::SocketAddr) -> String {
    let created = request(addr, "POST", "/session", Some("{}"));
    created.body["value"]["sessionId"]
        .as_str()
        .expect("session id")
        .to_owned()
}

#[test]
fn actions_can_be_released() {
    let server = RunningServer::start("127.0.0.1:0").expect("start");
    let session_id = new_session(server.local_addr());
    let response = request(
        server.local_addr(),
        "DELETE",
        &format!("/session/{session_id}/actions"),
        None,
    );

    assert_eq!(response.status, 200);
    assert_eq!(response.body["value"], Value::Null);
}

#[test]
fn timeouts_can_be_set_and_read() {
    let server = RunningServer::start("127.0.0.1:0").expect("start");
    let session_id = new_session(server.local_addr());
    let path = format!("/session/{session_id}");

    let set = request(
        server.local_addr(),
        "POST",
        &format!("{path}/timeouts"),
        Some(r#"{"script":1000}"#),
    );
    assert_eq!(set.status, 200);

    let read = request(
        server.local_addr(),
        "GET",
        &format!("{path}/timeouts"),
        None,
    );
    assert_eq!(read.body["value"]["script"], 1000);
    assert_eq!(read.body["value"]["pageLoad"], 300000);
    assert_eq!(read.body["value"]["implicit"], 0);
}

#[test]
fn invalid_timeouts_are_rejected() {
    let server = RunningServer::start("127.0.0.1:0").expect("start");
    let session_id = new_session(server.local_addr());
    let response = request(
        server.local_addr(),
        "POST",
        &format!("/session/{session_id}/timeouts"),
        Some(r#"{"script":"slow"}"#),
    );

    assert_eq!(response.status, 400);
    assert_eq!(response.body["value"]["error"], "invalid argument");
}

#[test]
fn execute_sync_runs_a_script_with_arguments() {
    let server = RunningServer::start("127.0.0.1:0").expect("start");
    let session_id = new_session(server.local_addr());
    let response = request(
        server.local_addr(),
        "POST",
        &format!("/session/{session_id}/execute/sync"),
        Some(r#"{"script":"return arguments[0] + arguments[1];","args":[2,3]}"#),
    );

    assert_eq!(response.status, 200);
    assert_eq!(response.body["value"], 5);
}

#[test]
fn execute_sync_returns_objects_as_json() {
    let server = RunningServer::start("127.0.0.1:0").expect("start");
    let session_id = new_session(server.local_addr());
    let response = request(
        server.local_addr(),
        "POST",
        &format!("/session/{session_id}/execute/sync"),
        Some(r#"{"script":"return {a: [1, true, 'x']};"}"#),
    );

    assert_eq!(response.status, 200);
    assert_eq!(response.body["value"], json!({"a": [1, true, "x"]}));
}

#[test]
fn execute_sync_reports_a_javascript_error() {
    let server = RunningServer::start("127.0.0.1:0").expect("start");
    let session_id = new_session(server.local_addr());
    let response = request(
        server.local_addr(),
        "POST",
        &format!("/session/{session_id}/execute/sync"),
        Some(r#"{"script":"throw new Error('boom');"}"#),
    );

    assert_eq!(response.status, 500);
    assert_eq!(response.body["value"]["error"], "javascript error");
    assert!(
        response.body["value"]["message"]
            .as_str()
            .expect("message")
            .contains("boom")
    );
}

#[test]
fn execute_async_returns_the_callback_value() {
    let server = RunningServer::start("127.0.0.1:0").expect("start");
    let session_id = new_session(server.local_addr());
    let response = request(
        server.local_addr(),
        "POST",
        &format!("/session/{session_id}/execute/async"),
        Some(r#"{"script":"var done = arguments[arguments.length - 1]; done('ok');"}"#),
    );

    assert_eq!(response.status, 200);
    assert_eq!(response.body["value"], "ok");
}

#[test]
fn execute_async_without_a_callback_is_an_error() {
    let server = RunningServer::start("127.0.0.1:0").expect("start");
    let session_id = new_session(server.local_addr());
    let response = request(
        server.local_addr(),
        "POST",
        &format!("/session/{session_id}/execute/async"),
        Some(r#"{"script":"return 1;"}"#),
    );

    assert_eq!(response.status, 500);
    assert_eq!(response.body["value"]["error"], "javascript error");
}

#[test]
fn capabilities_match_the_json_shape() {
    let server = RunningServer::start("127.0.0.1:0").expect("start");
    let created = request(server.local_addr(), "POST", "/session", Some("{}"));

    assert_eq!(
        created.body["value"]["capabilities"],
        json!({
            "browserName": "zip",
            "browserVersion": env!("CARGO_PKG_VERSION"),
            "platformName": std::env::consts::OS,
        })
    );
}
