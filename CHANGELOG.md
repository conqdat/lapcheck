# Changelog

All notable changes to this project are documented here. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Planned

- Broader hardware validation and bug fixes.
- Authenticode signing for release builds.

## [0.1.0] - 2026-12-27

### Added

- First public preview of LapCheck for Windows 11 x64.
- Offline inspection workflow with Quick and Full presets across nine modules:
  hardware/enterprise locks, battery, storage, devices, display/touch, keyboard/touchpad, speakers/mic/webcam, stress/thermals, ports.
- Weighted score and status model with Critical cap at 4.0, insufficient-data handling, coverage, unchecked modules, and next-step guidance.
- Interactive guided checks with explicit user confirmation; AV flows never auto-pass.
- Export to PNG (1200×1600), TXT, and compact clipboard summary.
- Serial masking on by default.
- English and Vietnamese UI, light and dark themes, native window title and executable icon.
- Portable Windows executable and LapCheck brand identity (new icon and bilingual guide videos).
- English-first documentation, GPL-3.0-only license, CI and release workflows.

### Known limitations

- Not Authenticode-signed.
- Only Windows 11 x64 was validated for this release.
- Hardware-dependent checks need manual verification across more devices.
- No independent security audit.

[Unreleased]: https://github.com/conqdat/lapcheck/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/conqdat/lapcheck/releases/tag/v0.1.0
