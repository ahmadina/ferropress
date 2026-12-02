# Query vars `feed`, `embed`, `tb` and `paged`

How native crates read `feed`, `embed`, `tb` and `paged` after fill-and-parse,
and which request flags they set. Implemented by `crates/cms-query`
(`contracts/entries/query-view.toml`). Provenance:
`wp-includes/class-wp-query.php` (`fill_query_vars`, `parse_query`) in the
pinned reference (inventory names only). Comment-feed rewriting, admin,
SQL, hooks and PHP-visible names are not bound yet. Preview is
`contracts/query/preview.md`.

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
`0` are not empty.

`is_paged` is true when the stored `paged` integer is greater than 1. `0`
and `1` are not paged.

## Not bound yet

`comments-` prefixes on `feed`, `withcomments` / `withoutcomments`,
`is_comment_feed`, `is_admin`, feed SQL, and rewrite matching.
