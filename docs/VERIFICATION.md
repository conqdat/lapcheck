# Verification and known limitations

This page describes what is and is not covered by the public repository. Historical private logs and screenshots from development machines are intentionally excluded because they can contain serial numbers, identifiers, or personal paths.

## Automated verification

| Check | Where | Status at v0.1.0 |
|---|---|---|
| Rust unit tests | `cargo test --locked` | 45 tests pass locally on Windows 11 x64 |
| Rust formatting | `cargo fmt --all -- --check` | enforced in CI |
| Compile all targets | `cargo check --all-targets --locked` | CI |
| Release build | `cargo build --release --locked` | CI |

Unit tests cover localization, UI text bindings, state transitions, scoring rules, report models/redaction, PNG dimensions/content changes, and the synthetic report example.

GitHub Actions runs on `windows-latest` with the MSVC Rust toolchain. Hardware-dependent checks are not run in CI.

## Manual / hardware-dependent verification

During development, the end-to-end flows were exercised on real Windows 11 x64 hardware:

- automatic hardware, battery, storage, devices, and enterprise data probes;
- screen color self-check and keyboard hook self-check;
- guided speaker, microphone playback, camera preview and explicit user confirmation;
- stress worker execution, timed completion, stopping, performance and thermal readings where available;
- Administrator relaunch and behavior when readings are denied;
- weighted scoring edge cases, coverage, serial masking, Copy, PNG and TXT exports;
- opening the real winit desktop build, switching English/Vietnamese and light/dark themes, and checking the new brand assets;
- empty-folder / minimal-PATH launch of the portable executable;
- Windows Defender scan of a built executable on the development host (reported no threats at scan time).

These were manual checks on a limited number of physical machines. They are evidence of the tested flows, not a guarantee of every laptop model.

## Known limitations

- **One platform target:** Windows 11 x64 is the validated target for v0.1.0. Windows 10, ARM64, and non-Windows systems are not supported or validated.
- **Unsigned builds:** the executable is not Authenticode-signed. Windows may show SmartScreen warnings. Verify the release SHA-256 and do not disable security software.
- **Hardware coverage:** some firmware do not expose battery health, NVMe health, storage temperature, or thermal zones through WMI/standard interfaces. Those are reported as unavailable/Admin required, never assumed healthy.
- **Interactive results:** camera, microphone, speakers, touch, and physical feel require a person to confirm. Simulated keyboard events do not prove a physical key is functional.
- **Stress test:** quick CPU load and a quick RAM pattern check are not replacements for MemTest86, vendor diagnostics, or a long burn-in.
- **No independent security audit:** the code is open for review, but has not been third-party audited. No claim of guaranteed detection of all hardware faults or tampering is made.
- **Reports are decision support:** the score is a summary of measured indicators and coverage, not a warranty of the device.

## Reproducing the synthetic report screenshots

No real machine data is needed:

```powershell
cargo run --locked --example demo_report -- docs/assets/screenshots
```

The example labels its report as sample data, uses a fake serial (`DEMO12345678`), and asserts the serial is masked.

## Reporting a problem

For security issues, follow [SECURITY.md](../SECURITY.md). For functional bugs, use the issue form and include version, Windows build, and reproduction steps. Do not attach real serial numbers, unredacted reports, or personal data.
