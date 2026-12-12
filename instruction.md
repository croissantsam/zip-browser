# Zip — Project Instructions

## 1. Project Philosophy

Zip is a web browser engine written in Rust, with a native SwiftUI macOS shell.

The primary objective is to build **the fastest possible browser engine while consuming the least possible RAM**.

The project has three equally important architectural constraints:

1. **Performance first:** minimize CPU usage, execution time, rendering latency, and unnecessary work.
2. **Memory first:** minimize RAM consumption, allocations, copies, retained resources, and memory fragmentation.
3. **AI-friendly development:** structure the codebase so that AI agents can understand, navigate, modify, and test it efficiently without requiring the entire project as context.

Correctness remains mandatory. Performance optimizations must never introduce incorrect browser behavior.

Zip must not depend on WebKit, Blink, Gecko, Servo, Chromium, or another browser engine. It must implement its own browser engine.

The Swift application is only a native shell. All HTML, CSS, JavaScript, DOM, layout, and rendering logic belongs to Rust.

## 2. Non-Negotiable Principles

### Performance

- Avoid unnecessary work in hot paths.
- Prefer efficient algorithms and data structures.
- Avoid allocations in frequently executed paths when practical.
- Reuse buffers and temporary storage.
- Avoid unnecessary cloning and conversions.
- Measure before optimizing.
- Prefer incremental computation over recomputing everything.
- Do not introduce abstractions that add measurable overhead without a clear benefit.

### Memory

- Minimize allocations and retained memory.
- Prefer compact data structures.
- Reuse memory whenever possible.
- Avoid duplicate representations of the same data.
- Use arenas and IDs where appropriate.
- Avoid unnecessary ownership indirection.
- Every cache must have a defined memory limit and eviction strategy.
- Release resources when they are no longer needed.

### AI-friendly architecture

- Every module must have a clear and limited responsibility.
- Keep dependencies explicit and predictable.
- Prefer small, focused files over large files containing unrelated logic.
- Keep public interfaces simple and stable.
- Make important invariants explicit in code and documentation.
- Avoid hidden side effects and implicit coupling.
- Make modules independently understandable and testable.
- Prefer local documentation over requiring agents to understand the entire repository.
- Keep changes small, focused, and easy to review.
- Do not introduce unnecessary abstractions or architectural complexity.

### General rules

- The DOM is the source of truth.
- The display list is independent of the rendering backend.
- The engine must remain independent of the windowing system.
- The number of crates is never an objective.
- Parallelism is not an end in itself.
- Correctness and WPT compatibility are mandatory.

## 3. Repository Architecture

Keep the existing crate structure unless there is a concrete technical reason to change it.

Expected responsibilities:

| Crate | Responsibility |
|---|---|
| `zip-base` | Common types, tokens, units, interned strings, arenas |
| `zip-net` | HTTP, TLS, cookies, cache, URL handling |
| `zip-html` | HTML tokenizer and tree builder |
| `zip-dom` | DOM, mutations, events, selectors |
| `zip-css` | CSS tokenizer, parser, selectors, values |
| `zip-style` | Cascade, inheritance, computed styles, invalidation |
| `zip-layout` | Box tree, block, inline, flex, grid, tables |
| `zip-paint` | Display list, stacking, text and images |
| `zip-gfx` | Rasterization, compositing, graphics backends |
| `zip-js` | JavaScript engine and Web IDL bindings |
| `zip-api` | Fetch, DOM APIs, Storage, timers and browser APIs |
| `zip-engine` | Engine, Page, Frame, navigation and lifecycle |
| `zip-webdriver` | WebDriver server for wptrunner |
| `zip-cli` | Headless command-line interface |
| `zip-ffi` | Stable C ABI |
| `shell/ZipShell` | Native SwiftUI macOS application |
| `tests/wpt` | Pinned Web Platform Tests submodule |
| `tests/zip-expectations` | Versioned test expectations |
| `tests/tools/wptrunner-zip` | WPT integration |

Do not create a new crate simply to make the architecture look more modular.

Before creating a crate:

1. Verify that the responsibility is genuinely independent.
2. Verify that it has a clear API.
3. Verify that it does not create unnecessary dependency complexity.
4. Verify that the separation improves maintainability, testing, or compilation.

