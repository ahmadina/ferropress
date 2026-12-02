# Query var `post_status`

How native crates read `post_status` after fill-and-parse. Implemented by
`crates/cms-query` (`contracts/entries/query-status.toml`). Provenance:
`wp-includes/class-wp-query.php` (`parse_query`) in the pinned reference
(inventory names only). Posts-bag SQL, hooks and PHP-visible names are not
bound yet.

A scalar is a string of bytes, or absent. A list is a sequence of scalars.
The key is not filled when missing. It does not set a request flag.

## Parse

PHP `empty` skips sanitizing: missing, empty bytes and `"0"` are stored as
supplied (missing stores empty).

A nonempty scalar keeps ASCII `a-z`, digits, underscore, comma and minus,
in order. It is not lowercased.

A nonempty list maps each entry through `sanitize_key` (lowercase, then
keep ASCII `a-z`, digits, underscore and minus), drops duplicates and
sorts. Stored list values are those bytes joined by commas.

`get_query_var( 'post_status' )` after this parse returns those stored
bytes.

## Not bound yet

Using the stored status as a posts-bag `WHERE`, and capability checks on
private statuses.
