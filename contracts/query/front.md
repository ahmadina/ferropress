# Front page and posts page

How native crates correct `is_home` / `is_page` from injected reading
settings after the bound home flag. Implemented by `crates/cms-query`
(`contracts/entries/query-front.toml`). Provenance:
`wp-includes/class-wp-query.php` (`parse_query`, `is_front_page`) in the
pinned reference (inventory names only). `queried_object` loads, SQL,
hooks and PHP-visible names are not bound yet.

Option bytes are injected. This crate does not read the options store.

## Front page

When `is_home` is already true, `show_on_front` is the exact bytes `page`,
`page_on_front` is a nonempty string (PHP boolean, so `"0"` counts), and
the original query keys are empty or only `preview`, `page`, `paged` and
`cpage` (empty `pagename` and `embed` already dropped by the caller):

1. `is_page` becomes true.
2. `is_home` becomes false.
3. `page_id` becomes `absint` of `page_on_front`.

## Posts page

Then, when `page_id` is a nonzero integer, `show_on_front` is `page`, and
`page_for_posts` loosely equals that `page_id` (PHP `==`):

1. `is_page` becomes false.
2. `is_home` becomes true.
3. `is_posts_page` becomes true.

Pagename lookup of the posts page is not bound.

## Front-page flag

`is_front_page` is true when:

1. `show_on_front` is `posts` and `is_home` is true, or
2. `show_on_front` is `page`, `page_on_front` is nonempty, `is_page` is
   true, and `page_id` loosely equals `page_on_front`.

Title, slug and path matching inside `is_page( $id )` are not bound.

Privacy-policy uses the corrected `page_id` (`contracts/query/privacy.md`).

## Static-front paging

When the static-front correction above runs and `paged` is a nonzero
integer, that integer is copied onto `page` and `paged` is dropped
(stored as 0). A `paged` of 1 is copied even though `is_paged` requires
a value greater than 1 (`contracts/query/view.md`). `is_paged` itself is
not recomputed here.

When the static-front correction does not run, `page` and `paged` are
kept as supplied.

## Not bound yet

`queried_object` from pagename and option-store I/O.
