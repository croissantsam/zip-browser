# zip-base — Agent Guide

## Responsibility

Shared primitives only: generational IDs and arenas, interned strings. Nothing
in this crate may depend on another Zip crate.

## Invariants

- An `Id` is valid only while its slot generation matches.
- `Arena::remove` increments the slot generation, so a reused slot never
  returns the old handle.
- `Atom` values are valid only in the `AtomStore` that created them. A store
  belongs to one document and is dropped with it.

## Constraints

- No allocation per value in `Arena`; values live inline in one `Vec`.
- `Id` and `Atom` must stay 4–8 bytes. Do not add fields casually.
- Strings are stored once. Do not add a second copy of interned text.

## Testing

`cargo test -p zip-base`

## Common mistakes

- Storing a raw index instead of an `Id`; that reintroduces use-after-free bugs.
- Sharing one `AtomStore` across documents; it then grows without limit.
- Resolving an `Atom` with a different store; this panics or returns wrong text.
