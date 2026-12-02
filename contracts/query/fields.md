# Query var `fields`

How native crates read `fields` after fill, before assembling SELECT.
Implemented by `crates/cms-query` (`contracts/entries/query-fields.toml`).
Provenance: `wp-includes/class-wp-query.php` (`fill_query_vars`,
`get_posts`) in the pinned reference (inventory names only). SELECT SQL,
hooks and PHP-visible names are not bound yet.

`fields` is a string of bytes, or absent. It does not set a request flag.

## Fill

An absent `fields` is filled as empty bytes.

## Parse

The stored query var:

- Empty bytes, including a missing key, become `all`.
- Any other scalar is stored as-is, including `ids`, `id=>parent`, and
  unknown values.

The SELECT shape:

- Stored `ids` selects only the post id.
- Stored `id=>parent` selects id and parent.
- Empty (now `all`) and every other value select the full row.

The match is exact bytes, not case-folded.

## Not bound yet

Emitting the SELECT list SQL.
