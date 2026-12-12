# shell/ZipShell — Agent Guide

## Responsibility

The native macOS application, written with SwiftUI. It owns windows, tabs,
menus, the Metal layer and input forwarding. It contains no browser logic:
HTML, CSS, DOM, layout and rendering stay in Rust.

The only link to Rust is the C ABI in `zip-ffi` (`zip-ffi/include/zip.h`),
imported through `Sources/CZip`.

The target is the same level of browser chrome as Chrome: tab strip, toolbar,
omnibox, menus. That is a UI requirement, not permission to fake engine state.

## Invariants

- `BrowserSession` is the only type that creates the engine handle and opens
  pages. `BrowserTab` owns exactly one page handle. No other file calls the
  `zip_*` functions.
- Closing a tab closes its page. Closing the session closes every page, then
  the engine. Both are safe to call twice.
- Every returned `zip_string` is freed once, by `takeString`.
- One `CAMetalLayer` page surface per window, hosted by `PageSurface`. Do not
  add rasterization, text, layout or page content in Swift.
- Show only state the engine reports. Back, forward and reload stay disabled
  until the engine has history and loading. No fake titles, history, tabs or
  loading indicators.
- Cocoa and SwiftUI work runs on the main thread. Do not move handles between
  threads or add synchronization without a measured reason.

## Files

| File | Responsibility |
|---|---|
| `ZipShellApp.swift` | `@main`, scene, lifecycle delegate, menu commands |
| `BrowserSession.swift` | engine handle, tab list, new/close/select tab |
| `BrowserTab.swift` | one page handle, URL callback, navigation |
| `BrowserWindowView.swift` | window layout: tabs, toolbar, page area |
| `TabStrip.swift` | tab strip and tab chips |
| `BrowserToolbar.swift` | back/forward/reload/home, omnibox, page menu |
| `Omnibox.swift` | address field, sync with the active tab |
| `BrowserView.swift` | `CAMetalLayer` view and its SwiftUI host |
| `Smoke.swift` | headless ABI check |

## Build and run

- `./build.sh` — build `target/debug/ZipShell`
- `./build.sh --release` — build `target/release/ZipShell`
- `./build.sh --smoke` — build and run the headless ABI check (no window)

The script runs `cargo build -p zip-ffi`, then `swiftc` with the C module map
in `Sources/CZip` and `-lzip_ffi` from `target/<profile>`.

## Current state

M7 so far:

- Tab strip with close buttons, a new tab button and sideways scrolling when
  tabs overflow. The strip has no drag reorder yet.
- Toolbar with back, forward, reload and home. Back and forward follow the
  engine history and disable themselves when it has no entry. Reload resets the
  document; it fetches nothing, because there is no loading yet.
- Omnibox shows the engine URL and navigates on Enter.
- Shortcuts: Cmd+T new tab, Cmd+W close tab, Cmd+L focus the omnibox, Cmd+[
  back, Cmd+] forward, Cmd+R reload.
- The tab label shows the URL; the engine has no title until loading lands.
  There is no favicon for the same reason.
- The page surface clears to white.

The document still stays empty after navigation, because loading starts with
milestone M1. Do not make the shell render or fabricate a page to hide that.

## Common mistakes

- Freeing a `zip_string` in Swift and again in Rust.
- Keeping a page handle after `zip_engine_destroy`.
- Adding a second copy of the ABI structs in Swift; always import `CZip`.
- Drawing page content with SwiftUI instead of letting the engine present it.
- Enabling a disabled control to make the UI look complete.
