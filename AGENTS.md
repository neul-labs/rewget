# AGENTS.md

Notes for coding agents (and humans) working on rewget, a wget-compatible downloader that falls back to browser impersonation when a site blocks plain wget.

## Commands

These match `.github/workflows/ci.yml`.

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
cargo test -p rewget-core     # one crate
```

`Cargo.lock` is committed; CI and release builds use the locked dependency versions. Run `cargo update -p <crate>` deliberately when bumping a dependency.

## Layout

- `crates/rewget`: the `rewget` binary. `src/args.rs` splits `--rewget-*` flags from the wget arguments, `src/exec.rs` runs wget and decides whether to fall back, `src/daemon.rs` talks to `rewgetd`. `build.rs` and `src/cli.rs` generate help, man page and completions.
- `crates/rewget-core`: shared library: configuration and `config.toml` loading (`config.rs`), block detection (`detection.rs`), the stage orchestrator, cache, IPC types and browser profiles.
- `crates/rewgetd`: the daemon that runs the stage 2 (impersonation) and stage 3 (Chromium browser session) fetches.
- `docs/`: CLI reference (`cli.md`), architecture, daemon and impersonation notes.
- `packages/` (npm, PyPI), `Formula/` (Homebrew) and `scripts/`: distribution and release.

## Conventions

- Every rewget-specific flag starts with `--rewget-`. Everything else is passed through to wget unchanged; do not add short flags or unprefixed long flags that could clash with wget's.
- rewget should exit with wget's exit code when it does not fall back, so scripts that check wget exit codes keep working.
- rewget's own diagnostics go to stderr, prefixed with `[rewget]`, and respect `--rewget-quiet`.
- When adding or changing a `--rewget-*` flag, update `crates/rewget/src/args.rs`, the help text in `src/main.rs` and `src/cli.rs`, and `docs/cli.md` together.
- New tests should not need network access.

## Do not touch

- `README.md` claims and badges; they are being revised separately.
- `.github/workflows/release.yml`, `scripts/release.sh`, `packages/` and `Formula/` unless the issue is about releases; publishing uses maintainer secrets.

## Picking work

- Look for issues labelled [`agent-ready`](https://github.com/neul-labs/rewget/issues?q=is%3Aissue+is%3Aopen+label%3Aagent-ready): they name the files involved and list "Done when" criteria.
- All open work is on the roadmap board: https://github.com/orgs/neul-labs/projects/1
- Comment on the issue to claim it, keep the PR to one issue, and link it with `Fixes #N`.
- See `CONTRIBUTING.md` for the PR flow.
