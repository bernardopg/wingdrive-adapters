<p align="center">
  <a href="https://wingdrive.org/adapters/"><img src="assets/banner.webp" alt="WingDrive Adapters. Your apps, next to your files. Obsidian, GitHub and coding agent sessions each send JSON lines to WingDrive." width="100%"/></a>
</p>

<p align="center">
  <a href="https://github.com/bernardopg/wingdrive-adapters/releases/latest"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fgithub.com%2Fbernardopg%2Fwingdrive-adapters%2Freleases%2Flatest%2Fdownload%2Findex.json&query=%24.sequence&label=signed%20index&prefix=%23&color=7c3aed" alt="Signed index"/></a>
  <a href="https://wingdrive.org/adapters/"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fgithub.com%2Fbernardopg%2Fwingdrive-adapters%2Freleases%2Flatest%2Fdownload%2Findex.json&query=%24.adapters.length&label=adapters&color=7c3aed" alt="Published adapters"/></a>
  <a href="https://github.com/bernardopg/wingdrive-adapters/actions/workflows/validate.yml"><img src="https://github.com/bernardopg/wingdrive-adapters/actions/workflows/validate.yml/badge.svg?branch=main" alt="Validate"/></a>
  <a href="https://github.com/bernardopg/wingdrive-adapters/actions/workflows/security.yml"><img src="https://github.com/bernardopg/wingdrive-adapters/actions/workflows/security.yml/badge.svg?branch=main" alt="Security"/></a>
  <a href="https://github.com/bernardopg/wingdrive-adapters/security/code-scanning"><img src="https://github.com/bernardopg/wingdrive-adapters/actions/workflows/github-code-scanning/codeql/badge.svg?branch=main" alt="CodeQL"/></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-0f172a" alt="Apache-2.0"/></a>
  <a href="https://discord.gg/n8uwvrYMCh"><img src="https://img.shields.io/badge/Discord-%23adapters-5865f2?logo=discord&logoColor=white" alt="Discord"/></a>
  <a href="https://github.com/sponsors/bernardopg"><img src="https://img.shields.io/badge/sponsor-%E2%99%A5-db61a2?logo=githubsponsors&logoColor=white" alt="Sponsor"/></a>
</p>

<p align="center">
  <a href="#adapters">Adapters</a> ·
  <a href="#install">Install</a> ·
  <a href="#what-an-adapter-can-reach">Permissions</a> ·
  <a href="#write-your-own">Write your own</a> ·
  <a href="#how-publishing-works">Publishing</a> ·
  <a href="https://wingdrive.org/pt/adapters/">Português</a>
</p>

