# Query var `error` and the 404 flag

How native crates read `error` after fill-and-parse, and when they set the
404 flag. Implemented by `crates/cms-query`
(`contracts/entries/query-not-found.toml`). Provenance:
`wp-includes/class-wp-query.php` (`fill_query_vars`, `parse_query`,
`set_404`) in the pinned reference (inventory names only). The `set_404`
action, clearing other flags, SQL, hooks and PHP-visible names are not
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

This is the `'404' == error` test that calls `set_404`. Clearing other
query flags and keeping `is_feed` is not bound here.

## Not bound yet

Non-scalar `error`, `set_404` flag reset, the `set_404` action, and
treating 404 as blocking `is_home` at this step (`is_404` is still false
when home is decided).
