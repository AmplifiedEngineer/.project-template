This project follows the standard igorjs contribution rules. Start here:

- **[.github/CONTRIBUTING-RULES.md](.github/CONTRIBUTING-RULES.md)**: DCO, CLA, commit conventions, PR process, and the code style baseline (SPDX headers, dependency policy, commit signing).
- **[README](README.md)**: project description.
- **[SECURITY.md](SECURITY.md)**: vulnerability disclosure process.

## Build and test

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --lib --bins -- -D warnings -D clippy::unwrap_used -D clippy::expect_used
cargo nextest run --config-file .github/nextest.toml --profile ci
```

## Releasing

A release is a signed annotated tag `vX.Y.Z` that the maintainer pushes. The tag must match the version in `Cargo.toml`. The release workflow then creates the GitHub release with generated notes and attaches a source archive and `SHA256SUMS`. It builds no binaries because this is a library crate.

Its last job sends `internal-crate-release` to `pragmatic-engineer/playbook`, with the crate, repo and tag, using the `TAP_DISPATCH_TOKEN` repository secret. playbook then opens a pull request that moves its pinned `playbook-data` git tag and `Cargo.lock`, once playbook depends on this crate. The secret is a fine-grained token with Contents read and write access on playbook (the permission that allows `repository_dispatch`). If the secret is missing the job logs that and succeeds, and the daily run in playbook picks the release up instead.
