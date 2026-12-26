# Security Policy

## Report privately

Use [GitHub Security Advisories](https://github.com/bernardopg/wingdrive-adapters/security/advisories/new)
for any of these. Do not open a public issue.

- An adapter that reads, sends or changes something it does not declare
- A way to publish or change an adapter without the review
- A problem with the signature, the signing keys or the archives of the index
- A way out of the sandbox that runs adapters on Linux

Include the adapter and its version, your platform, the steps to reproduce it and the impact. If GitHub
is not an option, use the email address in the
[WingDrive security policy](https://github.com/bernardopg/wingdrive/blob/main/SECURITY.md).

## What happens next

A maintainer confirms the problem and adds the affected versions to [`revoked.json`](revoked.json).
WingDrive disables a revoked version the next time it refreshes the index, and Wingbot posts a warning
in `#adapters` on Discord. If a signing key is involved, the standby key takes over as
[`keys/README.md`](keys/README.md) describes.

## Supported versions

Only the latest published version of each adapter gets fixes.
