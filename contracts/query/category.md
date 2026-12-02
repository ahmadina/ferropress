# Query vars `cat`, `category_name` and category id lists

How native crates read `cat`, `category_name`, `category__in`,
`category__not_in` and `category__and` after fill-and-parse, and when they
set the category-archive flag. Implemented by `crates/cms-query`
(`contracts/entries/query-category.toml`). Provenance:
`wp-includes/class-wp-query.php` (`fill_query_vars`, `parse_query`,
`parse_tax_query`) in the pinned reference (inventory names only). SQL,
hooks and PHP-visible names are not bound yet.

Each scalar is a string of bytes, or absent. The three list keys are
sequences of scalars (PHP arrays filled empty when missing).

The caller applies the flag only when no singular key claimed the query
(`contracts/query/singular.md`).

## Fill

An absent scalar is filled as empty bytes. An absent list is filled as an
empty list.

## Parse

A scalar `cat` keeps only ASCII digits, comma and minus, in order.
Missing bytes store empty.

When that filtered string is PHP-empty (`""` or `"0"`), it is stored as-is.
Otherwise the string is split on commas, each piece is PHP `(int)`, the
integers are sorted ascending, and the stored value is those integers
joined by commas. A zero from `"00"` therefore stores `0`.

`category_name` is stored as the supplied bytes when PHP-empty (`""` or
`"0"`). A PHP-nonempty name is stored as its last path segment
(`wp_basename`). Missing bytes store empty. Comma-splitting and slug
sanitizing happen later in the tax-query bag and are not bound here.

Each list entry is `absint` (PHP `(int)`, then the absolute value).
Duplicates are dropped and the ids are sorted. A one-element
`category__and` is moved onto `category__in` and `category__and` is
cleared. Stored list values are those integers joined by commas.

`get_query_var` after this parse returns those stored bytes.

## Category flag

The request is a category archive (`is_category`) when:

1. Any stored `cat` integer is greater than zero. A list of only zeros and
   negatives (`-1`, `-2,-3`) is not `is_category` from `cat` (`NOT IN`
   clauses do not set the flag).
2. Or the original `category_name` is not PHP-empty (`""` and `"0"`
   skip; `"00"`, whitespace, paths and other slugs count). A path whose
   last segment is `"0"` is still a category archive.
3. Or `category__in` is a nonempty list (operator `IN`, including a lone
   `0`).
4. Or `category__and` is a nonempty list after the one-element remap
   (operator `AND`).

`category__not_in` is operator `NOT IN` and does not set the flag.

## Not bound yet

Non-scalar `cat` or `category_name`, taxonomy SQL, and combining these
keys with a singular query.
