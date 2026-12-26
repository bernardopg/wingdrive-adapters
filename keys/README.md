# Registry signing keys

`index.json` is signed with [minisign](https://jedisct1.github.io/minisign/) (Ed25519). Every
WingDrive build ships both public keys below and accepts an index signed by either one.

| File | Role | Private key |
|---|---|---|
| `active.pub` | Signs every published index | `MINISIGN_SECRET_KEY` in the `registry-publish` environment, plus an offline backup with the maintainer |
| `standby.pub` | Takes over if the active key is lost or leaked | Offline only, with the maintainer; never in CI |

The maintainer keeps both private keys in a `.keys/` folder of their checkout, which `.gitignore`
excludes, and a backup in their password manager.

Verify a published index:

```bash
minisign -V -p keys/active.pub -m index.json
```

## Rotation

1. Move the standby private key into the `registry-publish` environment and rename the files:
   `standby.pub` becomes `active.pub`.
2. Generate a new standby key offline and commit its public key as `standby.pub`.
3. Ship the new pair in the next WingDrive release. Apps released before it keep working because
   they already trust the key that is now active.
4. If the old key leaked, add every version it signed after the leak to `revoked.json`.

## Wingbot's key

Wingbot's GitHub App has its own private key, which signs nothing in the index. It lets the workflows
comment, label, merge and create releases. Two repositories hold it as `WINGBOT_PRIVATE_KEY` in their
`wingbot` environment, which only accepts `main` (and `v*` tags in WingDrive): this one and
[bernardopg/wingdrive](https://github.com/bernardopg/wingdrive). The maintainer keeps a backup in their
password manager.

To rotate it, also after a leak:

1. In the [App's settings](https://github.com/settings/apps/wingdrive-wingbot), generate a new private
   key. GitHub never lets an App delete its only key, so this comes first.
2. Store it in both repositories:
   `gh secret set WINGBOT_PRIVATE_KEY --env wingbot --repo <repo> < new-key.pem`.
3. Delete the old key in the App's settings, which stops it at once. After a leak, do this before step 2:
   Wingbot stays silent until both repositories have the new key.
4. Comment `/wingbot review` on an open pull request in each repository. Only the new key can answer now;
   if Wingbot stays silent, repeat step 2 for that repository.
5. Replace the backup.

## Log

| Date | Event | Active key id | Standby key id |
|---|---|---|---|
| 2026-11-24 | Keys created | 14BF5DD541151F16 | 7151766592ED92E2 |
