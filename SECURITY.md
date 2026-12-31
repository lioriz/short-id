# Security Policy

## Supported versions

Security fixes go into a new release of the latest version, currently 0.6.x. Older versions do not
receive fixes.

## Reporting a vulnerability

Please do not describe a vulnerability in a public issue.

Report it privately through GitHub:
[Report a vulnerability](https://github.com/lioriz/short-id/security/advisories/new). If that page is
not available to you, open an issue that says only that you have a security report, without details.

Include the version, what an attacker could do, and steps to reproduce it if you have them.

## What counts

Examples of security problems:

- Random IDs that are predictable or have fewer random bits than documented
- `ShortId` accepting a string it should reject

These are documented limits, not vulnerabilities:

- Ordered IDs reveal their creation time and have only 24 random bits
- Duplicates become likely at the volumes listed in the
  [README](README.md#how-many-ids-are-safe)
- An ID on its own is not a safe session token or API key
