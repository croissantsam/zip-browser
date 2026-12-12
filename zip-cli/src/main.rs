//! Headless command-line interface for Zip.

use std::process::ExitCode;

use zip_webdriver::RunningServer;

const HELP: &str = "\
Zip — headless browser engine

Usage:
  zip webdriver [--host <HOST>] [--port <PORT>]
  zip --version
  zip --help

Commands:
  webdriver   Run the W3C WebDriver server for wptrunner

Options:
  --host <HOST>   Bind address (default: 127.0.0.1)
  --port <PORT>   Bind port (default: 4444)
  -h, --help      Print this help
  -V, --version   Print the version
";

fn main() -> ExitCode {
    match run(std::env::args().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("zip: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(mut args: impl Iterator<Item = String>) -> Result<(), String> {
    match args.next().as_deref() {
        None | Some("-h" | "--help") => {
            print!("{HELP}");
            Ok(())
        }
        Some("-V" | "--version") => {
            println!("zip {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("webdriver") => run_webdriver(args),
        Some(command) => Err(format!("unknown command '{command}'; run 'zip --help'")),
    }
}

fn run_webdriver(args: impl Iterator<Item = String>) -> Result<(), String> {
    let mut host = String::from("127.0.0.1");
    let mut port: u16 = 4444;

    let mut args = args;
    while let Some(option) = args.next() {
        match option.as_str() {
            "--host" => {
                host = args
                    .next()
                    .ok_or_else(|| String::from("--host needs a value"))?;
            }
            "--port" => {
                let value = args
                    .next()
                    .ok_or_else(|| String::from("--port needs a value"))?;
                port = value
                    .parse()
                    .map_err(|_| format!("invalid port '{value}'"))?;
            }
            other => return Err(format!("unknown webdriver option '{other}'")),
        }
    }

    let addr = format!("{host}:{port}");
    let server = RunningServer::start(addr.as_str())
        .map_err(|error| format!("cannot listen on {addr}: {error}"))?;

    println!("Zip WebDriver listening on {}", server.base_url());
    server
        .join()
        .map_err(|error| format!("webdriver server failed: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_an_unknown_command() {
        let error = run(["bogus"].into_iter().map(String::from)).expect_err("must fail");

        assert!(error.contains("unknown command"));
    }

    #[test]
    fn rejects_a_bad_port() {
        let error = run(["webdriver", "--port", "abc"].into_iter().map(String::from))
            .expect_err("must fail");

        assert!(error.contains("invalid port"));
    }
}
