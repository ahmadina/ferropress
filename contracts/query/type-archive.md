# Post-type archive flag

How native crates set `is_post_type_archive` from a parsed `post_type`
and an injected `has_archive` outcome. Implemented by `crates/cms-query`
(`contracts/entries/query-type-archive.toml`). Provenance:
`wp-includes/class-wp-query.php` (`parse_query`) in the pinned reference
(inventory names only). Type-object lookup, SQL, hooks and PHP-visible
names are not bound yet.

`has_archive` is injected. This crate does not look up a type object.

The caller applies this flag only when no singular key claimed the query
(`contracts/query/singular.md`).

## Resolve

A scalar `post_type` is PHP-nonempty (`""` and `"0"` skip). An array
`post_type`, including a one-element list, never sets the flag.

Then `has_archive` is:

1. Absent when no type object exists: not an archive.
2. PHP-empty bytes (`""` or `"0"`): not an archive.
3. Any other bytes, including `"1"` or a slug: a type archive.

Boolean true is mapped to nonempty bytes by the caller.

This flag is an input to `is_archive` (`contracts/query/archive.md`).

## Not bound yet

Type-object lookup, boolean storage of `has_archive`, using the stored
type as a posts-bag `WHERE`, and combining this flag with a singular
query.
