<div align="center">

# Gnomeify Windoes

**A personalized Windows desktop with lightweight widgets and website-level digital wellbeing.**

A community fork of [Windows All-in-One Utility](https://github.com/rafatahmed210907/desktopsoftware-claude), maintained by [DJDadaisdanger](https://github.com/DJDadaisdanger).

[![Windows](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D4?style=flat-square)](https://github.com/DJDadaisdanger/gnomeify-windoes)
[![Rust](https://img.shields.io/badge/widget-Rust-dea584?style=flat-square)](vendor/smooth)
[![Build widgets](https://github.com/DJDadaisdanger/gnomeify-windoes/actions/workflows/build-widgets.yml/badge.svg?branch=feature%2Fwebsite-screen-time)](https://github.com/DJDadaisdanger/gnomeify-windoes/actions/workflows/build-widgets.yml)

</div>

> [!IMPORTANT]
> **This is a fork, not an original implementation of the entire desktop utility.** The existing desktop shell, taskbar, Start menu, system tools, and most widgets come from the upstream project and its bundled Smooth subsystem. This fork currently focuses on improving the screen-time experience. See [What changed in this fork](#what-changed-in-this-fork).

## What changed in this fork

The changes below were developed on the `feature/website-screen-time` branch. They are distinct from the functionality already available upstream.

| Area | This fork adds or changes | Status |
| --- | --- | --- |
| Website tracking | Records time attributed to the foreground Chrome website, grouped by hostname | Implemented; runtime-tested on one Windows PC |
| Screen-time interface | Expandable Chrome entry within the existing app-usage list | Implemented |
| Website breakdown | Domain names and durations shown beneath Chrome | Implemented |
| Usage visualization | Horizontal bars scaled relative to the most-used recorded website | Implemented |
| Data integration | Builds on the existing daily screen-time store and idle-aware app tracking | Implemented |
| Build pipeline | Dedicated Windows GitHub Actions job to compile and upload only `utility-widgets.exe` | Implemented; build passed |

The current website view is intentionally lightweight: no browser-engine dashboard, no charting library, and no new animated effects.

### What it looks like

The screen-time widget keeps the existing weekly overview and app totals. Expand **Google Chrome** to see tracked hostnames, their durations, and proportional usage bars without leaving the screen-time panel.

> Screenshot pending: the repository does not yet include a committed screenshot of the modified screen-time widget. Existing images in `assets/screenshots/` depict upstream functionality unless explicitly labeled otherwise.

## How website tracking works

- Tracks the foreground Chrome website while the existing screen-time tracker considers the machine active.
- Aggregates usage by hostname (for example, `chatgpt.com` or `web.whatsapp.com`), not by individual page title.
- Stores usage locally as part of the screen-time experience.
- Displays site duration and a relative usage bar in the native Rust widget.

**Accuracy limitations:** This is sampled activity tracking, not a perfect accounting of every tab switch. Short visits may be missed; UI Automation can fail depending on Chrome state and accessibility behavior. Chrome's full app total may be much larger than the sum of attributed sites, particularly for time recorded before this feature was enabled. The feature does not reconstruct past website usage. Incognito/private-window exclusion is not guaranteed; do not rely on it for privacy-sensitive browsing.

## What I did *not* build

Credit matters. The following features existed in the upstream project or its bundled Smooth widget code before this fork:

- Desktop shell, floating taskbar, Start menu, app launcher, window management, and system tray.
- Original screen-time tracking by application and the weekly activity chart.
- CPU, GPU, RAM, network, battery, and other desktop widgets.
- Cleaning, debloating, driver utilities, process management, disk analysis, and the main Tauri application.
- The underlying Rust rendering, platform integration, settings system, and most UI components.

The project's name and visual direction do **not** mean this is affiliated with GNOME or that GNOME Shell has been ported to Windows.

## Repository layout

```text
.github/workflows/build-widgets.yml   # Fork-specific widget build
vendor/smooth/crates/core/            # Screen-time data model
vendor/smooth/crates/shell/           # Native widget and UI
vendor/smooth/crates/shell/src/website_time.rs  # Chrome website tracking
crates/                               # Upstream application crates
frontend/                             # Upstream Tauri frontend
```

## Build the custom widget

The widget is compiled independently from the full application. You do not need to build the Tauri frontend for this task.

**Local Windows build** (Rust MSVC toolchain, Visual C++ Build Tools and Windows SDK required):

```powershell
cargo build --release --locked -p smooth-shell --manifest-path vendor/smooth/Cargo.toml
```

Output: `vendor/smooth/target/release/smooth.exe`. The release workflow packages this as `utility-widgets.exe`.

**Remote build:** Push changes to `feature/website-screen-time` or run **Build Custom Widgets** through GitHub Actions. The workflow uploads the widget executable and a SHA-256 hash file as an artifact. Artifacts are test builds, not signed public releases.

> [!WARNING]
> **Back up your installed `utility-widgets.exe` and widget settings before testing.** A successful build does not guarantee compatibility with your installed version or its configuration. Testing a rebuilt widget against an existing desktop setup has previously changed the displayed taskbar/widget arrangement. Do not overwrite a working installation without a rollback plan.

## Project status and roadmap

**Current:** Chrome hostname tracking, inline website breakdown, relative bars, and a standalone widget build workflow.

**Possible future work (not implemented):** Website favicons, more browser support, better attribution of unknown Chrome time, optional privacy controls, and stronger configuration compatibility tests. No pie/donut chart is currently planned.

## Upstream, credits, and licenses

This repository is derived from **[Windows All-in-One Utility](https://github.com/rafatahmed210907/desktopsoftware-claude)** by **[rafatahmed210907](https://github.com/rafatahmed210907)** and its contributors. The bundled **Smooth** subsystem has its own contributors and license.

- Main repository: see [`LICENSE`](LICENSE) (Apache-2.0).
- Bundled `vendor/smooth` workspace: GPL-3.0-only as declared in its Cargo workspace.
- Original project documentation and history remain in this repository.

Retain all upstream copyright and license notices when redistributing or modifying the code. The fork's additions do not change the licenses of upstream components.

## Contributing

Issues and focused pull requests are welcome, particularly for website-tracking accuracy, configuration compatibility, accessibility, and low-resource Windows hardware. Please include the Windows version, app/widget version, reproduction steps, and whether the issue occurs with the upstream build.

---

Maintained as **Gnomeify Windoes** by **[DJDadaisdanger](https://github.com/DJDadaisdanger)**. Built on the work of the original Windows All-in-One Utility and Smooth contributors.
