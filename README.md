# project-template

A template for new Rust library crates in the [pragmatic-engineer](https://github.com/pragmatic-engineer) organization. It is a GitHub template repository. The crate itself is an empty placeholder with one empty test.

## What you get

- A library crate: `Cargo.toml` with `publish = false`, `src/lib.rs`, and a pinned Rust toolchain in `rust-toolchain.toml`.
- CI in `.github/workflows/`: format, clippy, tests, a license allowlist (`deny.toml`), SPDX headers, secret scan, dependency review, commit lint, CLA and DCO checks, OSV scan and OpenSSF Scorecard. A contributor signs the CLA by committing a row to `.github/CONTRIBUTORS.md`, so the signature lives in git history. `scripts/cla-check.sh` makes the decision and `scripts/cla-check.test.sh` tests it.
- A release workflow that runs on a signed `vX.Y.Z` tag.
- Issue and pull request templates, `SECURITY.md` and `CONTRIBUTING.md`.

## Use it

1. Create a repository from this template.
2. Replace `project-template` in `Cargo.toml`, `Cargo.lock`, `README.md`, `SECURITY.md` and the issue template links.
3. Write the crate description in `Cargo.toml` and in this README.
4. Remove `publish = false` from `Cargo.toml` when the crate goes to crates.io.

## Build and test

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

Apache-2.0. See [LICENSE](LICENSE).
