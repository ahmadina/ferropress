# Query var `error` and the 404 flag

How native crates read `error` after fill-and-parse, when they set the 404
flag, and how the 404 reset keeps only 404 and feed. Implemented by
`crates/cms-query` (`contracts/entries/query-not-found.toml`). Provenance:
`wp-includes/class-wp-query.php` (`fill_query_vars`, `parse_query`,
`set_404`, `init_query_flags`) in the pinned reference (inventory names
only). The `set_404` action, SQL, hooks and PHP-visible names are not
bound yet.

`error` is a string of bytes, or absent.

## Fill

An absent `error` is filled as empty bytes. Empty bytes are then parsed as
below.

## Parse

A scalar is stored as those bytes, with no trim. Missing bytes store empty.

`get_query_var( 'error' )` after this parse returns those stored bytes.

Negative `p` and an invalid calendar also write `error` = `404`
(`contracts/query/p.md`, `contracts/query/date.md`).

## 404 flag

The request is a 404 (`is_404`) when any of these is true:

1. The stored `error` bytes loosely equal `404` (PHP `==`).
2. `p` parsed as a negative integer.
3. Date parse set the 404 mark (invalid day or monthnum greater than 12
   when that step ran).

## 404 reset

When that flag is true, every other bound request flag is cleared, then
`is_404` is set, then the previous `is_feed` value is restored. Home,
singular, archive, search, paged, preview, embed, category, tag, tax and
author are therefore false. Feed stays as it was.

The `set_404` action is not dispatched here.

## Not bound yet

Non-scalar `error`, the `set_404` action, and treating 404 as blocking
`is_home` at the earlier home step (`is_404` is still false when home is
decided).
