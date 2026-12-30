# Release Process

This document describes how to release new versions of the `short-id` crate.

## Semantic Versioning

We follow [Semantic Versioning](https://semver.org/):

```
MAJOR.MINOR.PATCH
```

**When to bump each number:**

- **PATCH** (0.1.0 → 0.1.1)
  - Bug fixes
  - Documentation improvements
  - Internal refactoring
  - No API changes

- **MINOR** (0.1.0 → 0.2.0)
  - New features (backward compatible)
  - New functions added
  - Deprecations (but not removals)

- **MAJOR** (1.0.0 → 2.0.0)
  - Breaking changes to public API
  - Function signature changes
  - Removing deprecated features
  - Changing behavior in incompatible ways

**Note:** Before 1.0.0, MINOR versions may contain breaking changes, but we try to avoid surprises.

## Setup (One-Time)

### Security Setup (Highly Recommended)

Before your first release, configure repository protections to ensure only authorized people can trigger releases:

**📖 See [docs/SECURITY_SETUP.md](docs/SECURITY_SETUP.md) for detailed instructions.**

**Quick checklist:**
- [ ] Set up tag protection rules (Settings → Tags)
- [ ] Enable branch protection for `main` (Settings → Branches)
- [ ] Configure environment protection (Settings → Environments)

### crates.io Token Setup

Before you can use the automated release workflow, you need to set up a crates.io token:

1. **Get your crates.io API token:**
   - Go to https://crates.io/me
   - Click "Account Settings" → "API Tokens"
   - Create a new token with "publish-update" scope
   - Copy the token (you won't see it again!)

2. **Add token to GitHub Secrets:**
   - Go to your repository on GitHub
   - Settings → Secrets and variables → Actions
   - Click "New repository secret"
   - Name: `CARGO_REGISTRY_TOKEN`
   - Value: paste your crates.io token
   - Click "Add secret"

This only needs to be done once.

## Release Workflow

Pushing a version tag makes GitHub Actions publish to crates.io. Do not also run `cargo publish`
yourself: a version can be published only once, so whichever runs second fails.

1. **Develop and merge changes** to `main`
2. **Update version and changelog:**
   ```bash
   # Edit Cargo.toml (bump version)
   # Edit CHANGELOG.md (add release notes)
   git add Cargo.toml CHANGELOG.md
   git commit -m "Release v0.1.1"
   git push origin main
   ```
3. **Tag the release:**
   ```bash
   git tag v0.1.1
   git push origin v0.1.1
   ```
4. **GitHub Actions automatically:**
   - Runs all tests and checks
   - Publishes to crates.io
   - Creates a GitHub Release with changelog notes

If the `production` environment has required reviewers, the workflow waits for your approval first.

`./scripts/release.sh 0.X.Y` does all of this step by step, with checks before it tags.

## What if Something Goes Wrong?

### If you published a broken version

You can **yank** it (but not delete it):

```bash
cargo yank --vers 0.1.1
```

Yanked versions:
- Are still downloadable (for reproducibility)
- Won't be selected by Cargo for new projects
- Should be followed by a fixed version (0.1.2)

### If the release workflow failed before publishing

- Temporary problem (network, expired token): fix it and re-run the failed job in the Actions tab
- Problem in the code: see the next section
- GitHub Actions unavailable: check out the tag and run `cargo publish`, then create the GitHub
  release by hand. Do not re-run the workflow for that tag afterwards

### If you haven't published yet

- Just fix the issue and amend your commit
- Update the tag: `git tag -f v0.1.1` and `git push -f origin v0.1.1`

## Pre-Release Checklist

Before publishing, ensure:

- [ ] All tests pass: `cargo test --all-features`
- [ ] Clippy is clean: `cargo clippy --all-targets --all-features -- -D warnings`
- [ ] Code is formatted: `cargo fmt --check`
- [ ] Documentation builds: `cargo doc --no-deps`
- [ ] Version bumped in `Cargo.toml`
- [ ] CHANGELOG.md updated
- [ ] Changes committed to `main`
- [ ] Git tag created
- [ ] Dry-run passes: `cargo publish --dry-run`

## Quick Reference

```bash
# Edit Cargo.toml (bump version)
# Edit CHANGELOG.md (add release notes)
git add Cargo.toml CHANGELOG.md
git commit -m "Release v0.X.Y"
git push origin main

git tag v0.X.Y
git push origin v0.X.Y
# GitHub Actions handles the rest!
```

Or use the script, which runs the checks and asks before each step:

```bash
./scripts/release.sh 0.X.Y
```

## Version History

See [CHANGELOG.md](CHANGELOG.md).

