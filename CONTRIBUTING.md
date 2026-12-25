This project follows the contribution rules below. Start here:

- **[.github/CONTRIBUTING-RULES.md](.github/CONTRIBUTING-RULES.md)**: DCO, CLA, commit conventions, PR process, and the code style baseline (SPDX headers, dependency policy, commit signing).
- **[README](README.md)**: project description.
- **[SECURITY.md](SECURITY.md)**: vulnerability disclosure process.

## Build and test

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --lib --bins -- -D warnings -D clippy::unwrap_used -D clippy::expect_used
cargo test
cargo deny check
```

## Releasing

A release is a signed annotated tag `vX.Y.Z` that the maintainer pushes. The tag must match the version in `Cargo.toml`, and CI must be green on its commit of `main`: GitHub refuses the tag until `release-gate` passed. The release workflow then creates the GitHub release with generated notes and attaches a source archive and `SHA256SUMS`. It builds no binaries because this is a library crate.
