//! W3C WebDriver error responses.

use serde_json::{Value, json};

/// An error in the WebDriver wire format.
///
/// The `error` field is the W3C error code, for example `invalid session id`.
#[derive(Debug)]
pub struct WebDriverError {
    /// HTTP status code to send.
    pub status: u16,
    /// W3C error code.
    pub error: &'static str,
    /// Human readable message.
    pub message: String,
}

impl WebDriverError {
    /// Creates an error with the given HTTP status and W3C code.
    pub fn new(status: u16, error: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            error,
            message: message.into(),
        }
    }

    /// A request with a malformed or missing value.
    pub fn invalid_argument(message: impl Into<String>) -> Self {
        Self::new(400, "invalid argument", message)
    }

    /// A session id that does not exist.
    pub fn invalid_session(id: &str) -> Self {
        Self::new(
            404,
            "invalid session id",
            format!("no active session with id '{id}'"),
        )
    }

    /// A window handle that does not exist.
    pub fn no_such_window(handle: &str) -> Self {
        Self::new(
            404,
            "no such window",
            format!("no window with handle '{handle}'"),
        )
    }

    /// A script that failed to compile or run.
    pub fn javascript_error(message: impl Into<String>) -> Self {
        Self::new(500, "javascript error", message)
    }

    /// A command that Zip does not implement.
    pub fn unknown_command(method: &str, path: &str) -> Self {
        Self::new(
            404,
            "unknown command",
            format!("{method} {path} is not a supported WebDriver command"),
        )
    }

    /// A session that could not be created.
    pub fn session_not_created(message: impl Into<String>) -> Self {
        Self::new(500, "session not created", message)
    }

    /// Builds the JSON response body.
    pub fn body(&self) -> Value {
        json!({
            "value": {
                "error": self.error,
                "message": self.message,
                "stacktrace": "",
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_has_the_wire_format() {
        let error = WebDriverError::invalid_session("abc");

        assert_eq!(error.status, 404);
        assert_eq!(error.body()["value"]["error"], "invalid session id");
        assert_eq!(error.body()["value"]["stacktrace"], "");
    }
}
