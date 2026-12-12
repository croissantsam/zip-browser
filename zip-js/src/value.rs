//! Values that cross the Rust/JavaScript boundary.
//!
//! Only primitives are converted. Objects stay inside the isolate; scripts
//! that return an object get [`JsValue::Other`].

use core::fmt;

/// A JavaScript value converted to Rust.
#[derive(Debug, Clone, PartialEq)]
pub enum JsValue {
    /// `undefined`.
    Undefined,
    /// `null`.
    Null,
    /// A boolean.
    Boolean(bool),
    /// A number.
    Number(f64),
    /// A string.
    String(String),
    /// An object, function, symbol or bigint. Not converted to Rust yet.
    Other,
}

impl JsValue {
    /// Returns the string when this is [`JsValue::String`].
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(text) => Some(text),
            _ => None,
        }
    }

    /// Returns the number when this is [`JsValue::Number`].
    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Number(number) => Some(*number),
            _ => None,
        }
    }
}

/// A script compilation or execution error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsError {
    message: String,
    line: Option<usize>,
}

impl JsError {
    /// Creates an error with no line number.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            line: None,
        }
    }

    /// Creates an error with a one-based source line.
    pub fn with_line(message: impl Into<String>, line: Option<usize>) -> Self {
        Self {
            message: message.into(),
            line,
        }
    }

    /// Returns the error message.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Returns the one-based source line, when V8 reports it.
    pub fn line(&self) -> Option<usize> {
        self.line
    }
}

impl fmt::Display for JsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(formatter, "{} (line {line})", self.message),
            None => formatter.write_str(&self.message),
        }
    }
}

impl std::error::Error for JsError {}
