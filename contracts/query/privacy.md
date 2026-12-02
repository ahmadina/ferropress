# Privacy-policy page flag

How native crates set `is_privacy_policy` from a nonzero `page_id` and an
injected privacy-policy page option. Implemented by `crates/cms-query`
(`contracts/entries/query-privacy.toml`). Provenance:
`wp-includes/class-wp-query.php` (`parse_query`) in the pinned reference
(inventory names only). Pagename lookup, SQL, hooks and PHP-visible names
are not bound yet.

The option bytes are injected. This crate does not read the options store.

## Resolve

After front-page and posts-page corrections (`contracts/query/front.md`),
when the stored `page_id` is a nonzero integer and that integer loosely
equals the injected privacy-policy option (PHP `==`), `is_privacy_policy`
is true.

A zero `page_id` or a non-matching option is not the privacy-policy page.

Pagename matching through `queried_object` is SQL and is not bound.

## Not bound yet

Pagename path lookup and option-store I/O.
