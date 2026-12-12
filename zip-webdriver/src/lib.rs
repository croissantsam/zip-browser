//! W3C WebDriver server for Zip.
//!
//! The server speaks the WebDriver wire protocol over HTTP/1.1 for wptrunner.
//! One connection is handled at a time, on one thread: the tests are serial,
//! so extra threads would only add synchronization.
//!
//! The server does not implement browser behavior. It translates commands to
//! [`zip_engine::Page`] calls. One WebDriver window is one engine page.

mod error;
mod http;
mod routes;
mod script;

pub use error::WebDriverError;

use std::collections::HashMap;
use std::io::{self, BufReader};
use std::net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use zip_engine::{Engine, Page};

/// Read timeout for one client connection.
const READ_TIMEOUT: Duration = Duration::from_secs(10);

/// One window of a session.
struct Window {
    handle: String,
    page: Page,
}

/// One WebDriver session and its windows.
///
/// A session always has at least one window while it exists.
struct Session {
    windows: Vec<Window>,
    current: usize,
    timeouts: Timeouts,
}

/// Session timeouts in milliseconds.
#[derive(Clone, Copy)]
struct Timeouts {
    script: u64,
    page_load: u64,
    implicit: u64,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            script: 30_000,
            page_load: 300_000,
            implicit: 0,
        }
    }
}

impl Session {
    fn new(handle: String, page: Page) -> Self {
        Self {
            windows: vec![Window { handle, page }],
            current: 0,
            timeouts: Timeouts::default(),
        }
    }

    fn current_page(&self) -> Result<&Page, WebDriverError> {
        self.windows
            .get(self.current)
            .map(|window| &window.page)
            .ok_or_else(no_current_window)
    }

    fn current_page_mut(&mut self) -> Result<&mut Page, WebDriverError> {
        self.windows
            .get_mut(self.current)
            .map(|window| &mut window.page)
            .ok_or_else(no_current_window)
    }

    fn current_handle(&self) -> Result<&str, WebDriverError> {
        self.windows
            .get(self.current)
            .map(|window| window.handle.as_str())
            .ok_or_else(no_current_window)
    }

    fn handles(&self) -> impl Iterator<Item = &str> {
        self.windows.iter().map(|window| window.handle.as_str())
    }

    /// Makes `handle` the current window. Returns `false` when it is unknown.
    fn switch(&mut self, handle: &str) -> bool {
        match self
            .windows
            .iter()
            .position(|window| window.handle == handle)
        {
            Some(index) => {
                self.current = index;
                true
            }
            None => false,
        }
    }

    /// Adds a window and makes it current.
    fn open(&mut self, handle: String, page: Page) {
        self.windows.push(Window { handle, page });
        self.current = self.windows.len() - 1;
    }

    /// Closes the current window and returns the remaining handles.
    fn close_current(&mut self) -> Vec<String> {
        if self.windows.is_empty() {
            return Vec::new();
        }
        let index = self.current.min(self.windows.len() - 1);
        self.windows.remove(index);
        if self.windows.is_empty() {
            self.current = 0;
        } else {
            self.current = index.min(self.windows.len() - 1);
        }
        self.handles().map(String::from).collect()
    }

    fn is_empty(&self) -> bool {
        self.windows.is_empty()
    }
}

fn no_current_window() -> WebDriverError {
    WebDriverError::new(500, "unknown error", "session has no current window")
}

/// A bound WebDriver server that has not started accepting yet.
pub struct WebDriver {
    listener: TcpListener,
    engine: Engine,
    sessions: HashMap<String, Session>,
    next_session: u64,
    next_window: u64,
}

impl WebDriver {
    /// Binds the server to `addr` without accepting connections.
    pub fn bind(addr: impl ToSocketAddrs) -> io::Result<Self> {
        let listener = TcpListener::bind(addr)?;
        Ok(Self::with_listener(listener))
    }

    /// Builds the server around an already bound listener.
    fn with_listener(listener: TcpListener) -> Self {
        Self {
            listener,
            engine: Engine::new(),
            sessions: HashMap::new(),
            next_session: 0,
            next_window: 0,
        }
    }

