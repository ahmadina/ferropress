# Query vars `taxonomy` and `term`

How native crates read `taxonomy` and `term` after fill-and-parse, and when
they set the custom-taxonomy archive flag. Implemented by `crates/cms-query`
(`contracts/entries/query-tax.toml`). Provenance:
`wp-includes/class-wp-query.php` (`parse_tax_query`, `parse_query`) in the
pinned reference (inventory names only). `tax_query` arrays, SQL, hooks and
PHP-visible names are not bound yet.

Each raw value is a string of bytes, or absent. These keys are not filled
when missing; a missing key is treated as empty.

The caller applies the flag only when no singular key claimed the query
(`contracts/query/singular.md`).

## Parse

A scalar is stored as those bytes, with no trim. Missing bytes store empty.
Slug sanitizing happens later in the tax-query bag and is not bound here.

`get_query_var` after this parse returns those stored bytes.

## Flags

Both keys must be PHP-nonempty (`""` and `"0"` skip). Then:

1. Stored `taxonomy` bytes `category` set `is_category` (not `is_tax`).
2. Stored `taxonomy` bytes `post_tag` set `is_tag` (not `is_tax`).
3. Any other nonempty pair sets `is_tax`.

The switch is byte-exact. `Category` is `is_tax`, not `is_category`.

## Not bound yet

Non-scalar values, `tax_query` arrays, registered-taxonomy query vars,
slug sanitizing, taxonomy SQL, and combining these keys with a singular
query.
