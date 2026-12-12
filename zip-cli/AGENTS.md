# zip-cli — Agent Guide

## Responsibility

The `zip` binary: a headless entry point for the engine and the WebDriver
server. No browser logic belongs here; the CLI only parses arguments and calls
library APIs.

## Commands

- `zip webdriver [--host HOST] [--port PORT]` — run the WebDriver server
- `zip --version`
- `zip --help`

## Invariants

- Exit code 0 on success, 2 on a usage error.
- Errors go to stderr with the `zip: ` prefix.
- No `unwrap()` or panics for bad input.

## Testing

`cargo test -p zip-cli` — integration tests run the real binary.

## Common mistakes

- Parsing HTML or drawing from the CLI.
- Blocking the server thread with a polling loop; wait on the server handle.
