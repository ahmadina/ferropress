# Query vars `post__in` and `post__not_in`

How native crates read the post id lists after fill, before SQL.
Implemented by `crates/cms-query` (`contracts/entries/query-post-ids.toml`).
Provenance: `wp-includes/class-wp-query.php` (`fill_query_vars`,
`get_posts`) in the pinned reference (inventory names only). WHERE SQL,
hooks and PHP-visible names are not bound yet.

Each list is a sequence of byte strings, or absent (empty). They do not
set a request flag.

## Fill

An absent list is filled as empty.

## Parse

`post__in` entries are PHP `absint`, then unique, then sorted numerically.
The stored value is those integers joined with commas. An empty list
stays empty. A list that contains only `0` stores `0`.

`post__not_in` entries are sorted as raw bytes, then each is `absint`.
Duplicates are kept. The stored value is those integers joined with
commas.

`p` winning over these lists is not applied here.

## Not bound yet

The `ID IN` / `ID NOT IN` WHERE clause.
