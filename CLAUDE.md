# system_info_collector

Records how a computer is doing (CPU, memory, swap, network, disks, GPU) into one CSV file and turns it into live or single-file HTML charts. Commands: `collect`, `convert`, `session`. `README.md` documents usage, `CHANGELOG.md` the history.

## Where things are

- `crates/system_info_probe` data collection, `crates/system_info_collector` the binary (collect, serve, session), `crates/system_info_report` CSV to HTML report, `crates/system_info_bench` benchmarks, `vendor/plotly` vendored charting crate (not linted, not edited).
- `macos-service.sh` and `system-info-collector.service` service definitions, `.claude/skills/verify-session` a project skill for checking a recorded session.
- `README.md` what it is, for whom, quick start.
- `CHANGELOG.md` user visible changes per version.

## Docs

- `docs/ARCHITECTURE.md` modules, data flow and formats; read before touching more than one module.
- `docs/DECISIONS.md` design decisions with the reason for each, non-goals and open questions; read before changing the design.
- `docs/TODO.md` what is missing, to fix or to verify, grouped by area; read when picking the next task and update it in the same commit as the work.
- `docs/EXTERNAL_DEPS.md` problems in external projects, workarounds and their status; add an entry as soon as you hit one.
- `docs/COMPARISONS.md` feature matrix against similar applications or libraries, with exact versions.

## Workflow

Global rules apply. While editing run `just fix-noformat` and check only what the change touches; `just fix` and `just lint` before a commit. Lints come from `Cargo.toml` (suppress only with `#[expect(lint, reason = "...")]`).
