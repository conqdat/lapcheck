# Getting support

LapCheck is an early-stage open-source project maintained on a best-effort basis.

## Where to ask

- **Bug reports / reproducible problems:** use the issue form in this repository.
- **Feature ideas and questions:** GitHub Issues or GitHub Discussions (if enabled).
- **Security vulnerabilities:** follow [SECURITY.md](SECURITY.md) — never post them publicly.
- **Contributing code or docs:** see [CONTRIBUTING.md](CONTRIBUTING.md).

Please do not send private messages asking for quick support; public issues help other users too.

## Before opening an issue

1. Check the [latest release](https://github.com/conqdat/lapcheck/releases/latest) and [README](README.md).
2. Search existing issues.
3. Try reproducing with the same version and note the Windows edition/build.
4. Include the **exact English/Vietnamese message** and module name if a check looks wrong.
5. Attach only synthetic or fully redacted screenshots. **Never include serial numbers, raw WMI dumps, personal file paths, or unredacted reports.**

Useful information:

- LapCheck version (release tag)
- Windows version/build and architecture
- Laptop family/model (only if you are comfortable sharing it)
- Quick or Full preset, selected modules
- Steps to reproduce, expected result, actual result
- Whether you ran as Administrator

## Known limitations

See [docs/VERIFICATION.md](docs/VERIFICATION.md). Battery/storage/thermal readings depend on firmware; some results require user confirmation; some require Administrator rights. A report is decision support, not a guarantee.
