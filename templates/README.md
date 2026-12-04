# Templates

Starting points for new adapters. Copy one, rename it and follow its README. Each one ships the
Apache-2.0 `LICENSE` its `adapter.toml` names; change both if you pick another license. Run
`wing adapter validate` in the copy to get the checks Wingbot runs on a pull request.

| Template | Language | What it shows |
|---|---|---|
| `python/` | Python 3.9+ | One note per `.txt` file: config, incremental syncs with a cursor, deletions, errors, fixtures for `wing adapter test` and unit tests |
| `rust/` | Rust 2021, `serde_json` only | The same adapter as a compiled program, with process tests and a CI workflow that builds it and runs the harness. The registry does not publish compiled adapters yet (its build workflow is not enabled) |

The Python template uses the adapter kit in `kit/python/`. `wing adapter init <folder>` copies the
Python template and renames the adapter; `--lang rust` waits for the registry to build compiled
adapters.
