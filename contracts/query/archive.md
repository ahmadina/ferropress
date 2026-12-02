# Archive request flag

How native crates set `is_archive` after the bound date, author, category,
tag, taxonomy and post-type archive flags. Implemented by `crates/cms-query`
(`contracts/entries/query-archive.toml`). Provenance:
`wp-includes/class-wp-query.php` (`parse_query`) in the pinned reference
(inventory names only). SQL, hooks and PHP-visible names are not bound
yet.

The caller applies this flag only when no singular key claimed the query
(`contracts/query/singular.md`).

## Resolve

The request is an archive (`is_archive`) when any of these already-bound
flags is true:

1. Date (`is_date`, including time-only and week-only)
   (`contracts/query/date.md`, `contracts/query/time.md`).
2. Author (`is_author`) (`contracts/query/author.md`).
3. Category (`is_category`) from `cat` / `category_name`
   (`contracts/query/category.md`) or from `taxonomy`=`category`
   (`contracts/query/tax.md`).
4. Tag (`is_tag`) from `tag` / `tag_id` (`contracts/query/tag.md`) or from
   `taxonomy`=`post_tag` (`contracts/query/tax.md`).
5. Custom taxonomy (`is_tax`) (`contracts/query/tax.md`).
6. Post-type archive (`is_post_type_archive`)
   (`contracts/query/type-archive.md`).

A 404 from an invalid calendar does not by itself make an archive.

## Not bound yet

Combining archive with a singular query.
