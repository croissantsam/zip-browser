//! WebDriver command routing and session state.

use serde_json::{Value, json};

use crate::Session;
use crate::WebDriver;
use crate::error::WebDriverError;
use crate::http::{Method, Request};
use crate::script;

/// Capabilities that every Zip session reports.
fn capabilities() -> Value {
    json!({
        "browserName": "zip",
        "browserVersion": env!("CARGO_PKG_VERSION"),
        "platformName": std::env::consts::OS,
    })
}

fn parse_body(body: &[u8]) -> Result<Value, WebDriverError> {
    serde_json::from_slice(body)
        .map_err(|error| WebDriverError::invalid_argument(error.to_string()))
}

impl WebDriver {
    /// Routes one request to a command.
    pub(crate) fn route(&mut self, request: &Request) -> Result<Value, WebDriverError> {
        let segments: Vec<&str> = request
            .path
            .split('/')
            .filter(|segment| !segment.is_empty())
            .collect();
        let segments = segments.as_slice();

        match (request.method, segments) {
            (Method::Get, ["status"]) => Ok(json!({
                "value": {
                    "ready": true,
                    "message": "Zip WebDriver is ready",
                }
            })),
            (Method::Post, ["session"]) => self.create_session(&request.body),
            (Method::Get, ["session", id]) => self.session_info(id),
            (Method::Delete, ["session", id]) => self.delete_session(id),
            (Method::Post, ["session", id, "url"]) => self.navigate(id, &request.body),
            (Method::Get, ["session", id, "url"]) => self.current_url(id),
            (Method::Get, ["session", id, "title"]) => self.title(id),
            (Method::Get, ["session", id, "source"]) => self.source(id),
            (Method::Get, ["session", id, "window"]) => self.current_window(id),
            (Method::Get, ["session", id, "window", "handles"]) => self.window_handles(id),
            (Method::Post, ["session", id, "window"]) => self.switch_window(id, &request.body),
            (Method::Post, ["session", id, "window", "new"]) => self.new_window(id),
            (Method::Delete, ["session", id, "window"]) => self.close_window(id),
            (Method::Delete, ["session", id, "actions"]) => self.release_actions(id),
            (Method::Post, ["session", id, "timeouts"]) => self.set_timeouts(id, &request.body),
            (Method::Get, ["session", id, "timeouts"]) => self.get_timeouts(id),
            (Method::Post, ["session", id, "execute", "sync"]) => {
                self.execute(id, &request.body, false)
            }
            (Method::Post, ["session", id, "execute", "async"]) => {
                self.execute(id, &request.body, true)
            }
            (method, _) => Err(WebDriverError::unknown_command(
                method_name(method),
                &request.path,
            )),
        }
    }

    fn create_session(&mut self, body: &[u8]) -> Result<Value, WebDriverError> {
        if !body.is_empty() {
            let request = parse_body(body)?;
            let requested = request
                .pointer("/capabilities/alwaysMatch/browserName")
                .and_then(Value::as_str);
            if let Some(name) = requested {
                if name != "zip" {
                    return Err(WebDriverError::session_not_created(format!(
                        "browserName '{name}' is not supported"
                    )));
                }
            }
        }

        self.next_session += 1;
        self.next_window += 1;
        let session_id = format!("{:016x}", self.next_session);
        let handle = format!("window-{:016x}", self.next_window);
        let page = self.engine.open_page();
        self.sessions
            .insert(session_id.clone(), Session::new(handle, page));

        Ok(json!({
            "value": {
                "sessionId": session_id,
                "capabilities": capabilities(),
            }
        }))
    }

    fn session_info(&self, id: &str) -> Result<Value, WebDriverError> {
        self.session(id)?;
        Ok(json!({ "value": capabilities() }))
    }

    fn delete_session(&mut self, id: &str) -> Result<Value, WebDriverError> {
        match self.sessions.remove(id) {
            Some(_) => Ok(json!({ "value": null })),
            None => Err(WebDriverError::invalid_session(id)),
        }
    }

    fn navigate(&mut self, id: &str, body: &[u8]) -> Result<Value, WebDriverError> {
        let request = parse_body(body)?;
        let url = request
            .get("url")
            .and_then(Value::as_str)
            .ok_or_else(|| WebDriverError::invalid_argument("missing string value for 'url'"))?;

        self.session_mut(id)?.current_page_mut()?.navigate(url);
        Ok(json!({ "value": null }))
    }

    fn current_url(&self, id: &str) -> Result<Value, WebDriverError> {
        Ok(json!({ "value": self.session(id)?.current_page()?.url() }))
    }

    fn title(&self, id: &str) -> Result<Value, WebDriverError> {
        Ok(json!({ "value": self.session(id)?.current_page()?.title() }))
    }

