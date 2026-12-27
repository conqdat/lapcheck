# Security policy

## Supported versions

| Version | Supported |
|---|---|
| 0.1.x | Yes — initial public preview |
| Older / unknown builds | No |

Only binaries downloaded from this repository's GitHub Releases are supported builds. Verify the SHA-256 value published with the release.

## Reporting a vulnerability

Please **do not open a public issue** for a security vulnerability.

Use GitHub's private vulnerability reporting:

1. Open the repository's **Security** tab.
2. Click **Report a vulnerability**.
3. Describe the affected version, impact, and minimal reproduction. Share only what is necessary.

If the Security tab is not available, contact the maintainer privately via GitHub (@conqdat). Never post serial numbers, personal data, or full machine reports in public.

This is a volunteer project: response and fix times are best effort, and there is no bug bounty program.

## What is in scope

- Vulnerabilities in LapCheck's Rust code, UI, hardware probes, report generation, or release build configuration.
- Security/privacy regressions such as leaking serial numbers in masked reports, unexpected network transfer, or silently auto-passing a check.
- Supply-chain concerns in project workflows or dependencies.

## What is not in scope

- Issues in third-party firmware, drivers, or Windows itself.
- Physical attacks requiring an already-compromised machine or Administrator access to replace the executable.
- Social engineering that relies on disabling Windows security warnings.
- General hardware faults that are not security vulnerabilities.

## Known limitations

- v0.1.0 builds are **not Authenticode-signed**. Verify the SHA-256 from the release page.
- LapCheck is not an antivirus or a forensic verification tool; it reports the data Windows/vendor interfaces expose.
- No software can guarantee that a used device has no hidden defect or malicious modification.

## Safe disclosure

When sharing diagnostics publicly, use synthetic data or mask all identifiers first. Describe the exact message and reproduction steps without attaching raw serial numbers or personal file paths.
