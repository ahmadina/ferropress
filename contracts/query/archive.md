# Archive request flag

How native crates set `is_archive` after the bound date, author, category
and tag flags. Implemented by `crates/cms-query`
(`contracts/entries/query-archive.toml`). Provenance:
`wp-includes/class-wp-query.php` (`parse_query`) in the pinned reference
(inventory names only). Post-type archives, `is_tax`, SQL, hooks and
PHP-visible names are not bound yet.

The caller applies this flag only when no singular key claimed the query
(`contracts/query/singular.md`).

## Resolve

The request is an archive (`is_archive`) when any of these already-bound
flags is true:

1. Date (`is_date`, including time-only and week-only)
   (`contracts/query/date.md`, `contracts/query/time.md`).
2. Author (`is_author`) (`contracts/query/author.md`).
3. Category (`is_category`) (`contracts/query/category.md`).
4. Tag (`is_tag`) (`contracts/query/tag.md`).

A 404 from an invalid calendar does not by itself make an archive.

## Not bound yet

`is_post_type_archive` (`get_post_type_object` / `has_archive`), `is_tax`
from custom taxonomies, and combining archive with a singular query.
