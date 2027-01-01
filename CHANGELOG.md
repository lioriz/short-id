# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- `scripts/sort-order/loop.sh`, which measures the order of IDs created in a fast loop

### Fixed
- The docs now give the limits of the order that 0.6.3 added: threads that create IDs at the same
  time, two copies of the crate in one program, and timestamps that run ahead of the clock
- The migration guide said that the format of 0.5 began with 0.2.3. It began with 0.2.0, and so did
  the microsecond timestamp that this changelog lists under 0.2.3
- The PostgreSQL query in the migration guide left old IDs out of order among themselves, and gave
  wrong results with `DESC`. The new one sorts correctly in both directions
- The migration guide did not say that converted IDs sort correctly only if the column compares bytes
- The July 2027 date applies to ordered IDs from 0.2 to 0.5. For 0.1.0 it is January 7, 2027

## [0.6.3] - 2027-01-01

The ID format and the API are the same as in 0.6.0.

### Fixed
- Ordered IDs created by one running process now always increase, on any thread, and never repeat.
  Until now, IDs from the same microsecond had no defined order: in a fast loop, about a third of
  them sorted before the previous one
- The migration guide and the 0.5.1 notes described the sorting bug of 0.5 and earlier as limited to
  IDs created close together. It also affects IDs created days apart, and from July 24, 2027, new
  ordered IDs from those versions will sort before all their earlier ones. The guide now says so

### Changed
- To keep the order, the timestamp in an ordered ID can now be later than the system clock. This
  happens after a burst of more than one ID per microsecond, or after the clock was set back, until
  the clock catches up or the process restarts

### Added
- [The sort order bug](docs/SORT-ORDER-BUG.md): which versions are affected, how often the order was
  wrong, and how to check your own code for the same problem
- Tests that the alphabet is in ASCII order, and that IDs increase without a pause between them,
  across threads and across lengths
- Scripts in `scripts/sort-order` that measure how ordered IDs sort, before and after 0.6.0

## [0.6.2] - 2026-12-31

Documentation, tests and tooling only; the code and the ID format are the same as 0.6.0.

### Added
- Migration guide from 0.5 to 0.6, with a function that converts old IDs. It covers a problem that
  the 0.6.0 notes did not mention: ordered IDs created by 0.6 sort before all those created by 0.5
- Tables that show how many IDs you can generate before duplicates become likely, including
  sustained rates for ordered IDs
- "When not to use this", and a comparison with Nano ID, ULID and UUIDv7
- Warning that database text columns need a binary collation for ordered IDs to sort correctly
- Documented when generating an ID panics, and that targets without an operating system need a
  custom `getrandom` backend
- `SECURITY.md`
- Release dates in this changelog
- Dependabot for Cargo and GitHub Actions

### Fixed
- Docs no longer call IDs unique, recommend `short_id()` for session tokens and other secrets, or
  say that ordered IDs always sort by creation time
- `ShortId` parsing docs now mention the check on the last character
- `cargo test --no-default-features` failed because two examples and two doctests used ordered IDs
- `CONTRIBUTING.md` asked for Rust 1.56 instead of 1.85
- docs.rs now shows the `serde` implementations

### Changed
- CI runs all tests and examples without default features, tests `serde` without `std`, runs the
  README and migration guide examples, and fails on documentation warnings
- Updated `actions/checkout` to v7 and `softprops/action-gh-release` to v3

## [0.6.1] - 2026-12-30

Documentation and tooling only; the code and the ID format are the same as 0.6.0.

### Fixed
- Docs no longer claim that ordered IDs created within the same microsecond are
  always unique, or that ordered IDs have ~80 bits of entropy. They have a
  timestamp plus 24 random bits, so collisions within a microsecond are unlikely
  but possible
- Docs now say that ordered IDs reveal their creation time and are easier to
  guess, and recommend `short_id()` for tokens and other secrets
- The example ID in the docs is now one that 0.6.0 and later can generate and parse
- 8-byte ordered IDs were documented as having no random component; they have one
  random byte
- Docs list everything that is unavailable without the `std` feature, and mention
  the `serde` feature
- Changelog comparison links for 0.2.3, 0.6.0 and unreleased changes

### Added
- CI job that checks the declared MSRV (Rust 1.85)

### Changed
- `scripts/release.sh` and `RELEASE.md` no longer publish by hand after pushing
  the tag. The tag already makes GitHub Actions publish, so the second publish
  could only fail

## [0.6.0] - 2026-12-25

