# zip-webdriver — Agent Guide

## Responsibility

Speaks the W3C WebDriver wire protocol for wptrunner. It translates commands
into engine calls and must not implement browser behavior itself.

## Invariants

- Success responses are `{"value": ...}`. Errors are
  `{"value": {"error", "message", "stacktrace"}}` with the W3C error code.
- Unknown routes return `404 unknown command`. Do not fake success.
- One connection is handled at a time on one thread. Do not add a thread per
  request. The engine is created on the server thread, not before it.
- Request headers are capped at 32 KiB and bodies at 8 MiB.
- Sessions are dropped on `DELETE /session/{id}` and release their pages.

## Supported commands

`GET /status`, `POST /session`, `GET|DELETE /session/{id}`,
`POST|GET /session/{id}/url`, `GET /session/{id}/title`,
`GET /session/{id}/source`.

Window commands: `GET /window`, `GET /window/handles`,
`POST /window` (switch), `POST /window/new`, `DELETE /window`.

Element, script, rect and screenshot commands are not implemented.
The next stop in a wptrunner run is `POST /session/{id}/execute/sync`.

## Windows

- One WebDriver window is one engine page. A session starts with one window.
- `POST /window/new` adds a page and makes it current; it returns `"tab"`.
- `DELETE /window` closes the current window and returns the remaining
  handles. Closing the last window ends the session (`[]`).
- Page commands (`url`, `title`, `source`) act on the current window.
- The server and the engine live on one thread: a page owns a JavaScript
  runtime, which is not `Send`. Do not move sessions between threads.

## Testing

`cargo test -p zip-webdriver` — protocol tests bind an ephemeral port and use
raw HTTP, so no browser window is needed.

## Common mistakes

- Driving `Page` from the router with ad-hoc state; keep session state in the
  server.
- Skipping the `Content-Length` limit.
- Returning HTTP 200 for an error body.
