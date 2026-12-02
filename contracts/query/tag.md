# Query vars `tag`, `tag_id` and tag id lists

How native crates read `tag`, `tag_id`, `tag__in`, `tag__not_in` and
`tag__and` after fill-and-parse, and when they set the tag-archive flag.
Implemented by `crates/cms-query` (`contracts/entries/query-tag.toml`).
Provenance: `wp-includes/class-wp-query.php` (`fill_query_vars`,
`parse_query`, `parse_tax_query`) in the pinned reference (inventory names
only). SQL, hooks and PHP-visible names are not bound yet.

Each scalar is a string of bytes, or absent. The three list keys are
sequences of scalars (PHP arrays filled empty when missing).

The caller applies the flag only when no singular key claimed the query
(`contracts/query/singular.md`).

## Fill

An absent scalar is filled as empty bytes. An absent list is filled as an
empty list.

## Parse

A scalar `tag` is stored as those bytes, with no trim. Missing bytes store
empty. Slug sanitizing happens later in the tax-query bag and is not bound
here.

`tag_id` uses PHP `empty`: empty bytes and `"0"` stay empty. Any other
scalar is stored as `absint` (PHP `(int)`, then the absolute value) in
decimal.

Each list entry is `absint`. Duplicates are dropped and the ids are
sorted. Unlike category lists, a one-element `tag__and` stays on
`tag__and`. Stored list values are those integers joined by commas.

`get_query_var` after this parse returns those stored bytes.

## Tag flag

The request is a tag archive (`is_tag`) when:

1. The stored `tag` bytes are not empty (PHP `'' !==`). The bytes `0` are
   not empty.
2. Or `tag_id` was not PHP-empty before `absint`. `"00"` and `"abc"` both
   enter that path (stored `0`) and are `is_tag`. `"0"` does not.
3. Or `tag__in` is a nonempty list (operator `IN`, including a lone `0`).
4. Or `tag__and` is a nonempty list (operator `AND`).

`tag__not_in` is operator `NOT IN` and does not set the flag.

## Not bound yet

Non-scalar `tag`, `tag_slug__in` / `tag_slug__and`, slug sanitizing,
taxonomy SQL, and combining these keys with a singular query.