Text, fonts, SVG, and media responsibilities should initially be organized inside existing crates. Create dedicated crates only when there is a measurable architectural benefit.

## 4. AI-Friendly Code Architecture

The codebase must be designed to support efficient development by AI agents.

AI agents should be able to work on one feature or subsystem without having to understand unrelated parts of the browser engine.

### 4.1 Clear module boundaries

Each module must have:

- One clearly defined responsibility.
- A small and understandable public API.
- Explicit dependencies.
- Well-defined inputs and outputs.
- Documented invariants where necessary.
- Tests covering its expected behavior.

Avoid modules that mix parsing, state management, rendering, networking, and unrelated responsibilities.

Prefer:

```text
zip-layout/
  src/
    lib.rs
    block/
      mod.rs
      formatting.rs
      positioning.rs
      tests.rs
    flex/
      mod.rs
      algorithm.rs
      tests.rs
    grid/
      mod.rs
      algorithm.rs
      tests.rs
```

Over large files containing several unrelated layout systems.

The exact directory structure should follow the actual responsibilities of the code, not an arbitrary template.

### 4.2 Small and focused files

- Prefer files that can be understood independently.
- Aim for approximately 200–400 lines per source file when practical.
- Review files approaching 500 lines.
- Split files when they contain multiple independent responsibilities.
- Do not split files mechanically just to satisfy a line limit.
- Keep closely related logic together when separating it would make the code harder to understand.

File size is a maintainability guideline, not a reason to create unnecessary abstractions.

### 4.3 Explicit interfaces

Prefer explicit types and interfaces over implicit behavior.

- Use meaningful type names.
- Use enums for finite states.
- Use dedicated structs for complex inputs and outputs.
- Avoid excessive generic abstractions.
- Avoid deeply nested trait hierarchies.
- Keep function signatures understandable.
- Avoid functions with too many unrelated parameters.
- Make ownership and lifetimes easy to understand.

An AI agent should be able to understand how to use a module by reading its public interface and a small amount of local documentation.

### 4.4 Limit dependency complexity

- Avoid circular dependencies.
- Avoid unnecessary cross-crate dependencies.
- Keep dependency direction consistent.
- Prefer dependency injection through explicit interfaces when appropriate.
- Do not introduce global mutable state without a strong reason.
- Avoid hidden initialization requirements.

A change to one subsystem should not require understanding or modifying many unrelated subsystems.

### 4.5 Local documentation

Use hierarchical `AGENTS.md` files when they provide useful local context.

The root `AGENTS.md` should contain only repository-wide rules and essential architecture guidance.

Subsystem-specific instructions should live close to the relevant code.

For example:

```text
AGENTS.md
zip-dom/
  AGENTS.md
zip-css/
  AGENTS.md
zip-layout/
  AGENTS.md
zip-js/
  AGENTS.md
```

Local instructions should explain:

- The subsystem's responsibility.
- Its important invariants.
- Its public interfaces.
- Its dependencies.
- Its testing commands.
- Its performance and memory constraints.
- Common mistakes to avoid.

Do not duplicate the entire root instructions file in every subsystem.

Keep documentation concise, accurate, and updated when architecture changes.

### 4.6 Predictable code

AI agents work more reliably when code follows consistent patterns.

- Use consistent naming conventions.
- Use consistent error handling.
- Use consistent module organization.
- Prefer explicit control flow.
- Avoid unnecessary macros.
- Avoid clever or overly compact implementations.
- Avoid hidden behavior and surprising side effects.
- Avoid multiple competing ways to perform the same operation.

Prefer straightforward code over code that is clever but difficult to reason about.

### 4.7 Testable architecture

Each subsystem should be testable independently whenever practical.

- Separate pure algorithms from stateful operations.
- Keep platform-specific code behind clear boundaries.
- Avoid requiring a running browser window for unit tests.
- Make important algorithms deterministic.
- Provide focused fixtures for complex behavior.
- Keep regression tests close to the subsystem they protect.

Do not make unit tests depend unnecessarily on the entire browser engine.

### 4.8 AI context efficiency

The repository must minimize the amount of context an AI agent needs to load.

