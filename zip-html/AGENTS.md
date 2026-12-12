# zip-html — Agent Guide

## Responsibility

Turns HTML text into a `zip_dom::Document`. The tokenizer reads tags,
attributes, text, comments and doctypes. The tree builder attaches tokens to a
document with `html`, `head` and `body`.

It does not fetch resources, decode encodings, run scripts or handle CSS.

## Public interface

`parse(html) -> Document`, plus `Tokenizer` and `Token` for tests and tools.
`TreeBuilder` is available for step-by-step building.

## Invariants

- The tokenizer never loses input: an unknown `<` becomes text.
- Tag and attribute names are lowercased once, in the tokenizer.
- Text and attribute values enter the DOM with character references decoded
  (`zip_html::entities`).
- The builder never modifies a document it did not create.
- Nodes are created only through `zip_dom::Document`.

## Known gaps (Milestone M1 subset)

These are deliberate and documented, not bugs to hide:

- No insertion-mode state machine: misnested tags, implied end tags, tables,
  templates, forms, foster parenting and formatting elements are not handled.
- No `script` execution and no `noscript` switching.
- Only six named character references plus numeric references.
- Invalid numeric references stay as written instead of becoming U+FFFD.
- No encoding detection; the caller supplies UTF-8 text.
- Comments and doctypes are dropped, not stored in the DOM.
- Attributes are not namespaced and duplicates keep the last value.

Record failures against the spec in `tests/zip-expectations`, never by editing
WPT tests.

## Testing

`cargo test -p zip-html`

## Common mistakes

- Lowercasing in the tree builder instead of the tokenizer.
- Pushing a void element on the open element stack.
- Copying text twice: decode once, then insert into the DOM.
- Making the tokenizer allocate for names that are already lowercase; it uses
  `Cow` for that reason.
