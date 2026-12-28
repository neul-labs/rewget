# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- rewget flags accept their value as the next argument (`--rewget-engine wget2`).

### Changed

- Environment variables are now `REWGET_ENGINE` and `REWGETD_IDLE_TIMEOUT`; the old `RWGET_*` names still work as aliases.
- Browser emulation moved from the yanked `rquest` crate to its successor `wreq`, so the project builds again from a clean checkout.
- The project is licensed under MIT only.

### Fixed

- `--rewget-fallback-codes` is no longer overwritten by the defaults when `config.toml` is merged.

## [1.0.1] - 2026-05-09

First public release.

### Added

- `rewget`: a drop-in `wget` replacement that runs real wget first, then retries with browser TLS fingerprints and finally a headless-browser JavaScript preflight when a download is blocked (403, 429, CAPTCHA or challenge pages).
- `rewgetd` background daemon for session reuse.
- `--rewget-*` flags for fail-fast scripting mode, forced JS preflight and browser profile selection.
- Prebuilt binaries for Linux and macOS (x86_64 and arm64), and packages for crates.io, npm, PyPI and Homebrew.

[Unreleased]: https://github.com/neul-labs/rewget/compare/v1.0.1...HEAD
[1.0.1]: https://github.com/neul-labs/rewget/releases/tag/v1.0.1
