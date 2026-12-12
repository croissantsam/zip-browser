# zip-dom — Agent Guide

## Responsibility

The document tree: nodes in one arena, addressed by `NodeId`. It stores
elements, attributes and text. It does not parse (that is `zip-html`), compute
styles, lay out or draw.

## Invariants

- The DOM is the source of truth. Never keep a parallel tree of element names,
  text or children.
- A node is owned by its `Document`. `NodeId` handles are valid only while that
  document is alive.
- `Document::append_child` always sets the child's parent.
- Tag and attribute names are interned in the document's `AtomStore` and are
  lowercased by the caller. Attribute values are plain strings.
- Text and attributes store decoded text, not raw HTML source.

## Public interface

`Document::new`, `root`, `create_element`, `create_text`, `append_child`,
`append_text` (merges with a trailing text node), `set_attribute`, `node`,
`tag_name`, `attribute`, `text_content`, `find_first`, `title`, `len`.

## Testing

`cargo test -p zip-dom`

## Common mistakes

- Keeping a `String` tag name per node instead of an interned `Atom`.
- Recreating the tree in layout or style code.
- Returning `&str` borrowed from a node and then mutating the document; copy
  the text first.
- Adding a cache here. The document lives as long as the page and is dropped
  with it.