- Keep root documentation concise.
- Prefer local instructions over large global documentation.
- Avoid giant files containing unrelated functionality.
- Avoid duplicated explanations across files.
- Keep important architecture decisions documented.
- Make tests discoverable through predictable names and locations.
- Keep public APIs easy to inspect.
- Prefer small, localized changes.

When implementing a feature, an agent should ideally need to understand only:

1. The relevant subsystem instructions.
2. The target module and its interfaces.
3. Its direct dependencies.
4. The relevant tests.

Do not require an agent to read the entire codebase before making a localized change.

## 5. Internal Architecture

### DOM

- Use arenas and IDs such as `NodeId`.
- Avoid `Rc<RefCell>` patterns.
- Minimize redundant DOM representations.
- Keep DOM mutations explicit.
- Avoid unnecessary allocations in tree traversal.
- Preserve efficient parent and child access.
- Keep mutation invalidation precise.

### CSS and Style

- Keep parsing separate from style computation.
- Implement incremental style recalculation.
- Cache reusable selector and style information.
- Avoid recomputing unaffected subtrees.
- Use compact representations for computed styles.
- Avoid unnecessary string processing.

### Layout

- Implement incremental layout.
- Recompute only affected layout regions.
- Reuse layout data where possible.
- Avoid duplicating DOM information unnecessarily.
- Keep algorithms independently testable.
- Handle synchronous geometry reads from JavaScript correctly.

### Painting and Graphics

- `zip-paint` produces a display list.
- `zip-gfx` handles rasterization and compositing.
- Keep rendering backend-independent.
- Use dirty rectangles and culling.
- Batch operations when beneficial.
- Reuse textures and rasterized resources.
- Avoid unnecessary CPU/GPU transfers.
- Use GPU acceleration where benchmarks demonstrate a benefit.

### Text and Fonts

Text rendering must support:

- Font matching and fallback.
- Font loading and caching.
- Shaping and ligatures.
- Bidirectional text.
- Line breaking.
- Glyph rasterization.
- Efficient glyph and font caches.

Avoid repeated shaping and rasterization when the inputs have not changed.

### Images and Media

- Decode images asynchronously when appropriate.
- Avoid decoding resources before they are needed.
- Reuse decoded resources.
- Use bounded caches.
- Release resources when they are no longer referenced.
- Avoid unnecessary copies between networking, decoding, and rendering.

## 6. JavaScript Architecture

Use V8 through `rusty_v8`.

- Keep the JavaScript runtime isolated in `zip-js`.
- Keep Web IDL bindings explicit.
- Minimize Rust/JavaScript boundary crossings.
- Avoid unnecessary conversions between Rust and JavaScript values.
- Reuse buffers where possible.
- Measure JavaScript execution and native execution separately.
- Avoid unnecessary allocations when exposing DOM objects.
- Keep browser API implementations separated by responsibility.

JavaScript execution must remain correct when scripts interact with the DOM, styles, layout, and browser APIs.

## 7. Memory Management

Memory consumption is a first-class architectural constraint.

Avoid unlimited memory growth.

### Memory rules

- Prefer compact structures.
- Reuse allocations when practical.
- Avoid unnecessary clones.
- Avoid retaining resources after they are no longer needed.
- Use bounded caches.
- Define eviction policies.
- Avoid keeping duplicate decoded and encoded representations unnecessarily.
- Apply backpressure to resource loading.
- Release page-specific resources when a page is closed.

### Memory budgets

Define and measure memory usage for:

- DOM.
- CSS and computed styles.
- Layout structures.
- JavaScript heap.
- Images.
- Fonts.
- Network buffers and cache.
- GPU textures and resources.

No cache may grow without a defined memory limit.

### Memory metrics

Track:

- Total RSS.
- Rust heap usage.
- V8 heap usage.
- GPU memory where measurable.
- Decoded image memory.
- Allocation count.
- Allocated bytes.
- Peak memory during navigation.
- Memory after closing a page.
- Memory after garbage collection.

The objective is to minimize both average and peak memory consumption.

## 8. Threading Architecture

Use a small, bounded number of threads.

Initial architecture:

- Main thread: DOM, JavaScript, events, and coordination.
- IO: networking and asynchronous resource loading.
- Bounded worker pool: independent style and layout tasks.
- GPU: graphics and compositing.

Rules:

- Never create a thread per page, resource, or operation.
- Avoid unnecessary synchronization.
- Avoid copying the entire DOM between threads.
- Use immutable snapshots where appropriate.
- Keep ownership and thread boundaries explicit.
- Avoid parallelizing operations that are faster sequentially.
- Measure the cost of synchronization and scheduling.

Parallelism is not an end in itself. It must improve actual performance.

## 9. Performance

Performance must be measured continuously.

### Benchmarks

Use:

- Speedometer 3.
- JetStream.
- MotionMark.
- WebXPRT.
- Fixed real-world web pages.

### Internal metrics

Measure:

- HTML parsing time.
- DOM construction time.
- CSS parsing time.
- Style recalculation time.
- Layout time.
- Paint time.
- Rasterization time.
- JavaScript execution time.
- Navigation latency.
- Time to first render.
- Frame time.
- CPU usage.
- RSS and peak RAM.
- Allocation count and allocated bytes.

### Optimization rules

- Benchmark before and after significant changes.
- Use the same hardware and test conditions.
- Compare against Chrome and Safari when relevant.
- Investigate regressions greater than 2%.
- Do not optimize based on assumptions.
- Do not trade significant memory consumption for minor speed improvements without justification.

The objective is the best measured trade-off, with particular priority given to low memory consumption.

## 10. Networking

Use:

- `rustls` for TLS.
- `hyper` for HTTP where appropriate.

Implement:

- HTTP/1.1.
- HTTP/2.
- Cookies.
- Cache.
- Connection pooling.
- Streaming responses.
- Request cancellation.
- Resource prioritization.

Avoid unnecessary buffering and copying.

Cancel requests that are no longer needed and apply backpressure when consumers cannot process resources quickly enough.

## 11. WPT — Compatibility Contract

Web Platform Tests are the compatibility contract.

- Use a pinned WPT submodule.
- Never modify upstream WPT tests to make Zip pass.
- Track known failures in versioned expectations.
- Unexpected failures must fail CI.
- Run a fast relevant subset for pull requests.
- Run the full suite periodically and in nightly CI.

Support:

- testharness.
- Reftest.
- Crashtest.
- WebDriver tests.
- Print reftests.

Use `zip-webdriver` and the custom wptrunner integration.

WPT compatibility must not be confused with complete browser compatibility.

## 12. Swift Shell

The Swift macOS shell is written with SwiftUI and is responsible only for
native application integration.

### Browser chrome

The shell must reach the same level of browser chrome as Chrome:

- A tab strip with tabs, the active tab, a close button per tab, and a new tab
  button.
- A toolbar with back, forward, reload and home controls.
- An omnibox that shows the current URL, accepts a new URL and navigates.
- Standard macOS menus and keyboard shortcuts: new tab, close tab, open
  location, quit.
- A window with native traffic lights and a resizable page area.

### Rules

- Communicate through the stable C ABI in `zip-ffi`.
- Use `CAMetalLayer` for rendering integration, hosted in a SwiftUI view.
- Forward user input and native events to the engine.
- Handle windows, tabs, menus, and macOS lifecycle.
- Do not implement HTML, CSS, DOM, layout, or browser rendering logic in Swift.
- Do not draw page content with SwiftUI widgets; the page area shows what the
  engine presents.
- Minimize pixel copies and Rust/Swift data transfers.
- Show only state the engine reports. A control the engine cannot support yet
  is disabled and explained, never faked. No fake titles, history, tabs or
  loading indicators.
- One Swift type owns the engine handle; the rest of the shell uses that type.

The Rust engine must remain independent of macOS.

## 13. Security and Stability

- Restrict `unsafe` to boundary crates and graphics or runtime integrations where necessary.
- Every unsafe block must include a `// SAFETY:` explanation.
- Prefer typed errors.
- Avoid `unwrap()` outside tests and explicitly safe contexts.
- Never panic in the rendering or navigation path.
- Validate external input.
- Keep JavaScript execution isolated.
- Apply resource limits where appropriate.
- Avoid invalid references and use-after-free conditions.
- Ensure resource cleanup on navigation and page destruction.

## 14. Rust Conventions