This is the registry of the [WingDrive](https://github.com/bernardopg/wingdrive) adapter store. An
adapter is a small program that reads another app or service and sends its records to your WingDrive
library, so your notes and issues show up in the same search as your files.

## Adapters

| | Adapter | What you can search | Network |
|:-:|---|---|---|
| <img src="adapters/obsidian/icon.svg" alt="" width="40"/> | **[Obsidian](https://wingdrive.org/adapters/obsidian/)** | Notes with their tags, aliases and the links between them | None |
| <img src="adapters/github/icon.svg" alt="" width="40"/> | **[GitHub](https://wingdrive.org/adapters/github/)** | Repositories and stars; with a token, also issues, pull requests and their comments | `api.github.com` |
| <img src="adapters/coding-sessions/icon.svg" alt="" width="40"/> | **[Coding agent sessions](https://wingdrive.org/adapters/coding-sessions/)** | Your Claude Code, Codex and OpenCode sessions: prompts, answers, tools and files | None |

All three run on Linux, macOS and Windows. The [store page](https://wingdrive.org/adapters/)
follows the published index and is rebuilt after each publish.

## Install

In WingDrive, open **Sources > Add source > Adapters**, pick one and review what it can access. From
the command line:

```bash
wing adapters install obsidian
```

<p align="center">
  <img src="https://raw.githubusercontent.com/bernardopg/wingdrive/main/docs/public/WingAdapterSource.webp" alt="A synced Obsidian vault in WingDrive: six notes with their paths, dates and text" width="840"/>
</p>

## What an adapter can reach

Every adapter declares the files it reads, the hosts it contacts, the secrets it needs and the
programs it runs. WingDrive shows that list before you install, and asks again when an update wants
more.

| | Linux | macOS and Windows |
|---|---|---|
| You see the declared access before installing | Yes | Yes |
| The signature and the SHA-256 of each download are checked | Yes | Yes |
| Revoked versions are disabled | Yes | Yes |
| A sandbox blocks everything that is not declared | Yes | Not yet |

## Write your own

An adapter gets its config on stdin and prints one JSON object per line:

```json
{"upsert": "note", "external_id": "trip.md", "fields": {"title": "Trip"}}
{"delete": "note", "external_id": "old.md"}
{"cursor": "2026-12-01T10:00:00Z"}
```

Start from the Python template, then run the same checks that the review runs:

```bash
wing adapter init my-adapter
wing adapter test my-adapter
wing adapter validate my-adapter
```

[CONTRIBUTING.md](CONTRIBUTING.md) explains how to submit it. The
[adapter guide](https://wingdrive.org/docs/writing-adapters/) covers the manifest and the contract.
[`templates/rust/`](templates/rust/) shows a compiled adapter; the registry does not publish compiled
adapters yet.

## How publishing works

```mermaid
flowchart LR
  PR[Pull request] --> V[Validate<br/>no secrets]
  V --> W[Wingbot<br/>report and label]
  W --> M[Maintainer<br/>reads the code]
  M --> P[Publish<br/>archive and sign]
  P --> I[(Signed index)]
  I --> A[WingDrive apps]
  I --> S[wingdrive.org]
  P --> D["Discord #35;adapters"]
```

1. A pull request adds or updates `registry/<id>.json` and, for official adapters, `adapters/<id>/`.
2. **Validate** checks the entry, the manifest and the code, then runs the adapter's tests and the
   contract harness without network.
3. **Wingbot** posts the result on the pull request and labels it `ready-for-review` or
   `needs-changes`.
4. A maintainer reads the code and merges.
5. **Publish** builds a reproducible archive for each adapter and signs `index.json` in the
   `registry-publish` environment, which only accepts the `main` branch and waits for a maintainer to
   approve each run.
6. **Wingbot** verifies the signature and releases the index as `index-<sequence>`, which cannot be
   changed afterwards. It holds no signing key, and the signing job cannot write to the repository.

To verify an index yourself, download `index.json` and `index.json.minisig` from the
[latest release](https://github.com/bernardopg/wingdrive-adapters/releases/latest) and run:

```bash
minisign -V -p keys/active.pub -m index.json
```

The [design document](https://github.com/bernardopg/wingdrive/blob/main/docs/design/adapter-store.md)
describes the whole store and its threat model.

### Wingbot

<img src="assets/wingbot.svg" alt="Wingbot" width="72" align="left"/>

Wingbot is the [GitHub App](https://github.com/apps/wingdrive-wingbot) that reviews every push to a
pull request here, keeps one comment up to date and answers `/wingbot help`. It also labels pull
requests, reviews code, greets new contributors, releases the signed index and posts new, updated
and revoked adapters in `#adapters` on [Discord](https://discord.gg/n8uwvrYMCh). It never approves
code: a maintainer does.

<br clear="left"/>

## Repository layout

| Path | What |
|---|---|
| [`adapters/`](adapters/) | Official adapters, reviewed like any other |
| [`registry/`](registry/) | One entry per published adapter: where it comes from and how far it is trusted |
| [`templates/`](templates/) | Starting points in Python and Rust |
| [`kit/`](kit/) | The Python helper file that adapters copy into their folder |
| [`drafts/`](drafts/) | Unfinished adapters, never published. Good places to start contributing |
| [`schema/`](schema/) | JSON Schemas for entries, `adapter.toml` and the index |
| [`keys/`](keys/) | Public signing keys and the rotation log |
| [`revoked.json`](revoked.json) | Versions that the app must disable |
| `tools/wingreg/` | The validator and index builder that the workflows run |
| [`.github/`](.github/) | Workflows, issue forms, labels and the repository rules. `scripts/github-settings.sh` applies the settings that live outside git |
| [`assets/`](assets/) | Banner, social preview and Wingbot's avatar. `assets/src/render.sh` rebuilds the first two |

## Get help and take part

| You want to | Go to |
|---|---|
| Report a broken adapter or ask for a new one | [Open an issue](https://github.com/bernardopg/wingdrive-adapters/issues/new/choose) |
| Ask a question or show what you built | [Discussions](https://github.com/bernardopg/wingdrive-adapters/discussions) or `#adapters` on [Discord](https://discord.gg/n8uwvrYMCh) |
| Report a vulnerability in private | [Security policy](SECURITY.md) |
| Send an adapter or a fix | [CONTRIBUTING.md](CONTRIBUTING.md), under the [Code of Conduct](CODE_OF_CONDUCT.md) |

## Work on the registry

```bash
uv run --python 3.12 --with jsonschema python -m unittest discover -s tests
cd tools && uv run --python 3.12 --with jsonschema python -m wingreg validate --run-code
```

`--run-code` also runs each adapter's tests and the contract harness, as the review does. It needs
`wing-adapter-test`, or a `wing` with `wing adapter test`, on `PATH` or in `WING_ADAPTER_TEST`. Build
it in a WingDrive checkout with `cargo build --locked -p wing-archive --bin wing-adapter-test`.
Without the flag, only the static checks run.

`wing adapter validate` calls `python -m wingreg check <folder> --run-code` from a cached copy of this
repository, or from the one in `--registry`, so its result matches the review.

## License

Apache-2.0 for the registry tooling. Each adapter states its own license in its `adapter.toml`.
