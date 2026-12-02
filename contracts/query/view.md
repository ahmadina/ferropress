# Query vars `feed`, `embed`, `tb` and `paged`

How native crates read `feed`, `embed`, `tb` and `paged` after fill-and-parse,
and which request flags they set. Implemented by `crates/cms-query`
(`contracts/entries/query-view.toml`). Provenance:
`wp-includes/class-wp-query.php` (`fill_query_vars`, `parse_query`) in the
pinned reference (inventory names only). Admin, SQL, hooks and PHP-visible
names are not bound yet. Preview is `contracts/query/preview.md`.
Comment-feed rewriting is `contracts/query/comment-feed.md`.

Each raw value is a string of bytes, or absent.

These flags run after the singular/archive split. A singular key does not
suppress them (`contracts/query/singular.md`).

## Fill

An absent key is filled as empty bytes. Empty bytes are then parsed as below.

## Parse

`feed`, `embed` and `tb` are stored as the supplied bytes, with no trim.
Missing bytes store empty.

`paged` is stored as `absint`: PHP `(int)` then the absolute value. Missing
or empty bytes store `0`.

`get_query_var` after this parse returns those stored values.

## Flags

A stored `feed`, `embed` or `tb` that is not empty (PHP `'' !=` the stored
bytes) sets `is_feed`, `is_embed` or `is_trackback` respectively. The bytes
`0` are not empty. `is_feed` is recorded from the raw `feed` bytes before
any `comments-` rewrite (`contracts/query/comment-feed.md`).

`is_paged` is true when the stored `paged` integer is greater than 1. `0`
and `1` are not paged.

The first `is_embed` assignment is this nonempty check. After 404 is
resolved it is kept only when the query is singular or a 404
(`contracts/query/embed.md`).

## Not bound yet

`is_admin`, feed SQL, and rewrite matching.