- Use stable Rust.
- Run `rustfmt`.
- Run Clippy with `-D warnings`.
- Use meaningful types and names.
- Keep functions focused.
- Prefer explicit error handling.
- Avoid unnecessary dependencies.
- Avoid unnecessary macros and complex generics.
- Document non-obvious invariants.
- Keep source files focused and reasonably sized.

File size guidelines:

- Aim for approximately 200–400 lines.
- Review files approaching 500 lines.
- Split by responsibility, not mechanically.
- Do not impose arbitrary total line limits on crates.

## 15. Development Milestones

### M0 — Foundation
- Workspace.
- Core types.
- CLI.
- WebDriver infrastructure.
- CI and test infrastructure.

### M1 — HTML and DOM
- HTML tokenizer.
- Tree builder.
- DOM.
- URL and encoding.

### M2 — CSS and Layout
- CSS tokenizer and parser.
- Selectors.
- Cascade and computed styles.
- Block and inline layout.

### M3 — JavaScript
- V8 integration.
- Web IDL.
- DOM bindings.
- Browser APIs.

### M4 — Networking
- HTTP.
- TLS.
- Cookies.
- Cache.
- Resource loading.

### M5 — Advanced Layout and Resources
- Flexbox.
- Grid.
- Images.
- Fonts.
- Text shaping.
- SVG.

### M6 — Rendering
- Display list.
- Rasterization.
- Compositing.
- Metal backend.

### M7 — Native Shell
- SwiftUI application.
- Chrome-level browser chrome: tab strip, toolbar, omnibox, menus.
- C ABI integration.
- Native events.
- Window and tab lifecycle.

### M8 — Performance and Memory
- Benchmarking.
- CPU optimization.
- Memory optimization.
- Cache tuning.
- Incremental computation.
- Resource lifecycle improvements.

## 16. Definition of Done

A feature is complete when:

1. Its behavior is implemented correctly.
2. Its module boundaries remain clear.
3. Its public interfaces are understandable.
4. Relevant tests pass.
5. Relevant WPT tests pass.
6. Clippy passes for affected crates.
7. No unnecessary allocations or copies were introduced.
8. Performance and memory impact have been evaluated when relevant.
9. Documentation is updated when architecture or invariants change.
10. No unrelated code has been modified unnecessarily.

## 17. Workflow for AI Agents

AI agents must follow this workflow when modifying Zip.

### Before implementation

1. Read the root `AGENTS.md`.
2. Read the relevant local `AGENTS.md`, if present.
3. Inspect the target module and its direct dependencies.
4. Identify the existing conventions and public interfaces.
5. Locate the relevant tests.
6. Understand the performance and memory implications.

Do not explore the entire repository unless the task requires it.

### During implementation

- Make the smallest coherent change.
- Preserve existing architecture and conventions.
- Do not rewrite unrelated code.
- Do not create unnecessary crates or abstractions.
- Keep interfaces explicit.
- Add focused tests.
- Avoid unnecessary dependencies.
- Consider CPU, RAM, allocations, and copying.
- Update local documentation when necessary.

### Testing strategy

Do not run the entire workspace test suite after every change.

Use this order:

1. Run tests for the modified module.
2. Run tests for the modified crate.
3. Run tests for directly affected dependent crates.
4. Run relevant WPT tests.
5. Run Clippy for affected crates.
6. Run broader tests only when the change affects shared interfaces, global behavior, or multiple subsystems.

Do not rerun unrelated tests without a technical reason.

If a test fails, identify whether the failure is caused by the change before modifying unrelated code.

### Performance validation

For performance-sensitive changes:

1. Establish a baseline.
2. Implement the change.
3. Run the same benchmark.
4. Compare CPU time, memory, and allocations.
5. Keep the change only when the measured result justifies it.

Never claim an optimization without measurements.

### Final report

At the end of each task, report:

- What changed.
- Which modules and crates were affected.
- Which tests were executed.
- Whether tests passed.
- Performance and memory impact, if measured.
- Any remaining limitations.

Avoid lengthy reports that repeat the implementation details unnecessarily.

## 18. Final Rule

Zip must be designed to perform the most work with the least possible CPU and memory consumption.

Its architecture must also make development efficient for both humans and AI agents.

**The ideal Zip code is fast at runtime, memory-efficient, easy to understand, locally testable, and safe to modify without understanding the entire codebase.**