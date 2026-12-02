# Query var `post_type`

How native crates read `post_type` after fill-and-parse. Implemented by
`crates/cms-query` (`contracts/entries/query-type.toml`). Provenance:
`wp-includes/class-wp-query.php` (`parse_query`) and
`wp-includes/formatting.php` (`sanitize_key`) in the pinned reference
(inventory names only). SQL, hooks and PHP-visible names are not bound
yet.

A scalar is a string of bytes, or absent. A list is a sequence of scalars.
The key is not filled when missing. Type-archive flags are
`contracts/query/type-archive.md`.

## Parse

PHP `empty` skips sanitizing: missing, empty bytes and `"0"` are stored as
supplied (missing stores empty).

A nonempty scalar is `sanitize_key`: lowercase, then keep ASCII `a-z`,
digits, underscore and minus. A comma is stripped, so `"post,page"`
becomes `"postpage"`.

A nonempty list maps each entry through `sanitize_key`, drops duplicates
and sorts. Stored list values are those bytes joined by commas.

`get_query_var( 'post_type' )` after this parse returns those stored
bytes.

## Not bound yet

Using the stored type as a posts-bag `WHERE`.
