# Roadmap

LapCheck is an early public preview. The roadmap is intentionally short and honest; dates are not promised.

## Near term (v0.1.x)

- Broaden validation across laptop brands, CPU families, and Windows 11 builds.
- Improve handling of firmware/API quirks discovered in real reports (always preserving "unknown is not Pass").
- Polish English/Vietnamese copy and accessibility where real users find friction.
- Add more focused unit tests around hardware parsing and state regressions.
- Establish reproducible signed release artifacts and document verification steps.

## Later (exploratory)

- Authenticode signing and an automated trusted release pipeline.
- Structured compatibility matrix from consenting testers; never collect reports automatically.
- More guided diagnostics for physical ports and battery behavior, clearly marked as interactive.
- Additional languages once core terminology is stable.

## Non-goals

- Uploading inspections to a cloud, user tracking, ads, or an account system.
- Claiming to be a guaranteed malware scanner, data-recovery tool, or replacement for a qualified technician.
- Auto-passing camera, microphone, speaker, or physical-condition checks without user confirmation.
