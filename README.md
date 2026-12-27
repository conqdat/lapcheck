<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/brand/lapcheck-logo-on-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/brand/lapcheck-logo-primary.png">
    <img src="docs/assets/brand/lapcheck-logo-primary.png" alt="LapCheck — laptop inspection with a check mark" width="510">
  </picture>

  <h3>Know before you buy.</h3>
  <p><strong>Offline used-laptop inspection for Windows.</strong><br>
  No account. No telemetry. No upload.</p>

  [![CI](https://github.com/conqdat/lapcheck/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/conqdat/lapcheck/actions/workflows/ci.yml)
  [![Latest release](https://img.shields.io/github/v/release/conqdat/lapcheck?display_name=tag&sort=semver)](https://github.com/conqdat/lapcheck/releases/latest)
  [![License: GPL-3.0-only](https://img.shields.io/badge/license-GPL--3.0--only-0C8E78)](LICENSE)
  [![Windows 11 x64](https://img.shields.io/badge/platform-Windows%2011%20x64-142B27)](#requirements)

  [**Download**](https://github.com/conqdat/lapcheck/releases/latest) · [Demo video](#demo) · [Privacy](docs/PRIVACY.md) · [Tiếng Việt](README.vi.md)
</div>

---

![LapCheck home screen in English, light theme](docs/assets/screenshots/home-en.png)

LapCheck is a portable Windows desktop app for inspecting a used laptop before you buy it. It combines automated hardware checks with guided interactive checks and turns the results into a clear, weighted report.

Built with Rust and Slint in pure Rust. Everything runs locally: the app does not include an account system, telemetry, cloud service, or network sync.

> [!IMPORTANT]
> **Project status: early public preview (v0.1.0).** The main flows work end to end, but hardware coverage is still limited and the app has not been independently audited. LapCheck is a decision-support tool, not a guarantee and not a replacement for a professional inspection.

## Why LapCheck?

- **Offline by design** — checks run on the laptop being inspected; reports stay on your machine.
- **A real workflow, not a list of specs** — Quick and Full presets, automatic checks, guided checks that need a human, and a final report.
- **Nine inspection areas** — hardware and enterprise locks, battery, storage, devices, display, input, speakers/mic/webcam, stress and thermals, ports.
- **A report you can act on** — score out of 10, worst status, coverage, per-module results, unchecked items, and suggested next steps.
- **Portable** — one executable; no installer and no separate runtime or assets folder.
- **Bilingual UI** — English and Vietnamese, with light and dark themes.
- **Serial masking on by default** — exports mask the serial unless you explicitly turn masking off.

## Demo

Two 12-second vertical guides (1080×1920, 30 fps) with original music and sound effects:

| English | Tiếng Việt |
|:---:|:---:|
| [![Watch the English demo](docs/media/lapcheck-guide-cover-en.jpg)](docs/media/lapcheck-guide-1080x1920-en.mp4) | [![Xem video tiếng Việt](docs/media/lapcheck-guide-cover-vi.jpg)](docs/media/lapcheck-guide-1080x1920-vi.mp4) |

## What it checks

| Module | What LapCheck looks at | How it runs |
|---|---|---|
| Hardware & enterprise locks | CPU, RAM, GPU, operating system, serial/model, MDM/Autopilot/Absolute signs | Automatic; some fields need Administrator |
| Battery | Batteries reported by Windows, design/current capacity, health, cycle count, power rate | Automatic |
| Storage | Drive health, wear/temperature where available, media errors, quick read/write speed sample | Automatic |
| Problem devices, Wi-Fi, Bluetooth | Devices with problems and visible wireless/Bluetooth devices | Automatic |
| Display & touch | Color self-check and an interactive confirmation for touch/dead pixels | Interactive, with automatic capture assistance |
| Keyboard & touchpad | Simulated key events via a keyboard hook plus guided manual confirmation | Automatic + interactive |
| Speakers, mic, webcam | A guided speaker sweep, three-second microphone recording/playback, and camera preview; you confirm what you actually heard/saw | Guided; never auto-passes |
| Stress test & thermals | CPU load, a quick RAM pattern check up to 1 GB, load/performance/frequency, ACPI thermal readings where available | Timed, opt-in; some readings need Administrator |
| Ports | Currently connected chargers, USB devices, and USB4/Type-C controllers | Automatic; it does not prove every physical port works |

**Quick check** selects six essential modules. **Full check** selects all nine. Modules that were not run stay **Not checked** and do not contribute to the score.

## Quick start

1. Open [Releases](https://github.com/conqdat/lapcheck/releases/latest) and download `LapCheck-v0.1.0-windows-x64-portable.zip`.
2. Check the SHA-256 from `SHA256SUMS.txt` (see below).
3. Extract the ZIP and run `LapCheck.exe`. No installation is required.
4. Choose **Quick check** or **Full check**, review the selected modules, then press **Start check**.
5. When the report opens, review the results and export it as PNG or TXT, or copy a short summary.

Verify the download in PowerShell:

```powershell
Get-FileHash .\LapCheck-v0.1.0-windows-x64-portable.zip -Algorithm SHA256
```

> [!NOTE]
> Release builds are currently **not Authenticode-signed**. Windows SmartScreen may warn about an unknown publisher. The SHA-256 file lets you verify the download came from this repository. Do not disable your security software to run LapCheck.

## Privacy

- No account, advertising, analytics, telemetry, or cloud backend.
- The application reads hardware and OS data locally. It does not upload it.
- Serial numbers are masked in generated reports by default.
- Speaker/mic/camera checks are local and user-confirmed. Microphone audio is not saved to a file.
- Report exports are written only where you choose, or copied to the clipboard when you press Copy.

Read [docs/PRIVACY.md](docs/PRIVACY.md) for the data-flow details.

## Screenshots

| Home — light | Home — dark |
|---|---|
| ![Home light](docs/assets/screenshots/home-light.png) | ![Home dark](docs/assets/screenshots/home-dark.png) |

<p align="center">
  <img src="docs/assets/screenshots/report-sample-en.png" alt="Sample exported inspection report in English, generated from synthetic demo data" width="560">
  <br><em>Exported report preview. Device, serial and results are synthetic demo data.</em>
</p>

## Requirements

- Windows 11 x64 (tested for v0.1.0). Windows 10 may work but is not validated yet.
- Administrator rights are optional. Some checks (for example certain thermal/enterprise fields) need the app to be relaunched as Administrator; the UI reports those as **Admin required** rather than passing them.
- No webview, .NET runtime, Node.js, or installer is needed to run the release executable.

## Build from source

Prerequisites:

- Rust stable (edition 2024; see [rust-toolchain.toml](rust-toolchain.toml)).
- On Windows, the Visual Studio C++ Build Tools with the Windows SDK (for the MSVC linker and resource compiler).

```powershell
git clone https://github.com/conqdat/lapcheck.git
cd lapcheck
rustup toolchain install stable-x86_64-pc-windows-msvc --component rustfmt
cargo build --release --locked
```

The binary is written to `target\release\lapcheck.exe`.

Run the unit tests and style check:

```powershell
cargo test --locked
cargo fmt --all -- --check
```

Generate the synthetic sample reports used in the docs (no real hardware access):

```powershell
cargo run --locked --example demo_report -- docs/assets/screenshots
```

For more detail, see [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Verification and limitations

- `cargo test --locked`: 45 unit tests covering UI text/localization, state transitions, scoring, reports, privacy redaction, and report rendering.
- CI builds and tests every push and pull request on `windows-latest`.
- Hardware-dependent checks are verified manually on real Windows hardware; they are not deterministic enough for ordinary CI runners.
- Battery/storage/thermal values depend on vendor firmware and Windows/WMI. A missing reading is reported as unavailable/Admin required, not assumed healthy.
- Simulated keyboard input cannot prove a physical key is not failing. Camera and microphone results require you to confirm what you saw/heard.
- The CPU/RAM stress test is a quick check, not a MemTest86 replacement or a burn-in certification.
- This project does not claim to detect every hardware fault, hidden issue, or seller misrepresentation.

Details of what was tested are in [docs/VERIFICATION.md](docs/VERIFICATION.md).

## Contributing

Contributions are welcome: bug reports, fixes, documentation, translations, and hardware compatibility reports (without serial numbers or personal data). Read [CONTRIBUTING.md](CONTRIBUTING.md) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) first. For security issues use [SECURITY.md](SECURITY.md), not a public issue.

## License

LapCheck is free software licensed under the [GNU General Public License v3.0 only](LICENSE) (`GPL-3.0-only`).

LapCheck is built with [Slint](https://slint.dev/), used under its GPLv3 open-source option. The bundled [Be Vietnam Pro](https://github.com/bettergui/BeVietnamPro) fonts are licensed under the SIL Open Font License 1.1. Third-party components and license notes are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

The demo videos and brand assets in `docs/media/` and `docs/assets/` are part of the project. Remotion, used to produce the videos, is not part of the LapCheck desktop executable and has its own license.
