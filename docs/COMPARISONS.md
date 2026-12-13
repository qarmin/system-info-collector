# Comparisons

Versions are the newest stable release at the time of writing (GitHub releases, local package for sysstat). "us" is system_info_collector 0.8.0.

### Netdata v2.13.0

| Feature | us | Netdata |
|---|---|---|
| Live dashboard in a browser | yes | yes |
| Single binary, no database, agent or account | yes | no, an agent with its own time-series database |
| Storage | yes, one CSV | no, own database, long retention |
| Self-contained HTML report of a recording | yes | no |
| Per-process CPU and memory by name pattern | yes | yes, application groups |
| GPU (NVIDIA, AMD, Intel, Apple) | yes | partial, NVIDIA through a collector plugin, others limited |
| Ping latency and loss | yes | yes |
| Alerts and notifications | no | yes |
| Hundreds of other collectors (services, containers, applications) | no | yes |
| Multiple machines in one view | no | yes |
| Windows | yes | partial, since 2.x with a separate agent |

### Glances 5.0.0

| Feature | us | Glances |
|---|---|---|
| Live view | yes, browser | yes, terminal, browser and API |
| Recording to a file | yes, CSV with a fixed set of columns | yes, `--export csv` and many other exporters |
| Self-contained HTML report | yes | no |
| Process list | partial, `session` records every process for a limited time | yes, live sortable list |
| GPU | yes, NVML, sysfs and IOKit | partial, NVIDIA and AMD through plugins |
| Disk busy, disk throughput, ping | yes | partial, I/O rates yes, `%util` and ping through plugins |
| Runtime dependencies | yes, none (one binary) | partial, Python and optional packages |
| Alerts | no | yes, thresholds with actions |
| Containers, sensors, many plugins | no | yes |

### btop 1.4.8

| Feature | us | btop |
|---|---|---|
| Live view | yes, browser | yes, terminal |
| Recording and history after the run | yes | no |
| Report that can be opened later | yes | no |
| Process list with kill and signals | no | yes |
| GPU | yes | yes, NVIDIA, AMD, Intel on Linux |
| Network and disk charts | yes | yes |
| Remote viewing (a headless machine) | yes, dashboard served over HTTP | partial, over ssh in a terminal |

### sysstat 12.7.7 (`sar`)

| Feature | us | sar |
|---|---|---|
| Continuous recording as a service | yes, service files shipped | yes, `sadc` from cron or a systemd timer |
| Output | yes, CSV and HTML charts | partial, binary files, `sadf` exports CSV, JSON and others; no charts |
| Live dashboard | yes | no |
| GPU | yes | no |
| Per-process recording | yes, `session` and named processes | partial, `pidstat` |
| Platforms | yes, Linux, macOS, Windows | partial, Linux only |
| Selecting metrics | yes, `-m` list | yes, many more kernel counters |
