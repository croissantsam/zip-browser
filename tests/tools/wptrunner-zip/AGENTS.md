# wptrunner-zip — Agent Guide

## Responsibility

Registers the `zip` product with wptrunner through the `wptrunner.products`
entry point. It starts `zip webdriver` and gives wptrunner the WebDriver URL.
It does not implement browser behavior.

## Invariants

- Product name, entry point name and `Product.name` are all `zip`.
- The server binary comes from `--binary` or `target/debug/zip`.
- Only `testharness` is registered until the testdriver and rendering
  protocols exist. Do not register reftest/crashtest early.
- The testharness executor calls WebDriver window commands, timeouts and
  `DELETE /actions`, then `execute/sync` to load `runner.js` and
  `execute/async` to load `testharness.js`.
- A run stops in `execute/async` with `ReferenceError: window is not defined`
  because the page has no `window` global yet. That is expected; do not fake
  script results.
- Ports come from wptrunner's free-port helper; do not hardcode one.

## Testing

From the repository root:

```sh
cargo build
./wpt run zip <test path>
```

Once per machine, WPT needs its hostnames in `/etc/hosts`:

```sh
cd tests/wpt && ./wpt make-hosts-file | sudo tee -a /etc/hosts
```

The root `wpt` wrapper creates WPT's virtualenv (`tests/wpt/_venv3`) and
installs this package editable into it.

## Common mistakes

- Editing files inside `tests/wpt`; it is a pinned submodule.
- Installing the plugin into a different Python than `./wpt` uses.
- Returning fake results for commands the server does not support.
