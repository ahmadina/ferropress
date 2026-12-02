# Query var `no_found_rows`

How native crates read `no_found_rows` after fill, before counting
matches. Implemented by `crates/cms-query`
(`contracts/entries/query-found-rows.toml`). Provenance:
`wp-includes/class-wp-query.php` (`get_posts`) in the pinned reference
(inventory names only). `SQL_CALC_FOUND_ROWS`, `found_posts` SQL, hooks
and PHP-visible names are not bound yet.

`no_found_rows` is a string of bytes, or absent. It does not set a
request flag.

## Parse

A missing key is false. A present key is PHP `(bool)`: empty bytes and
`"0"` are false; any other scalar is true.

## Not bound yet

Skipping `SQL_CALC_FOUND_ROWS` and the found-rows query.
