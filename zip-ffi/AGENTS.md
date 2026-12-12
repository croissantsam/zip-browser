# zip-ffi — Agent Guide

## Responsibility

The only boundary between Rust and the native shell. It exposes an opaque
engine/page handle, plain C structs and status codes. It implements no browser
behavior: every call forwards to `zip-engine`.

`include/zip.h` is the C half of the contract. Rust and C must match exactly;
change them in the same commit and bump `ZIP_ABI_VERSION` when a signature or a
struct layout changes.

## Invariants

- No unwinding across the boundary. Every entry point runs inside
  `panic::guard` and returns `ZIP_STATUS_PANIC` on a panic.
- Handles are single-threaded. Do not add locks or `Send`/`Sync` without a
  measured reason.
- Strings are copied once into a `CString` and freed by `zip_string_free`.
  `zip_version` returns static storage and must never be freed.
- Out-parameters are untouched on error. Null pointers produce
  `ZIP_STATUS_NULL_POINTER`, never a crash.
- History moves that have no entry return `ZIP_STATUS_OK` and change nothing.
  The shell disables the button from `zip_page_can_go_back` /
  `zip_page_can_go_forward`, so it never depends on the status alone.
- Pages are independent of the engine handle; closing the engine does not free
  pages, and the shell closes pages first.
- `unsafe` is allowed in this crate only. Each block carries a `// SAFETY:`
  comment that names the caller's obligation.

## Supported calls

Engine: `zip_engine_create`, `zip_engine_destroy`, `zip_engine_open_page`.
Page: `zip_page_close`, `zip_page_url`, `zip_page_title`, `zip_page_source`,
`zip_page_navigate`, `zip_page_go_back`, `zip_page_go_forward`,
`zip_page_reload`, `zip_page_can_go_back`, `zip_page_can_go_forward`.
Strings: `zip_string_free`. Info: `zip_abi_version`, `zip_version`.

`zip_page_navigate`, `zip_page_go_back` and `zip_page_go_forward` call the
page's `url_changed` callback. `zip_page_reload` does not, because the URL does
not change.

## Testing

`cargo test -p zip-ffi` — integration tests in `tests/abi.rs` call the ABI the
way the shell does, including null handles and the navigation callback.

`cargo clippy -p zip-ffi --all-targets -- -D warnings`

## Common mistakes

- Dereferencing a shell pointer in a safe function (`not_unsafe_ptr_arg_deref`).
- Returning `&str` or a Rust allocation across the ABI; the shell cannot free
  it. Always use `ZipString`.
- Calling a callback while holding a borrow of page state that the callback can
  re-enter. Notify after the mutation is finished.
- Forgetting to update `include/zip.h` after a signature change.
