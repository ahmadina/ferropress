# Query var `title`

How native crates read `title` after fill-and-parse. Implemented by
`crates/cms-query` (`contracts/entries/query-title.toml`). Provenance:
`wp-includes/class-wp-query.php` (`fill_query_vars`, `parse_query`) in the
pinned reference (inventory names only). Posts-bag SQL, hooks and
PHP-visible names are not bound yet.

`title` is a string of bytes, or absent. It does not set a request flag.

## Fill

An absent `title` is filled as empty bytes. Empty bytes are then parsed as
below.

## Parse

A scalar is stored after PHP `trim` (space, tab, LF, CR, vertical tab and
NUL). Missing bytes store empty.

`get_query_var( 'title' )` after this parse returns those stored bytes.

## Not bound yet

Non-scalar `title`, and using the stored title as a posts-bag `WHERE`.
