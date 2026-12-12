# Zip — Agent Guide

`instruction.md` is the source of truth for architecture and rules. Read the
local `AGENTS.md` of the subsystem you touch before you change code.

## Commands

- Build: `cargo build --workspace`
- Test: `cargo test --workspace`
- Lint: `cargo clippy --workspace --all-targets -- -D warnings`
- Format: `cargo fmt --all`

Run checks for the crates you changed, not the whole workspace after every
edit. Use the full workspace for shared interfaces.

## Web Platform Tests

`tests/wpt` is a pinned WPT submodule. Never edit files inside it.

- Run: `cargo build && ./wpt run zip <test path>`
- One-time host setup: `cd tests/wpt && ./wpt make-hosts-file | sudo tee -a /etc/hosts`
- The root `wpt` wrapper installs `tests/tools/wptrunner-zip` into WPT's
  virtualenv and forwards to `tests/wpt/./wpt`.
- Known failures belong in `tests/zip-expectations`, not in WPT tests.

## Architecture

| Crate | Responsibility |
|---|---|
| `zip-base` | IDs, arenas, interned strings |
| `zip-dom` | Document tree, nodes, attributes, lookups |
| `zip-html` | HTML tokenizer and tree builder |
| `zip-js` | V8 isolate, script evaluation and explicit bindings |
| `zip-engine` | Engine, Page, session lifecycle |
| `zip-webdriver` | W3C WebDriver server for wptrunner |
| `zip-cli` | Headless command-line interface |
| `zip-ffi` | Stable C ABI for the native shell |
| `shell/ZipShell` | Native Swift macOS application |
| `tests/tools/wptrunner-zip` | wptrunner product plugin for WPT |

Later milestones add the CSS, layout, paint, gfx and net crates described in
`instruction.md`.

## Rules

- The DOM is the source of truth; the display list is backend-independent.
- Keep files focused (roughly 200–400 lines). Split by responsibility.
- No `unsafe` outside boundary crates. Every `unsafe` block gets a `// SAFETY:` comment.
- No `unwrap()` or `expect()` outside tests.
- No unbounded cache. Every cache needs a limit and an eviction policy.
- Measure before optimizing. Never claim a speedup without numbers.
- Do not modify upstream WPT tests. Record known failures in expectations.
