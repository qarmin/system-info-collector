# External dependencies

## plotly 0.14.1 (`plotly` crate): `Layout` stops at axis 8

- What is wrong: `Layout` has fields `xaxis` to `xaxis8` (and the same for `yaxis` and `zaxis`), so a figure cannot have more than 8 chart rows sharing a time axis.
- Needed here: the exported HTML report draws more than 8 rows.
- Workaround: `vendor/plotly` is a local copy that adds `xaxis9` to `xaxis14`, `yaxis9` to `yaxis14` and `zaxis9` to `zaxis14` (diff in `vendor/plotly/src/layout/mod.rs`); the workspace `Cargo.toml` points the dependency at it.
- Status: to report (support for an arbitrary number of axes, or more fields), then drop `vendor/plotly`.
