# Posts-per-page fill

How native crates fill `posts_per_page` and `nopaging` after parse flags
and before SQL. Implemented by `crates/cms-query`
(`contracts/entries/query-page-limit.toml`). Provenance:
`wp-includes/class-wp-query.php` (`get_posts`) in the pinned reference
(inventory names only). Feed `posts_per_rss`, `LIMIT` SQL, hooks and
PHP-visible names are not bound yet.

Option bytes are injected. This crate does not read the options store.

## Fill order

1. When `posts_per_page` is missing or PHP-empty (`""` or `"0"`), it
   becomes the injected `posts_per_page` option bytes.
2. When `showposts` is present and PHP-truthy, it is stored as PHP
   `(int)` and copied onto `posts_per_page`. `"0"` does not override.
3. When the request is an archive or a search, `posts_per_archive_page`
   is present, and it is not loosely equal to `0`, that value replaces
   `posts_per_page` (not int-cast yet).
4. When `nopaging` is missing, it becomes true if the filled
   `posts_per_page` is loosely equal to `-1`, otherwise false. A present
   `nopaging` is kept: PHP-truthy means no paging.
5. `posts_per_page` is then PHP `(int)`. Values less than `-1` become
   their absolute value. `0` becomes `1`. `-1` stays `-1`.

Feed overrides that rewrite `posts_per_page` and force paging are not
applied here.

## Not bound yet

Feed `posts_per_rss`, `comments_per_page`, and the `LIMIT` clause.
