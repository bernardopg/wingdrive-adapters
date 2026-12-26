# Publishing an adapter

## Before you open a pull request

- Your adapter lives in a public GitHub repository with a license, a README and tests.
- It has at least one contract harness case in `fixtures/<case>/` (`config.json` and
  `expected.json`, see Testing in `docs/core/adapters.mdx`), and its `tests/` pass with the standard
  library's `unittest`. Both run without network, so cases ship the data they need.
- It imports only the Python standard library and modules in its own folder, never runs code it
  builds or downloads (`eval`, `exec`, `pickle.loads`, `importlib.import_module`), and starts only the
  programs listed in `permissions.tools`.
- `adapter.toml` declares contract 1 and every permission the adapter uses: paths it reads,
  network hosts it contacts, secrets it needs and tools it runs. Undeclared access fails review. On
  Linux it also fails at run time: the adapter runs in a sandbox where undeclared paths do not exist
  and, without declared hosts, there is no network. macOS and Windows do not confine adapters yet. A `read` path can name a config field, `"{config.vault_path}"`, when
  the adapter reads the folder the user picks there.
- `adapter.toml` speaks the contract in
  [`docs/core/adapters.mdx`](https://github.com/bernardopg/wingdrive/blob/main/docs/core/adapters.mdx):
  config and cursor on stdin, JSON lines on stdout, deletions printed by the adapter.
- `[search]` names the primary model and fields of it for `title`, `preview` and `search_fields`.
- `README.md` has `## Setup`, `## Data` and `## Privacy` sections.
- The icon is a square SVG under 64 KB, without scripts.
- The summary fits in two lines (140 characters).
- Optionally translate the store texts. The app and wingdrive.org show them to users of that
  language:

  ```toml
  [adapter.i18n.pt]
  summary = "Até 140 caracteres."
  description = "Texto longo da página de detalhes."
  ```

  A translated `README.<lang>.md` (for now `README.pt.md`, with `## Configuração`, `## Dados` and
  `## Privacidade`) is shown on that language's page of wingdrive.org.
- You tagged the commit you want published.

## Start from the template

`templates/python/` is a complete adapter built on the adapter kit (`kit/python/`). Copy it, then
check your adapter the way the daemon runs it, with `wing adapter test .` in its folder. A vendored
`wingdrive_adapter.py` must be an unchanged kit release.

## The entry

Add `registry/<id>.json`:

```json
{
  "id": "foo",
  "trust": "community",
  "source": {
    "type": "git",
    "repository": "https://github.com/alice/wingdrive-adapter-foo",
    "tag": "v1.0.0",
    "commit": "0123456789abcdef0123456789abcdef01234567"
  },
  "maintainers": ["alice"]
}
```

Everything else (name, summary, version, permissions) is read from the `adapter.toml` at that
commit. The tag must keep pointing at that commit.

## Updates

Open a pull request that moves `tag` and `commit` and raise `version` in `adapter.toml`. Any change to
the files of a published version needs a new version, even for official adapters kept here. The
review shows the diff since the last published commit. An update that asks for new permissions
makes the app ask every user again before installing it.

## Review

The Validate workflow runs on every push to your pull request. A maintainer then reads the code and
the report. Reasons for rejection include undeclared network or file access, collecting data the
adapter does not need for its purpose, obfuscated code, and binaries committed to the repository.

## Wingbot

Wingbot checks every push to your pull request and keeps one comment up to date with the result:
the registry checks, the version change and the permissions, with new ones in bold. It labels the
pull request `ready-for-review` when the checks pass and `needs-changes` when they do not.

Each adapter the pull request adds or changes gets a table with these checks:

| Check | What fails it |
|---|---|
| Structure | The entry or `adapter.toml` breaks the schema, a moved tag, a missing README section, icon, `tests/` or harness case |
| Code scan | A host in the code that `permissions.network` lacks, network modules without declared hosts, a `~/` path outside `permissions.read`, a secret config field missing from `permissions.secrets`, a package outside the standard library, `eval`/`exec`-like calls, programs outside `permissions.tools`, a committed credential |
| Adapter tests | `python -m unittest discover -s tests` fails, or finds no test |
| Contract harness | `wing adapter test` fails on a case in `fixtures/` |

The tests and the harness run inside bubblewrap without network. The code scan is a heuristic: a
maintainer still reads the code. For an update, the report links the diff since the last pinned
commit.

Wingbot answers commands in a comment. Anyone can ask for help; the others are for maintainers:

| Command | Effect |
|---|---|
| `/wingbot help` | Lists the commands |
| `/wingbot recheck` | Runs the checks again for the current commit |
| `/wingbot review` | Reviews the code of the pull request, see below |
| `/wingbot publish` | Merges the pull request and labels it `approved`; the signed publish starts when the registry changed, and waits for a maintainer to approve it |
| `/wingbot reject <reason>` | Closes the pull request with the reason |

Commands from anyone else get a short explanation and change nothing.

### Code review

Wingbot also reads the code with a language model. It does so on every push to a branch of this
repository; on a pull request from a fork, a maintainer starts it with `/wingbot review`. It keeps one
summary comment and opens a thread on the line of each serious problem. A later push that fixes the
problem resolves its thread. The review can be wrong: answer in the thread, and a maintainer resolves
it. It never replaces the maintainer's own review.

## Trust levels

| Level | Meaning |
|---|---|
| `official` | Kept in `adapters/` of this repository by the WingDrive maintainers |
| `verified` | Authors with two or more approved adapters and no revocations |
| `community` | Everyone else |
