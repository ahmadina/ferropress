# Query var `preview`

How native crates read the `preview` query var after fill-and-parse, and
when they set the preview flag. Implemented by `crates/cms-query`
(`contracts/entries/query-preview.toml`). Provenance:
`wp-includes/class-wp-query.php` (`fill_query_vars`, `parse_query`) in the
pinned reference (inventory names only). Admin context, capability checks,
SQL, hooks and PHP-visible names are not bound yet.

`preview` marks a write-screen preview. The raw value is a string of bytes,
or absent.

## Fill

An absent `preview` is filled as empty bytes. Empty bytes are then parsed as
below.

## Parse

A scalar is stored as those bytes, with no trim. Missing bytes store empty.

`get_query_var( 'preview' )` after this parse returns those stored bytes.

## Preview flag

This flag runs after the singular/archive split. A singular key does not
suppress it (`contracts/query/singular.md`).

The request is a preview (`is_preview`) when the stored bytes are not empty
(PHP `'' !=` the stored bytes). The bytes `0` are not empty.

## Not bound yet

Non-scalar `preview`, `is_admin`, current-user capability checks, and
combining preview with unpublished posts.
