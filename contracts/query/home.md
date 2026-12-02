# Home request flag

How native crates set `is_home` after the bound singular, archive, search,
view, probe and injected admin flags. Implemented by `crates/cms-query`
(`contracts/entries/query-home.toml`). Provenance:
`wp-includes/class-wp-query.php` (`parse_query`) in the pinned reference
(inventory names only). REST, 404, `page_on_front` and PHP-visible names
are not bound yet.

This flag is computed after the singular/archive split. A later 404 from
`error` does not clear it at this step.

## Resolve

The request is the blog index (`is_home`) when none of these already-bound
flags is true:

1. Singular (`is_singular`) (`contracts/query/singular.md`).
2. Archive (`is_archive`) (`contracts/query/archive.md`).
3. Search (`is_search`) (`contracts/query/search.md`).
4. Feed (`is_feed`) (`contracts/query/view.md`).
5. Trackback (`is_trackback`) (`contracts/query/view.md`).
6. Robots, favicon or sitemap (`contracts/query/probe.md`).
7. Admin (`is_admin`) (`contracts/query/admin.md`).

Paged, preview and embed do not suppress home. REST and 404 are treated
as unset.

An empty query is therefore `is_home`.

## Not bound yet

`wp_is_serving_rest_request`, `is_404` at this step, and correcting home
for `show_on_front` / `page_on_front` / `page_for_posts`.
