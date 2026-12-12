//! Minimal HTTP/1.1 framing for the WebDriver wire protocol.
//!
//! wptrunner sends one request per connection, so the server closes every
//! connection after its response. Only `Content-Length` bodies are accepted.

use std::io::{self, BufRead, Write};

use serde_json::Value;

/// Upper bound for the request line and headers (32 KiB).
const MAX_HEADER_BYTES: usize = 32 * 1024;

/// Upper bound for a request body (8 MiB).
///
/// WebDriver bodies are small. The limit keeps a broken client from growing
/// server memory without bound.
const MAX_BODY_BYTES: usize = 8 * 1024 * 1024;

/// HTTP method of a WebDriver request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Delete,
    /// Any other method. It routes to `unknown command`.
    Other,
}

impl Method {
    /// Parses an HTTP method token.
    pub fn parse(token: &str) -> Self {
        match token {
            "GET" => Self::Get,
            "POST" => Self::Post,
            "DELETE" => Self::Delete,
            _ => Self::Other,
        }
    }
}

/// A parsed WebDriver request.
#[derive(Debug)]
pub struct Request {
    /// HTTP method.
    pub method: Method,
    /// Path, without the query string.
    pub path: String,
    /// Request body bytes.
    pub body: Vec<u8>,
}

/// Reads one request from `reader`.
///
/// Returns `Ok(None)` when the client closed the connection without sending a
/// request.
pub fn read_request(reader: &mut impl BufRead) -> io::Result<Option<Request>> {
    let mut line = String::new();
    if reader.read_line(&mut line)? == 0 {
        return Ok(None);
    }

    let mut parts = line.split_whitespace();
    let method = parts
        .next()
        .ok_or_else(|| invalid_data("missing request method"))?;
    let target = parts
        .next()
        .ok_or_else(|| invalid_data("missing request target"))?;
    let method = Method::parse(method);
    let path = target.split('?').next().unwrap_or("").to_owned();

    let mut header_bytes = line.len();
    let mut content_length = 0usize;
    loop {
        line.clear();
        let read = reader.read_line(&mut line)?;
        if read == 0 {
            return Err(invalid_data("connection closed inside headers"));
        }
        header_bytes += read;
        if header_bytes > MAX_HEADER_BYTES {
            return Err(invalid_data("request headers are too large"));
        }
        if line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                content_length = value
                    .trim()
                    .parse()
                    .map_err(|_| invalid_data("invalid Content-Length"))?;
            }
        }
    }

    if content_length > MAX_BODY_BYTES {
        return Err(invalid_data("request body is too large"));
    }
    let mut body = vec![0; content_length];
    reader.read_exact(&mut body)?;

    Ok(Some(Request { method, path, body }))
}

/// Writes a JSON response and closes the connection.
pub fn write_response(stream: &mut impl Write, status: u16, body: &Value) -> io::Result<()> {
    let payload = body.to_string();
    write!(
        stream,
        "HTTP/1.1 {status} {}\r\n\
         Content-Type: application/json; charset=utf-8\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\r\n",
        reason(status),
        payload.len()
    )?;
    stream.write_all(payload.as_bytes())?;
    stream.flush()
}

/// Returns the standard reason phrase for `status`.
pub fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        500 => "Internal Server Error",
        _ => "Unknown",
    }
}

fn invalid_data(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_request_with_a_body() {
        let raw = b"POST /session/abc/url HTTP/1.1\r\nContent-Length: 2\r\n\r\n{}";
        let mut reader = io::BufReader::new(&raw[..]);
        let request = read_request(&mut reader).expect("request");
        let request = request.expect("not empty");

        assert_eq!(request.method, Method::Post);
        assert_eq!(request.path, "/session/abc/url");
        assert_eq!(request.body, b"{}");
    }

    #[test]
    fn query_string_is_not_part_of_the_path() {
        let raw = b"GET /status?x=1 HTTP/1.1\r\n\r\n";
        let mut reader = io::BufReader::new(&raw[..]);
        let request = read_request(&mut reader).expect("request").expect("some");

        assert_eq!(request.path, "/status");
    }

    #[test]
    fn accepts_lf_line_endings() {
        let raw = b"GET /status HTTP/1.1\nContent-Length: 0\n\n";
        let mut reader = io::BufReader::new(&raw[..]);
        let request = read_request(&mut reader).expect("request").expect("some");

        assert_eq!(request.method, Method::Get);
    }

    #[test]
    fn eof_before_a_request_is_not_an_error() {
        let empty: &[u8] = b"";
        let mut reader = io::BufReader::new(empty);

        assert!(read_request(&mut reader).expect("read").is_none());
    }

    #[test]
    fn oversized_body_is_rejected() {
        let raw = format!(
            "POST /session HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            MAX_BODY_BYTES + 1
        );
        let mut reader = io::BufReader::new(raw.as_bytes());

        assert!(read_request(&mut reader).is_err());
    }
}
