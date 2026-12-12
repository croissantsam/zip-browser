# zip-engine — Agent Guide

## Responsibility

Owns the `Engine`, `Page` and (later) frame lifecycle, navigation and session
state. It coordinates other crates; it does not parse HTML, compute styles or
layout, or draw.

## Invariants

- The document is the source of truth. A page must not keep a second model of
  the tree.
- Navigation resets page state; resources of the old document are released.
- Closing a page releases everything the page owns.
- The engine stays independent of macOS and the windowing system.
- A new document gets a new JavaScript world; old globals must not leak into
  the next navigation.

## Current state

`Page` stores URL, title, source, the parsed DOM and an optional `zip-js`
runtime. `load` parses a string and drops the old JavaScript world;
`execute_script` runs one classic script and creates the isolate on first use;
`navigate` resets the document and drops the old world because networking is
not implemented yet. The `document` binding has `title` and `getElementById`
only; there is no `window` global and no DOM mutation API yet. Styling and layout arrive in later milestones. Keep the
page API small and honest; do not return fake results for features that do not
exist.

## Testing

`cargo test -p zip-engine`

## Common mistakes

- Hiding a "temporary" stub that silently returns success for unimplemented
  work. Document the limitation instead.
- Letting the page own global caches; caches belong to the engine and have
  limits.
