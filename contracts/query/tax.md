# Query vars `taxonomy`, `term` and `tax_query` clauses

How native crates read `taxonomy`, `term`, first-order `tax_query`
clauses, first-order nested groups and injected registered taxonomy
`query_var` keys after fill-and-parse, and when they set taxonomy-archive
flags. Implemented by `crates/cms-query` (`contracts/entries/query-tax.toml`).
Provenance: `wp-includes/class-wp-query.php` (`parse_tax_query`,
`parse_query`) and `wp-includes/class-wp-tax-query.php` in the pinned
reference (inventory names only). SQL, hooks and PHP-visible names are
not bound yet.

Each scalar is a string of bytes, or absent. These keys are not filled
when missing; a missing key is treated as empty.

The caller applies the flags only when no singular key claimed the query
(`contracts/query/singular.md`).

## Parse

A scalar `taxonomy` / `term` is stored as those bytes, with no trim.
Missing bytes store empty. Slug sanitizing happens later in the tax-query
bag and is not bound here.

`get_query_var` after this parse returns those stored bytes.

A first-order clause has a taxonomy and an optional operator. A missing
operator is `IN`. First-order nested groups are present in the list but
do not set flags; their children are not applied. `relation` keys are
not bound.

## Flags

From `taxonomy`+`term`, both keys must be PHP-nonempty (`""` and `"0"`
skip). Then:

1. Stored `taxonomy` bytes `category` set `is_category` (not `is_tax`).
2. Stored `taxonomy` bytes `post_tag` set `is_tag` (not `is_tax`).
3. Any other nonempty pair sets `is_tax`.

The switch is byte-exact. `Category` is `is_tax`, not `is_category`.

From each first-order clause, operator `NOT IN` (exact bytes) does not set
a flag. Any other operator, including a missing operator, then:

1. Taxonomy `category` sets `is_category`.
2. Taxonomy `post_tag` sets `is_tag`.
3. Any other taxonomy, including empty bytes, sets `is_tax`.

These flags combine. A category clause and a tag clause can both be true.

Registered taxonomy rows are injected. This crate does not look up type
objects. Each row has a taxonomy name, a `query_var` name, and an optional
looked-up value. Exact taxonomy bytes `post_tag` are skipped (the `tag`
keys own that archive). PHP-empty `query_var` bytes or PHP-empty values
do not set a flag. A nonempty original value is treated as an `IN` clause
for that taxonomy name, so `category` sets `is_category` and any other
name sets `is_tax`. When the taxonomy rewrite is hierarchical, the stored
query-var bytes are the last path segment; the flag still follows the
original nonempty check. Term explode and slug sanitizing are not bound.

## Not bound yet

Non-scalar `taxonomy` / `term`, slug sanitizing, taxonomy SQL, and
combining these keys with a singular query.
