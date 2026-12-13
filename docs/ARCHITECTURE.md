# Architecture

Cargo workspace in `crates/` (the vendored plotly patch is in `vendor/plotly`, see `DECISIONS.md`).

| Crate | Role |
|---|---|
| `system_info_probe` | library: sampling of processes, CPU, memory, disks, network interfaces, GPUs and ping latency; turns sequences of `Snapshot`s into time series (`recording.rs`) |
| `system_info_report` | library: makes recordings readable - summaries, tables, CSV and JSON export, static SVG charts, interactive HTML (plotly) and repeated-run benchmarks |
| `system_info_collector` | the main binary: collects into a CSV file, serves the live dashboard, records sessions, converts CSV to HTML |
| `system_info_bench` | binary: runs programs repeatedly under measurement from a benchmark file (variants, a matrix of dimensions, metrics read from the output, services kept running around every run) |

## Data flow

1. `system_info_probe` samples the machine through per-platform backends (`backend/procfs.rs` on Linux, `gpu/` per vendor, `pci.rs` for device names from sysfs and `pci.ids`). `recording.rs` is pure (no I/O, no clocks), so the blocking and the tokio recorders produce identical recordings from identical snapshots.
2. `system_info_collector/src/collector/` runs the sampling workers; `workers/file_writer.rs` writes the one CSV file (`csv_compact.rs` leaves a cell empty when it equals the one in the row above). `session_recorder.rs` records every process on the machine for a bounded time, for diagnosing a problem happening right now.
3. `serving/` is the HTTP server of the live dashboard; `serving/session_service.rs` drives recordings requested from the browser, and `session_store.rs` is the shared on-disk home of recorded sessions, so the `session` command and the server read and write the same files.
4. `converting/` loads a CSV (`csv_file_loader.rs`) and builds the plotly figure (`ploty_creator.rs`) for the single-file HTML report.
5. `system_info_report` consumes recordings of the probe directly for the library use (`export.rs`: missing values are empty fields, never a sentinel such as `-1`; `series.rs`: the common ground of CSV export and charts; `html.rs`, `svg.rs`, `benchmark.rs`).

## Tests

- Integration tests run on real programs and the live machine: `system_info_probe/tests/` (process trees checked against the kernel's totals from `wait4`, a recording with every source of the platform), `system_info_report/tests/end_to_end.rs`, `system_info_bench/tests/cli.rs`.
- `system_info_collector/tests/embedded_files_are_committed.rs` guards against a file embedded with `include_str!` but never committed.
- The project skill `.claude/skills/verify-session` describes how to check a recorded session.
