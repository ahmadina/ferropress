# Query vars `author__in` and `author__not_in`

How native crates fill author id lists after parse flags, before SQL.
Implemented by `crates/cms-query`
(`contracts/entries/query-author-ids.toml`). Provenance:
`wp-includes/class-wp-query.php` (`get_posts`) in the pinned reference
(inventory names only). User lookup, WHERE SQL, hooks and PHP-visible
names are not bound yet.

Each list is a sequence of byte strings, or absent (empty). They do not
set `is_author`.

## Fill from `author`

When the stored `author` string is not PHP-empty and does not loosely
equal `0`, it is split on commas and whitespace into PHP `(int)` ids,
unique and sorted. Positive ids are appended to `author__in` as-is.
Non-positive ids are appended to `author__not_in` as their absolute
value.

## Parse lists

`author__in` entries (including those appended above) are PHP `absint`,
then unique, then sorted numerically.

`author__not_in` entries are PHP `absint`, unique, then sorted. Duplicates
from the two sources are dropped.

Stored list values are those integers joined with commas. Empty stays
empty.

`author__not_in` winning over `author__in` in SQL is not applied here.

## Not bound yet

Author `WHERE`, nicename lookup, and combining with a singular query.
