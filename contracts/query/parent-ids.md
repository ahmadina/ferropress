# Query vars `post_parent`, `post_parent__in` and `post_parent__not_in`

How native crates read the parent id and parent id lists after fill,
before SQL. Implemented by `crates/cms-query`
(`contracts/entries/query-parent-ids.toml`). Provenance:
`wp-includes/class-wp-query.php` (`fill_query_vars`, `get_posts`) in the
pinned reference (inventory names only). WHERE SQL, hooks and PHP-visible
names are not bound yet.

The scalar is a string of bytes, or absent. Each list is a sequence of
byte strings, or absent (empty). They do not set a request flag.

## Fill

An absent scalar is filled as empty bytes. An absent list is filled as
empty.

## Parse

When `post_parent` is a whole PHP numeric string, it is stored as PHP
`(int)`. Otherwise it is stored as missing (no scalar parent). `"0"` is
numeric and stores `0`.

`post_parent__in` entries are PHP `absint`, then unique, then sorted
numerically. `post_parent__not_in` entries are sorted as raw bytes, then
each is `absint`. Duplicates are kept. Stored list values are those
integers joined with commas.

The scalar winning over the lists is not applied here.

## Not bound yet

The `post_parent =` / `IN` / `NOT IN` WHERE clause.
