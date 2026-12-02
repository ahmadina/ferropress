# Query var `menu_order`

How native crates read `menu_order` after fill-and-parse. Implemented by
`crates/cms-query` (`contracts/entries/query-menu.toml`). Provenance:
`wp-includes/class-wp-query.php` (`fill_query_vars`, `parse_query`) in the
pinned reference (inventory names only). Posts-bag SQL, hooks and
PHP-visible names are not bound yet.

`menu_order` is a string of bytes, or absent. It does not set a request
flag.

## Fill

An absent `menu_order` is filled as empty bytes. Empty bytes are then
parsed as below.

## Parse

A scalar that is not empty bytes is stored as `absint` (PHP `(int)`, then
the absolute value) in decimal. Empty bytes, including a missing key, stay
empty. `"0"` is not empty and stores `0`.

`get_query_var( 'menu_order' )` after this parse returns those stored
bytes.

## Not bound yet

Non-scalar `menu_order`, and using the stored order as a posts-bag
`WHERE`.
