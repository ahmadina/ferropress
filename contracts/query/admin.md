# Admin request flag

How native crates set `is_admin` from an injected admin-request mark, and
how that flag blocks `is_home`. Implemented by `crates/cms-query`
(`contracts/entries/query-admin.toml`). Provenance:
`wp-includes/class-wp-query.php` (`parse_query`) and
`wp-includes/load.php` (`is_admin`) in the pinned reference (inventory
names only). Admin screens, SQL, hooks and PHP-visible names are not
bound yet.

The admin mark is injected. This crate does not inspect the request path.

## Resolve

A true injected mark sets `is_admin`. A false mark does not.

`is_home` is false when `is_admin` is true (`contracts/query/home.md`).

## Not bound yet

Admin screens, REST serving, and combining admin with a 404.