### Changed
- **BREAKING**: IDs are now encoded with an order-preserving alphabet (the 64
  URL-safe characters in ASCII order: `-0-9A-Z_a-z`) instead of base64url.
  Base64url's alphabet order differs from ASCII order, so ordered IDs did not
  reliably sort by creation time as strings (measured: 12,898 order inversions
  in 200,000 consecutive microseconds). With the new alphabet, lexicographic
  string order matches byte/timestamp order. The character set and 14-char
  length are unchanged, but the encoding of any given byte string differs, and
  IDs generated by earlier versions are not valid `ShortId`s under the new
  canonical validation (last char can now only be `-`, `F`, `V`, or `k`)
- **BREAKING**: ordered IDs now use a 7-byte microsecond timestamp prefix
  (56 bits, valid until roughly the year 4250) plus 3 random bytes, instead of
  8 + 2. Randomness per microsecond rises from 16 to 24 bits, cutting
  same-microsecond collision probability sharply (~50% at ~300 IDs before,
  ~50% at ~4,800 IDs now)
- **BREAKING**: edition 2024 and MSRV 1.85, declared via `rust-version` and
  checked by a dedicated CI job
- Dependencies: `rand` and `base64` replaced by direct `getrandom` 0.4 and a
  small internal encoder; `thiserror` 2 unchanged

### Added
- `ShortId::timestamp_micros()` to extract the embedded timestamp of an
  ordered ID
- Optional `serde` feature: `Serialize`/`Deserialize` for `ShortId` as a
  validated string
- Tests proving ordered IDs sort by timestamp across alphabet boundaries,
  byte-order preservation of the encoding, timestamp round-trip, and serde
  round-trip/validation

## [0.5.1] - 2026-12-25

### Fixed
- README updated for the 0.5.0 API: correct version (`0.5`), `.unwrap()` on the
  `Result`-returning advanced functions, and `TryFrom` instead of the removed
  `From<String>` / `into_string()`
- `ShortId::try_from` now rejects non-canonical strings whose last character
  could never be produced by this crate (10 bytes = 80 bits in a 14-char /
  84-bit base64 encoding, so the last char can only be `A`, `Q`, `g`, or `w`).
  This tightens validation to the documented invariant; IDs generated by any
  version of this crate are unaffected
- Documented that base64url encoding is not perfectly order-preserving, so
  ordered IDs created microseconds apart can occasionally sort out of order
  (fixed properly in 0.6.0)

### Added
- `FromStr` implementation for `ShortId` (idiomatic parsing, alongside `TryFrom`)

## [0.5.0] - 2026-04-03

### Added
- `ShortIdError` enum for error handling in the advanced API, implemented via `thiserror`
- `TryFrom<String> for ShortId` — validates that the string is exactly 14 characters and
  contains only URL-safe base64 characters (`A-Z`, `a-z`, `0-9`, `-`, `_`)
- `TryFrom<&str> for ShortId` — same validation without requiring an upfront allocation

### Changed
- **BREAKING**: `short_id_with_bytes(n)` now returns `Result<String, ShortIdError>` instead
  of panicking on invalid input (`ZeroBytes` or `TooManyBytes` errors)
- **BREAKING**: `short_id_ordered_with_bytes(n)` now returns `Result<String, ShortIdError>`
  instead of panicking (`TooFewBytesForOrdered` or `TooManyBytes` errors)
- **BREAKING**: Removed `From<String> for ShortId` — it accepted any string, breaking the
  documented 14-character URL-safe invariant; use `TryFrom` instead
- **BREAKING**: Removed `ShortId::into_string()` — use `.into()` via `From<ShortId> for String`
- `thiserror` dependency added (`default-features = false`) with `std` feature propagated
  through the crate's own `std` feature to preserve `no_std` compatibility
- Documented that `Ord`/`PartialOrd` on `ShortId` is only meaningful for IDs from
  `ShortId::ordered()`; ordering of random IDs is arbitrary
- Documented the `u128 → u64` timestamp cast in `generate_ordered_id`

### Fixed
- `no_std` build was broken by `thiserror = "2"` with default features; fixed by propagating
  the `std` feature flag correctly
- `test_shortid_try_from_invalid_chars` was testing a 15-character string, so it was rejected
  by the length check before reaching character validation; fixed with an exact 14-char string

## [0.4.1] - 2025-11-25

### Changed
- Internal code formatting improvements (no functional changes)

## [0.4.0] - 2025-11-25

### Added
- **Advanced API for custom-length IDs**:
  - `short_id_with_bytes(num_bytes: usize) -> String` - Generate random IDs with custom byte count (1-32 bytes)
  - `short_id_ordered_with_bytes(num_bytes: usize) -> String` - Generate time-ordered IDs with custom byte count (8-32 bytes)
  - Both functions support configurable ID lengths while maintaining URL-safety and security
- Comprehensive documentation for the new advanced API:
  - Security notes about entropy and collision probability at different byte counts
  - Examples showing shorter IDs (6 bytes → 8 chars) and longer IDs (16 bytes → 22 chars)
  - Clear warnings that the standard functions are recommended for most users
