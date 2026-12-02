# Non-scalar already-bound query keys

How native crates parse a non-scalar value (array or object) for query
keys that already have a scalar parse. Implemented by `crates/cms-query`
(`contracts/entries/query-non-scalar.toml`). Provenance:
`wp-includes/class-wp-query.php` (`parse_query`) in the pinned reference
(inventory names only). Cat lists, feed/embed/preview/probe, type/status
lists, SQL, hooks and PHP-visible names are not bound here.

`parse()` still takes optional scalar bytes. Callers that already know a
key is non-scalar use `parse_non_scalar`.

## Integers wiped to zero

Non-scalar `page_id`, `year`, `monthnum`, `day`, `w`, `paged` and
`attachment_id` store `0`. Non-scalar `p` stores `0` and is a 404
(`error` = `404`), the same as a negative integer.

## Strings wiped empty

Non-scalar `m`, `author`, `pagename`, `name`, `title`, `hour`, `minute`,
`second` and `menu_order` store empty bytes. Non-scalar `s` is wiped
empty and is still a search (`isset` on the original query).

## Attachment remap skipped

Non-scalar `subpost` / `subpost_id` do not replace `attachment` /
`attachment_id`. Non-scalar `attachment_id` stores `0`.

## Not bound yet

Non-scalar `cat` (no `is_scalar` check), `taxonomy` / `term`, feed,
embed, preview, probe, and type/status lists (already parsed as lists).
