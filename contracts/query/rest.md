# REST main-query home suppression

How native crates suppress `is_home` when an injected REST request is
serving the main query. Implemented by `crates/cms-query`
(`contracts/entries/query-rest.toml`). Provenance:
`wp-includes/class-wp-query.php` (`parse_query`) and
`wp-includes/rest-api.php` (`wp_is_serving_rest_request`) in the pinned
reference (inventory names only). REST routing, SQL, hooks and
PHP-visible names are not bound yet.

The serving and main-query marks are injected. This crate does not inspect
the request path.

## Resolve

Home is blocked when both injected marks are true: the request is serving
REST, and this query is the main query (`contracts/query/home.md`).

Either mark alone leaves home unchanged.

## Not bound yet

REST routing, combining REST with a 404, and PHP-visible REST names.
