# Comment-feed rewrite

How native crates rewrite a `comments-` prefix on `feed`, store
`withcomments`, and set `is_comment_feed`. Implemented by `crates/cms-query`
(`contracts/entries/query-comment-feed.toml`). Provenance:
`wp-includes/class-wp-query.php` (`parse_query`) in the pinned reference
(inventory names only). Feed SQL, admin, hooks and PHP-visible names are
not bound yet.

`feed` parse and `is_feed` are `contracts/query/view.md`. This rewrite runs
after those flags, still after the singular/archive split.

## Rewrite

`is_feed` is already true when the raw `feed` bytes were not empty. Then, if
those bytes contain the ASCII needle `comments-` (case-sensitive), every
non-overlapping occurrence is removed from the stored `feed`, and
`withcomments` is stored as `1`. That assignment replaces any earlier
`withcomments` value.

When the needle is absent, `withcomments` is stored as the supplied bytes
(no trim). Missing bytes store empty.

`get_query_var( 'feed' )` after this rewrite returns the stripped bytes.
`get_query_var( 'withcomments' )` returns the stored `withcomments`.

A raw value of `comments-` is therefore still a feed (`is_feed` was already
set) even though the stored `feed` is then empty.

## Comment-feed flag

`is_comment_feed` is true when `is_feed` is true and either:

1. The stored `withcomments` is PHP-nonempty (not empty and not `0`), or
2. `withoutcomments` is PHP-empty (missing, empty, or `0`) and the query is
   singular (`contracts/query/singular.md`).

A non-singular feed without `withcomments` is not a comment feed. An
explicit `withoutcomments` that is PHP-nonempty blocks the singular default.

After those rules, a posts page (`contracts/query/front.md`) clears
`is_comment_feed` unless the stored `withcomments` is PHP-nonempty. A
`comments-` rewrite stores `withcomments` as `1`, so those feeds stay
comment feeds on the posts page.

## Not bound yet

`is_admin`, feed SQL, and rewrite matching.
