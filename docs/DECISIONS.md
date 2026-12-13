# Decisions

## Goals

- A small, fast tool that records CPU, memory, swap, network, disks and GPU into one CSV and turns it into charts: live in a browser or as one HTML file.
- Nothing else is needed: no database, agent, account or server; no internet access at runtime.

## Design

- Crates by responsibility: `system_info_probe` (collection), `system_info_collector` (binary: collect, serve, session), `system_info_report` (CSV to HTML), `system_info_bench`.
- One CSV is the only storage format, so sessions can be inspected and archived with ordinary tools.
- The dashboard is served by the binary itself and all assets are embedded.
- `vendor/plotly` is a local patch of the upstream crate that adds axes 9-14 to `Layout` (upstream stops at 8) so the report can have more than 8 chart rows. It is not linted and not edited otherwise; drop it when upstream supports more axes.
- Service definitions (`macos-service.sh`, `system-info-collector.service`) are shipped so the collector can run as a background service.
