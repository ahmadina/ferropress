# Query vars `robots`, `favicon` and `sitemap`

How native crates read `robots`, `favicon` and `sitemap` after fill-and-parse,
and which request flags they set. Implemented by `crates/cms-query`
(`contracts/entries/query-probe.toml`). Provenance:
`wp-includes/class-wp-query.php` (`parse_query`) in the pinned reference
(inventory names only). Sitemap XML, robots.txt output, SQL, hooks and
PHP-visible names are not bound yet.

Each raw value is a string of bytes, or absent. These keys are not filled
as empty in `fill_query_vars`; an absent key is treated as empty for flags.

These flags run at the start of `parse_query`, before `p` and before the
singular/archive split.

## Parse

A scalar is stored as those bytes, with no trim. Missing bytes store empty.

`get_query_var` after this parse returns those stored bytes.

## Flags

PHP `empty` decides each key: missing, empty bytes, and the bytes `0` are
empty. Any other bytes, including `00` and a space, are nonempty.

First nonempty key wins:

1. `robots` → `is_robots`
2. else `favicon` → `is_favicon`
3. else `sitemap` → `is_sitemap`

A later nonempty key does not set its flag when an earlier one already won.

## Not bound yet

Non-scalar values, robots.txt / favicon / sitemap bodies, and `is_home`.