- New constant `MAX_BYTES` (32) to limit maximum ID size
- 12 new unit tests covering:
  - Custom byte lengths (6, 8, 10, 16, 32 bytes)
  - URL-safety verification for all sizes
  - Uniqueness verification
  - Panic behavior for invalid inputs (0 bytes, >32 bytes, <8 bytes for ordered)
  - Timestamp inclusion for ordered IDs with custom lengths

### Changed
- **Internal refactoring** (no breaking changes to existing API):
  - Extracted `generate_random_id(num_bytes: usize)` helper function
  - Extracted `generate_ordered_id(num_bytes: usize)` helper function (requires `std`)
  - `short_id()` and `short_id_ordered()` now call the helper functions with `num_bytes = 10`
- Enhanced crate-level documentation with "Advanced: Custom Length IDs" section
- Updated README with advanced API usage guide and examples
- Improved time-ordered ID example to use microsecond sleep (2μs) to better demonstrate microsecond precision

## [0.3.0] - 2025-11-18

### Added
- **Convenience macros** for ergonomic ID generation:
  - `id!()` - Shorthand for `short_id()`
  - `ordered_id!()` - Shorthand for `short_id_ordered()`
- **`ShortId` newtype wrapper** for typed ID handling:
  - `ShortId::random()` - Creates a random ID
  - `ShortId::ordered()` - Creates a time-ordered ID
  - `as_str(&self) -> &str` - Returns string slice
  - `into_string(self) -> String` - Consumes and returns inner String
  - Implements: `Clone`, `Eq`, `PartialEq`, `Ord`, `PartialOrd`, `Hash`, `Debug`, `Display`, `AsRef<str>`
  - `From<String>` and `From<ShortId> for String` conversions
- Enhanced examples demonstrating all API variants
- Comprehensive integration tests for new features

### Changed
- Updated `examples/basic.rs` to showcase functions, macros, and typed wrapper
- Expanded documentation with examples for all API variants

## [0.2.3] - 2025-11-16

### Changed
- **BREAKING**: `short_id_ordered()` now uses **microseconds** (8 bytes) instead of seconds (4 bytes) for the timestamp
  - Provides excellent time resolution (1,000,000 steps per second) for high-frequency ID generation
  - Timestamp: 8 bytes microseconds (was 4 bytes seconds), Random: 2 bytes (was 6 bytes)
  - Still 10 bytes total, still 14 characters after encoding
  - IDs created within the same **microsecond** differ by their random component (65,536 variations)
  - Range: ~584,542 years from Unix epoch (plenty for any application)

## [0.1.0] - 2025-11-14

### Added
- Initial release of `short-id` crate
- `short_id()` function for generating random, URL-safe short IDs
  - Generates 10 random bytes encoded as 14-character base64url string
  - Cryptographically secure using `OsRng`
  - No special characters (URL-safe: only `A-Z`, `a-z`, `0-9`, `-`, `_`)
- `short_id_ordered()` function for time-ordered short IDs
  - Includes 4-byte Unix timestamp prefix + 6 random bytes
  - Requires `std` feature (enabled by default)
  - Useful for IDs with temporal information
- `no_std` support with `alloc`
  - `std` feature enabled by default
  - `short_id()` works in `no_std` + `alloc` environments
  - `short_id_ordered()` requires `std` feature
- Comprehensive documentation
  - Crate-level docs with quick start guide
  - Function-level docs with multiple examples
  - All examples validated as doctests
- Complete test coverage
  - Unit tests for both functions
  - Integration tests
  - Doc tests (10 examples)
- Example code (`examples/basic.rs`)
  - Demonstrates both `short_id()` and `short_id_ordered()`
  - Works in both `std` and `no_std` modes
- GitHub Actions CI workflow
  - Tests on stable, beta, and nightly Rust
  - Runs formatting, clippy, and all tests
  - Validates both `std` and `no_std` builds
- MIT License
- Professional README with usage examples

[Unreleased]: https://github.com/lioriz/short-id/compare/v0.6.3...HEAD
[0.6.3]: https://github.com/lioriz/short-id/compare/v0.6.2...v0.6.3
[0.6.2]: https://github.com/lioriz/short-id/compare/v0.6.1...v0.6.2
[0.6.1]: https://github.com/lioriz/short-id/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/lioriz/short-id/compare/v0.5.1...v0.6.0
[0.5.1]: https://github.com/lioriz/short-id/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/lioriz/short-id/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/lioriz/short-id/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/lioriz/short-id/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/lioriz/short-id/compare/v0.2.3...v0.3.0
[0.2.3]: https://github.com/lioriz/short-id/compare/v0.1.0...v0.2.3
[0.1.0]: https://github.com/lioriz/short-id/releases/tag/v0.1.0

