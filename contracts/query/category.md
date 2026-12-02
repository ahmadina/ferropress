# Query var `cat`

How native crates read `cat` after fill-and-parse, and when they set the
category-archive flag. Implemented by `crates/cms-query`
(`contracts/entries/query-category.toml`). Provenance:
`wp-includes/class-wp-query.php` (`fill_query_vars`, `parse_query`,
`parse_tax_query`) in the pinned reference (inventory names only).
`category_name`, `category__in`, SQL, hooks and PHP-visible names are not
bound yet.

`cat` is a comma list of category ids. The raw value is a string of bytes,
or absent.

The caller applies the flag only when no singular key claimed the query
(`contracts/query/singular.md`).

## Fill

An absent `cat` is filled as empty bytes. Empty bytes are then parsed as
below.

## Parse

A scalar keeps only ASCII digits, comma and minus, in order. Missing bytes
store empty.

When that filtered string is PHP-empty (`""` or `"0"`), it is stored as-is
and is not a category archive.

Otherwise the string is split on commas, each piece is PHP `(int)`, the
integers are sorted ascending, and the stored value is those integers
joined by commas. A zero from `"00"` therefore stores `0`.

`get_query_var( 'cat' )` after this parse returns those stored bytes.

## Category flag

The request is a category archive (`is_category`) when any stored integer
is greater than zero. A list of only zeros and negatives (`-1`, `-2,-3`)
is not `is_category` (`NOT IN` clauses do not set the flag).

## Not bound yet

Non-scalar `cat`, `category_name`, `category__in` / `category__not_in` /
`category__and`, taxonomy SQL, and combining `cat` with a singular query.
