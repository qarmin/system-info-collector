# TODO

## Lints to fix gradually

These clippy lints are set to `allow` in `Cargo.toml` because they fire in code that predates the lint set. Fix the sites, then delete the line from the list (counts are from the time of adoption).

- `indexing_slicing`: 63 sites
- `format_collect`: 9 sites
- `string_slice`: 3 sites
- `implicit_hasher`: 3 sites
