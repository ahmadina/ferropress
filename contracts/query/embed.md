# Embed flag after parse

How native crates finish `is_embed` after the other request flags.
Implemented by `crates/cms-query` (`contracts/entries/query-embed.toml`).
Provenance: `wp-includes/class-wp-query.php` (`parse_query`) in the pinned
reference (inventory names only). SQL, hooks and PHP-visible names are not
bound yet.

The first embed flag is a nonempty `embed` key (`contracts/query/view.md`).
After 404 is resolved (`contracts/query/not-found.md`) that flag is kept
only when the request is also singular or a 404.

## Resolve

The public embed flag (`is_embed`) is true when:

1. The stored `embed` bytes are not empty (PHP `'' !=`, so `"0"` counts).
2. And the request is singular (`contracts/query/singular.md`) or a 404.

An embed on the blog index, an archive, or a search is therefore not
`is_embed`.

## Not bound yet

Non-scalar `embed`, oEmbed response bodies, and combining embed with
`page_on_front`.
