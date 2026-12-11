# Contributing

Start with the [README](README.md) and read the relevant topic in the [documentation index](doc/README.md). Check [open decisions](doc/open-decisions.md) before changing an unresolved business rule.

## Report a problem

Use the bug report template for reproducible problems. Follow [SECURITY.md](SECURITY.md) for suspected vulnerabilities; do not report them in public issues or pull requests. Use synthetic data in reports, tests, and examples.

## Run the checks

With Rust stable, rustfmt, and Clippy installed, run the same checks as CI from the repository root:

```sh
cargo +stable fmt --all -- --check
cargo +stable clippy --locked --all-targets -- -D warnings
cargo +stable test --locked
```

These checks do not require a database. If you change the PostgreSQL audit adapter, also run the [opt-in integration tests](README.md#local-checks) against the dedicated local test database.

## Open a pull request

Keep the change focused, add a regression test for behavior changes, and update the documentation that owns the affected rule. Use Conventional Commits and describe what you verified in the pull request.

## Alpha releases

Release Please prepares a release PR on `main` with the Cargo version changes and changelog. Merging that PR authorizes creating the Git tag and GitHub pre-release. This workflow does not publish to crates.io.

The first release is `v0.1.0-alpha.1`. Once it exists on GitHub, remove the one-time `release-as` override from [the release configuration](release-please-config.json) so later versions advance automatically. Do not remove it before the first release.

An administrator must allow GitHub Actions to create pull requests in the repository settings. If a release PR shows **Approve workflows to run**, approve its checks and wait for them before merging.
