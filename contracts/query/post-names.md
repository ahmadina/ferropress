# Query var `post_name__in`

How native crates read the post-name list after fill, before SQL.
Implemented by `crates/cms-query`
(`contracts/entries/query-post-names.toml`). Provenance:
`wp-includes/class-wp-query.php` (`fill_query_vars`, `get_posts`) in the
pinned reference (inventory names only). Title sanitizing, WHERE SQL,
hooks and PHP-visible names are not bound yet.

The list is a sequence of byte strings, or absent (empty). It does not
set a request flag.

## Fill

An absent list is filled as empty.

## Parse

Entries are stored as supplied bytes. Duplicates are dropped and the
slugs are sorted. Stored value is those bytes joined by commas. An empty
list stays empty.

Slug sanitizing (`sanitize_title_for_query`) happens later with the
posts-bag SQL and is not bound here. `name` / `pagename` winning over
this list is not applied here.

## Not bound yet

The `post_name IN` WHERE clause and slug sanitizing.
