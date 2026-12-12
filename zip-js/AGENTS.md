# zip-js — Agent Guide

## Responsibility

Owns the V8 isolate and context of one page. This is the only crate that links
against `rusty_v8` (`v8` on crates.io). It converts script results to plain
Rust types and installs explicit bindings. It does not parse HTML, own the DOM,
compute styles, or render.

## Public interface

- `JsRuntime::new()` — one isolate and context.
- `JsRuntime::evaluate(&Document, source)` — compile and run one classic
  script, returning `JsValue` or `JsError`.
- `JsRuntime::console_lines()` — retained console output, oldest first.

`JsValue` holds primitives only. Objects stay inside V8 and become
`JsValue::Other`.

## Invariants

- V8 initialization is process-wide and runs once through `OnceLock`.
- One runtime belongs to one thread; it is not `Send`.
- No V8 handle escapes the crate.
- The `document` binding is read-only and only valid during `evaluate`. The
  `DocumentSlot` is set before the script and cleared after it, so a function
  saved by a script cannot use a dangling document.
- Console output is bounded; the oldest line is evicted at 64 lines.
- Bindings convert JavaScript arguments before taking a Rust mutable borrow,
  because argument conversion can re-enter the binding.

## Bindings

- `console.log`, `console.warn`, `console.error` write to the bounded buffer.
- `document.title` is a snapshot from the start of the evaluation.
- `document.getElementById(id)` returns `null` or a snapshot object with
  `id`, `tagName` and `textContent`.

No DOM mutation binding exists yet.

## Limits

- No modules, promises/microtask draining, timers, or external scripts.
- One isolate per page, created lazily by the engine on the first script.

## Testing

`cargo test -p zip-js`

## Common mistakes

- Holding a `&mut` to runtime storage while converting JavaScript arguments.
- Letting a bound function outlive the evaluation with a raw document pointer.
- Calling `V8::initialize` more than once.
- Returning a V8 `Local` or `Global` from the public API.
