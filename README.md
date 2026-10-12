# playbook-data

A small Rust library crate that holds the storage the playbook tools share: `data_dir()`, the `config.db` and `memory.db` schemas and a read API.

It is used by [playbook](https://github.com/pragmatic-engineer/playbook), `playbook-telemetry` and `playbook-code`. It is a library, not a command, so there is nothing to install.

## Status

Placeholder until the first release. The crate compiles and the CI gate runs, but it exposes no API yet.

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md) for the build and test commands, and [SECURITY.md](SECURITY.md) for vulnerability reports.

## License

Apache-2.0. See [LICENSE](LICENSE).

## What it provides

* `data_dir()`: `~/.config/playbook/data`, the one folder for every database.
* `config` module: the `config.db` schema and a read-only `get(key, repo_slug, app)` that resolves repo, org, app, global.
* `memory` module: the `memory.db` schema (`nodes`, `edges`), a derived index of the Markdown fact files.

The `app` scope uses the product name (`playbook`, `playbook-telemetry`, `playbook-code`), never an alias.
