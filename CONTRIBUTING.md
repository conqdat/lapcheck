# Contributing to LapCheck

Thanks for helping improve LapCheck. This project is English-first; English or Vietnamese are both welcome in issues and discussions. Code, documentation, and UI copy should be written in English first, with Vietnamese translations kept in sync where applicable.

## Before you start

- Read [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
- For security vulnerabilities, follow [SECURITY.md](SECURITY.md) instead of opening a public issue.
- Search existing issues before opening a new one.
- For large changes, open an issue or discussion first so the approach can be agreed on.

## Development setup

Prerequisites on Windows 11 x64:

- Rust stable (edition 2024), configured by [rust-toolchain.toml](rust-toolchain.toml).
- Visual Studio C++ Build Tools and Windows SDK for the MSVC linker/resource compiler.

```powershell
git clone https://github.com/conqdat/lapcheck.git
cd lapcheck
cargo build --locked
cargo test --locked
cargo fmt --all -- --check
```

The release binary is built with:

```powershell
cargo build --release --locked
```

## Pull requests

- Keep changes focused and explain **why** in the PR description.
- Write commit messages and PR titles in English.
- Add or update tests for behavior changes where possible.
- Run `cargo test --locked` and `cargo fmt --all -- --check` before pushing.
- If you change UI layout, attach a screenshot in the PR. Use **synthetic or sanitized data only**.
- Do not add a dependency, script, or binary without explaining its purpose and license.

## Privacy is a hard requirement

LapCheck is an offline hardware inspection tool. Contributions must preserve that trust model:

- Do not add telemetry, analytics, automatic uploads, accounts, ads, or hidden network calls.
- Do not add hardware checks that auto-pass a subjective result (camera/mic/speaker/touch/physical feel).
- Do not log or export raw serial numbers by default.
- Tests, issues, screenshots, and examples must not contain real serial numbers, raw local evidence, personal paths, or someone else's device identifiers.
- Use the synthetic `demo_report` example for report screenshots.

If a future feature needs optional network access, discuss it in an issue first and document the opt-in, data flow, and privacy impact.

## Reporting hardware results

Real-world compatibility reports are valuable. Please share only:

- Windows version/build;
- laptop family or model if you are comfortable sharing it;
- which module/status was observed and the exact UI message;
- steps to reproduce.

Do **not** attach serial numbers, unredacted reports, raw PowerShell/WMI dumps, full logs, or screenshots with personal information.

## Style

- Format Rust with `cargo fmt`.
- Prefer small, readable functions and explicit error handling.
- Keep UI text in `src/i18n/vi.json` and `src/i18n/en.json`; update both languages.
- Windows-specific code belongs under `src/hardware/windows/` or `src/media_audio/`.
- Preserve the rule that unknown/unavailable/admin-required results never become Pass.

## Licensing of contributions

By submitting a pull request, you agree that your contribution is provided under the project's [GPL-3.0-only](LICENSE) license and that you have the right to submit it.
