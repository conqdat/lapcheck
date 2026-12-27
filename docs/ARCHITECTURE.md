# Architecture

LapCheck is a Windows desktop application written in Rust with a Slint UI. The UI, inspection engines, scoring, and report generation all run in one process; there is no webview, JavaScript frontend, or bundled local server.

```mermaid
flowchart TD
    U[Slint UI\nui/views + ui/app.slint] --> C[Controller + AppState\nsrc/controller.rs, src/app_state.rs]
    C --> H[Automatic hardware probes\nsrc/hardware/]
    C --> I[Interactive checks\nsrc/interactive*, src/physical_controller.rs, src/ports_controller.rs]
    C --> S[Stress engine\nsrc/stress_test.rs + crates/stress]
    H --> R[Result models\nsrc/scan.rs, src/scan_view.rs, src/scan_format/]
    I --> R
    S --> R
    R --> SC[Scoring\nsrc/scoring/]
    SC --> RP[Report bundle\nsrc/report/model.rs]
    RP --> P[Report outputs\nPNG via tiny-skia/cosmic-text\nTXT / Copy]
    P --> C
    C --> U
```

## Main components

| Area | Location | Responsibility |
|---|---|---|
| UI | `ui/`, `src/ui_text.rs` | Slint window, light/dark themes, bilingual copy, home, scan, interactive views, report view |
| Controllers/state | `src/controller.rs`, `src/app_state.rs`, `src/*_controller.rs` | Handle UI callbacks, background tasks, module queue, progress and navigation |
| Hardware probes | `src/hardware/windows/` | Read Windows/WMI data: battery, storage/NVMe, devices, system, enterprise locks, ports, thermals, stress readings |
| Interactive checks | `src/interactive*`, `src/screen_auto.rs`, `src/screen_selfcheck.rs`, `src/physical_controller.rs` | Screen color self-check, keyboard hook, speaker/mic/camera guided flow, user confirmations |
| Stress | `src/stress_test.rs`, `crates/stress/` | CPU/RAM quick stress workers and progress sampling |
| Formatting | `src/scan_format/` | Human-readable summaries and details for each result module |
| Scoring | `src/scoring/` | Embedded weights, Status semantics, weighted score, 4.0 cap when Critical, coverage rules |
| Reports | `src/report/` | Report model, text/compact output, tiny-skia PNG renderer, masking, clipboard/file export |

## Scoring model

- Each module contributes indicators with a `Status`: Pass, Info, Warning, Critical, NeedsAdmin, Na, or Skipped.
- Only measured statuses (Pass, Warning, Critical) contribute to the score.
- If any module is Critical, the overall score is capped at 4.0/10.
- Fewer than three scored modules does not produce a numeric overall score; the report is marked insufficient.
- NeedsAdmin, Info, Na, and Not checked never count as Pass and do not contribute points.
- Coverage (for example `Checked 7/9`) is shown alongside the score so missing data is visible.

The embedded defaults live in `config/scoring.json`. See tests under `src/scoring/` for the exact rules.

## Report generation

`ReportBundle` is the boundary between inspection and presentation. The same data drives:

- the on-screen report;
- the 1200×1600 PNG rendered in pure Rust with `tiny-skia` and shaped by `cosmic-text`;
- plain-text and compact clipboard summaries;
- serial masking/redaction before output.

The Be Vietnam Pro fonts are embedded into the executable because report rendering must work offline and on machines without that font installed.

## Automation and safety boundaries

- Hardware and Windows-specific code is isolated under `src/hardware/windows/` and `src/media_audio/`.
- Interactive checks require explicit user confirmation for subjective results (what the user saw/heard). The app never auto-passes AV or manual checks.
- Missing permissions or unavailable firmware data surface as statuses such as `NeedsAdmin`/`Na`, not as healthy.
- Stress tests are time-boxed and opt-in; memory stress is a quick pattern check, not a full memory diagnostic.
- The build embeds the application icon through a Windows resource (`embed-resource`), supporting both MSVC (official CI) and GNU toolchains.

## Build and test layout

- `cargo test --locked` runs unit tests that do not require real hardware.
- `cargo run --locked --example demo_report -- <directory>` renders synthetic reports for documentation.
- Hardware-dependent smoke tests live in the private development workspace and are intentionally not required by public CI. See [VERIFICATION.md](VERIFICATION.md).
