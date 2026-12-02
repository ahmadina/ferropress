# Feed posts-per-page and comments-per-page

How native crates override `posts_per_page` on a feed and fill
`comments_per_page` after the paging fill. Implemented by
`crates/cms-query` (`contracts/entries/query-feed-limit.toml`).
Provenance: `wp-includes/class-wp-query.php` (`get_posts`) in the pinned
reference (inventory names only). `LIMIT` SQL, hooks and PHP-visible
names are not bound yet.

Option bytes are injected. This crate does not read the options store.

## Feed override

When the request is a feed, `posts_per_page` is replaced:

1. When `posts_per_rss` is present and PHP-nonempty, that value is used.
2. Otherwise the injected `posts_per_rss` option bytes are used.
3. `nopaging` becomes false.
4. The count is then PHP `(int)`, values less than `-1` become their
   absolute value, and `0` becomes `1`.

A non-feed request is not changed.

## Comments per page

When `comments_per_page` is missing, PHP-empty (`""` or `"0"`), or
loosely equal to `0`, it becomes the injected `comments_per_page` option
bytes. Otherwise the supplied value is kept. The stored value is PHP
`(int)`.

## Not bound yet

The `LIMIT` clause and comment-feed SQL.
