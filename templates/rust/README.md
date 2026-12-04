# Text notes

A template for WingDrive adapters written in Rust. It makes one note for each `.txt` file at the
top of a folder. Copy this folder to start your own compiled adapter.

The registry does not publish compiled adapters yet: its build workflow, which builds every target
from the reviewed commit, is not enabled (ADAPT-029 in the WingDrive tasks). Until then, use this
template to develop and test, install it from your own registry with `wing adapter pack` (Python
adapters only for now) or start from `templates/python`.

## Setup

1. Install the adapter, then open **Sources > Add source** in WingDrive and pick **Text notes**.
2. Choose the folder that holds your `.txt` files.

The first sync reads every file. Later syncs read only the files that changed.

## Data

Each note keeps:

| Field | From |
|---|---|
| `title` | the file name without `.txt` |
| `body` | the text, up to 200,000 characters |
| `words` | the word count |
| `modified` | the file's modification time |

Files in subfolders and files with other extensions are skipped. When you delete a file, its note
is removed at the next sync.

## Privacy

The adapter reads only the folder you choose. It needs no network and no account. Nothing leaves
your computer.

## Make it yours

| File | What to change |
|---|---|
| `adapter.toml` | `id`, `name`, texts, `version`, `author`, `homepage`, permissions, config and models |
| `Cargo.toml` | The package and binary name; keep dependencies few and pinned by `Cargo.lock` |
| `src/main.rs` | What a sync reads and the records it prints |
| `fixtures/<case>/` | One folder per case for `wing adapter test`: `config.json`, `expected.json` and any data files |
| `tests/` | Tests that run the built program the way the daemon does |
| `.github/workflows/test.yml` | Nothing; it runs the tests and the harness on every push |

Build it and check it the way the daemon and the registry run it:

```bash
cargo test
cargo build --release && mkdir -p bin && cp target/release/text-notes bin/
wing adapter test .     # every fixtures/<case>, running bin/text-notes
```

`runtime.entry` in `adapter.toml` is `bin/text-notes`, the path the daemon runs. The program reads
one JSON document on stdin (`contract`, `config`, `cursor`) and prints one JSON object per line:
`upsert`, `delete`, `log` and, last, `cursor`. It exits with status 2 and a message on stderr for a
problem the user can fix, such as a missing folder. The contract is described in
`docs/core/adapters.mdx` in the WingDrive repository.

Never commit `bin/` or `target/`: the registry builds the program itself from your tagged commit.