    /// Returns the address the server is bound to.
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Accepts connections until `shutdown` is set.
    pub fn serve(mut self, shutdown: Arc<AtomicBool>) -> io::Result<()> {
        while !shutdown.load(Ordering::Relaxed) {
            match self.listener.accept() {
                Ok((stream, _)) => self.handle_connection(&stream),
                Err(error) if shutdown.load(Ordering::Relaxed) => {
                    let _ = error;
                    break;
                }
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    fn handle_connection(&mut self, stream: &TcpStream) {
        let _ = stream.set_read_timeout(Some(READ_TIMEOUT));

        let request = {
            let mut reader = BufReader::new(stream);
            http::read_request(&mut reader)
        };

        let (status, body) = match request {
            Ok(Some(request)) => match self.route(&request) {
                Ok(value) => (200, value),
                Err(error) => (error.status, error.body()),
            },
            Ok(None) => return,
            Err(error) => {
                let error = WebDriverError::invalid_argument(error.to_string());
                (error.status, error.body())
            }
        };

        let mut stream = stream;
        let _ = http::write_response(&mut stream, status, &body);
    }
}

/// A running WebDriver server.
///
/// The server runs on its own thread. Dropping the handle stops it.
pub struct RunningServer {
    addr: SocketAddr,
    shutdown: Arc<AtomicBool>,
    handle: Option<JoinHandle<io::Result<()>>>,
}

impl RunningServer {
    /// Binds `addr` and starts serving on a background thread.
    ///
    /// The engine and its pages stay on the server thread. A page owns a
    /// JavaScript runtime, which is not `Send`.
    pub fn start(addr: impl ToSocketAddrs) -> io::Result<Self> {
        let listener = TcpListener::bind(addr)?;
        let addr = listener.local_addr()?;
        let shutdown = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&shutdown);
        let handle = thread::Builder::new()
            .name(String::from("zip-webdriver"))
            .spawn(move || WebDriver::with_listener(listener).serve(flag))?;

        Ok(Self {
            addr,
            shutdown,
            handle: Some(handle),
        })
    }

    /// Returns the address the server listens on.
    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    /// Returns the base URL of the server.
    pub fn base_url(&self) -> String {
        format!("http://{}", self.addr)
    }

    /// Blocks until the server thread ends.
    pub fn join(mut self) -> io::Result<()> {
        let handle = self
            .handle
            .take()
            .ok_or_else(|| io::Error::other("server is already stopped"))?;
        match handle.join() {
            Ok(result) => result,
            Err(_) => Err(io::Error::other("webdriver thread panicked")),
        }
    }

    /// Stops the server and waits for its thread.
    pub fn stop(&mut self) -> io::Result<()> {
        self.shutdown.store(true, Ordering::Relaxed);
        // Wake the blocking accept so the loop can see the shutdown flag.
        let _ = TcpStream::connect(self.addr);

        let Some(handle) = self.handle.take() else {
            return Ok(());
        };
        match handle.join() {
            Ok(result) => result,
            Err(_) => Err(io::Error::other("webdriver thread panicked")),
        }
    }
}

impl Drop for RunningServer {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_stop_is_clean() {
        let mut server = RunningServer::start("127.0.0.1:0").expect("bind");
        assert_ne!(server.local_addr().port(), 0);
        server.stop().expect("stop");
    }

    #[test]
    fn window_lifecycle() {
        let mut session = Session::new(String::from("w1"), Page::new());
        assert_eq!(session.current_handle().expect("handle"), "w1");

        session.open(String::from("w2"), Page::new());
        assert_eq!(session.current_handle().expect("handle"), "w2");

        assert!(session.switch("w1"));
        assert_eq!(session.current_handle().expect("handle"), "w1");
        assert!(!session.switch("missing"));

        let handles: Vec<String> = session.handles().map(String::from).collect();
        assert_eq!(handles, ["w1", "w2"]);
    }

    #[test]
    fn closing_the_last_window_empties_the_session() {
        let mut session = Session::new(String::from("w1"), Page::new());

        assert!(session.close_current().is_empty());
        assert!(session.is_empty());
    }
}