    fn source(&self, id: &str) -> Result<Value, WebDriverError> {
        Ok(json!({ "value": self.session(id)?.current_page()?.source() }))
    }

    fn release_actions(&self, id: &str) -> Result<Value, WebDriverError> {
        self.session(id)?;
        Ok(json!({ "value": null }))
    }

    fn set_timeouts(&mut self, id: &str, body: &[u8]) -> Result<Value, WebDriverError> {
        let request = parse_body(body)?;
        let session = self.session_mut(id)?;
        if let Some(value) = timeout_value(&request, "script")? {
            session.timeouts.script = value;
        }
        if let Some(value) = timeout_value(&request, "pageLoad")? {
            session.timeouts.page_load = value;
        }
        if let Some(value) = timeout_value(&request, "implicit")? {
            session.timeouts.implicit = value;
        }
        Ok(json!({ "value": null }))
    }

    fn get_timeouts(&self, id: &str) -> Result<Value, WebDriverError> {
        let timeouts = self.session(id)?.timeouts;
        Ok(json!({
            "value": {
                "script": timeouts.script,
                "pageLoad": timeouts.page_load,
                "implicit": timeouts.implicit,
            }
        }))
    }

    fn execute(
        &mut self,
        id: &str,
        body: &[u8],
        asynchronous: bool,
    ) -> Result<Value, WebDriverError> {
        let request = parse_body(body)?;
        let source = request
            .get("script")
            .and_then(Value::as_str)
            .ok_or_else(|| WebDriverError::invalid_argument("missing string value for 'script'"))?;
        let args = match request.get("args") {
            Some(Value::Array(args)) => args.clone(),
            Some(_) => return Err(WebDriverError::invalid_argument("'args' must be an array")),
            None => Vec::new(),
        };

        let code = if asynchronous {
            script::async_source(source, &args)?
        } else {
            script::sync_source(source, &args)?
        };
        let value = self
            .session_mut(id)?
            .current_page_mut()?
            .execute_script(&code)
            .map_err(|error| WebDriverError::javascript_error(error.to_string()))?;

        Ok(json!({ "value": script::result_to_json(value)? }))
    }

    fn current_window(&self, id: &str) -> Result<Value, WebDriverError> {
        Ok(json!({ "value": self.session(id)?.current_handle()? }))
    }

    fn window_handles(&self, id: &str) -> Result<Value, WebDriverError> {
        let handles: Vec<&str> = self.session(id)?.handles().collect();
        Ok(json!({ "value": handles }))
    }

    fn switch_window(&mut self, id: &str, body: &[u8]) -> Result<Value, WebDriverError> {
        let request = parse_body(body)?;
        let handle = request
            .get("handle")
            .and_then(Value::as_str)
            .ok_or_else(|| WebDriverError::invalid_argument("missing string value for 'handle'"))?;

        if !self.session_mut(id)?.switch(handle) {
            return Err(WebDriverError::no_such_window(handle));
        }
        Ok(json!({ "value": null }))
    }

    fn new_window(&mut self, id: &str) -> Result<Value, WebDriverError> {
        self.next_window += 1;
        let handle = format!("window-{:016x}", self.next_window);
        let page = self.engine.open_page();
        self.session_mut(id)?.open(handle.clone(), page);

        Ok(json!({
            "value": {
                "handle": handle,
                "type": "tab",
            }
        }))
    }

    fn close_window(&mut self, id: &str) -> Result<Value, WebDriverError> {
        let (remaining, empty) = {
            let session = self.session_mut(id)?;
            let remaining = session.close_current();
            let empty = session.is_empty();
            (remaining, empty)
        };
        if empty {
            self.sessions.remove(id);
        }
        Ok(json!({ "value": remaining }))
    }

    fn session(&self, id: &str) -> Result<&Session, WebDriverError> {
        self.sessions
            .get(id)
            .ok_or_else(|| WebDriverError::invalid_session(id))
    }

    fn session_mut(&mut self, id: &str) -> Result<&mut Session, WebDriverError> {
        self.sessions
            .get_mut(id)
            .ok_or_else(|| WebDriverError::invalid_session(id))
    }
}

/// Reads one timeout from a request body.
fn timeout_value(request: &Value, name: &str) -> Result<Option<u64>, WebDriverError> {
    match request.get(name) {
        None => Ok(None),
        Some(value) => value.as_u64().map(Some).ok_or_else(|| {
            WebDriverError::invalid_argument(format!("'{name}' must be a non-negative integer"))
        }),
    }
}

/// Returns the HTTP method name for error messages.
fn method_name(method: Method) -> &'static str {
    match method {
        Method::Get => "GET",
        Method::Post => "POST",
        Method::Delete => "DELETE",
        Method::Other => "OTHER",
    }
}
