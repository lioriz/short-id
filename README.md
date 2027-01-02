# short-id

[![Crates.io](https://img.shields.io/crates/v/short-id.svg)](https://crates.io/crates/short-id)
[![Documentation](https://docs.rs/short-id/badge.svg)](https://docs.rs/short-id)

Compact 14-character URL-safe IDs for Rust, random or roughly time-ordered.

```rust
use short_id::{short_id, short_id_ordered};

let id = short_id();              // random, e.g. "X7K9mP2nQwE-Tk"
let event_id = short_id_ordered(); // starts with a timestamp, so it sorts by time
```

- **`short_id()`** gives 80 random bits. Use it for request IDs, correlation IDs, test data and
  public resource IDs.
- **`short_id_ordered()`** gives a microsecond timestamp followed by 24 random bits. Use it for
  log entries, events and jobs that should sort by time. It reveals when it was created and is
  much easier to guess than a random ID.

An ID is short because it carries fewer random bits than a UUID. Duplicates are unlikely, not
impossible: see [How many IDs are safe?](#how-many-ids-are-safe) and
[When not to use this](#when-not-to-use-this).

## Installation

```toml
[dependencies]
short-id = "0.6"
```

Upgrading from 0.5 or earlier? Ordered IDs from those versions
[often sort in the wrong order](docs/SORT-ORDER-BUG.md), and the encoding changed in 0.6.0. If you
store IDs, read the [migration guide](docs/MIGRATION-0.5-TO-0.6.md) first.

## How many IDs are safe?

If a duplicate would cause harm, put a unique constraint on the column and generate a new ID when
an insert conflicts. These figures tell you how often that will happen.

**Random IDs**: how many you can generate before the chance of *any* duplicate among them reaches:

| Bytes | Length | Random bits | 1 in a million | 1% | 50% |
|---:|---:|---:|---:|---:|---:|
| 4 | 6 | 32 | 93 | 9,300 | 77,000 |
| 6 | 8 | 48 | 24,000 | 2.4 million | 20 million |
| 8 | 11 | 64 | 6 million | 610 million | 5 billion |
| **10 (default)** | **14** | **80** | **1.6 billion** | **156 billion** | **1.3 trillion** |
| 16 | 22 | 128 | 2.6 × 10^16 | 2.6 × 10^18 | 2.2 × 10^19 |

**Ordered IDs** created by one running process are all different. IDs from different processes can
collide, but only within the same microsecond, so the rate matters, not the total. For default
14-character ordered IDs generated independently, for example on several machines:

| Sustained rate, all together | Average time between duplicates |
|---:|---:|
| 100 per second | about 100 years |
| 1,000 per second | about 1 year |
| 10,000 per second | about 4 days |
| 100,000 per second | about 1 hour |

For high rates use `short_id_ordered_with_bytes(16)`: 22 characters with 72 random bits.

## What "ordered" means

Ordered IDs sort by the timestamp inside them.

- **Within one running process**, every ordered ID sorts after all those created before it, on any
  thread. If two threads create IDs at the same time, either ID can be the smaller one. This needs
  0.6.3 or later: before that, IDs from the same microsecond had no defined order.
- **Between processes or machines, and after a restart**, the order follows the clocks and not the
  real sequence of events. IDs from the same microsecond have no defined order. The same is true
  between two copies of the crate in one program, for example a plugin with its own.
- The timestamp is the system clock, or one microsecond after the previous ordered ID if the clock
  has not passed that yet. So after a burst of more than one ID per microsecond, or after the clock
  was set back, timestamps run ahead of the clock until it catches up or the process restarts.
- Sorting must compare bytes, as Rust strings do. Many databases compare text by language rules
  instead, which breaks the order. In PostgreSQL declare the column `COLLATE "C"`; in MySQL use a
  binary collation such as `utf8mb4_bin`. A case-insensitive collation is worse: it also treats
  different IDs as equal, for random IDs too.

## Compared with other IDs

| | Length | Random bits | Timestamp | Sorts by time | Standard |
|---|---:|---:|---|---|---|
| `short_id()` | 14 | 80 | none | no | no |
| `short_id_ordered()` | 14 | 24 | microseconds | yes, roughly | no |
| Nano ID (default) | 21 | 126 | none | no | no, but available in many languages |
| ULID | 26 | 80 | milliseconds | yes | public spec |
| UUIDv7 | 36 | 74 | milliseconds | yes | RFC 9562 |

Choose `short-id` when a short string matters more than the extra random bits or a shared standard.

## When not to use this

- **Session tokens, API keys, password-reset links and other secrets.** Being hard to guess is only
  one part of a safe token; expiry, storage and revocation are up to you. If you do build one with
  this crate, use at least `short_id_with_bytes(16)` and never an ordered ID.
- **IDs that must not reveal when they were created.** Use random IDs, not ordered ones.
- **An order that several processes or machines agree on.** You need a database sequence or another
  coordinated generator.
- **Primary keys at high volume or across many systems.** UUIDv7 has more random bits, a standard
  and native database types.
- **Exchange with other languages or systems** that expect a known ID format.

## Usage

### Time-ordered IDs

```rust
use short_id::short_id_ordered;

let id1 = short_id_ordered();
let id2 = short_id_ordered();

assert!(id1 < id2);
```

### Typed wrapper

```rust
use short_id::ShortId;

let random = ShortId::random();
let ordered = ShortId::ordered();
let created_at = ordered.timestamp_micros(); // microseconds since the Unix epoch

// Convert to and from strings. Parsing validates the ID.
let s: String = random.into();
let parsed = ShortId::try_from(s).unwrap();
```

Random and ordered IDs share this type, and nothing in the string tells them apart. Sorting and
`timestamp_micros()` are meaningful only for IDs you know are ordered.

### Custom lengths

You choose the number of bytes. In ordered IDs the first 7 bytes hold the timestamp and the rest are
random.

```rust
use short_id::{short_id_with_bytes, short_id_ordered_with_bytes};

let short = short_id_with_bytes(6).unwrap();
assert_eq!(short.len(), 8);

let long = short_id_with_bytes(16).unwrap();
assert_eq!(long.len(), 22);

let ordered = short_id_ordered_with_bytes(16).unwrap();
assert_eq!(ordered.len(), 22);
```

Pick the size from the [tables above](#how-many-ids-are-safe). `ShortId` holds only the default
14-character size; other lengths are plain `String`s.

### Macros

```rust
use short_id::{id, ordered_id};

let random = id!();          // Same as short_id()
let ordered = ordered_id!(); // Same as short_id_ordered()
```

## API overview

| Item | Returns | Needs `std` |
|---|---|---|
| `short_id()`, `id!()` | `String` | no |
| `short_id_ordered()`, `ordered_id!()` | `String` | yes |
| `short_id_with_bytes(1..=32)` | `Result<String, ShortIdError>` | no |
| `short_id_ordered_with_bytes(8..=32)` | `Result<String, ShortIdError>` | yes |
| `ShortId::random()` | `ShortId` | no |
| `ShortId::ordered()` | `ShortId` | yes |
| `ShortId::as_str()` | `&str` | no |
| `ShortId::timestamp_micros()` | `u64` | yes |

`ShortId` implements `Display`, `AsRef<str>`, `FromStr`, `TryFrom<String>`, `TryFrom<&str>`, `Ord`
and `Hash`, and converts into `String`.

Random bytes come from the operating system through [`getrandom`](https://docs.rs/getrandom).
Generating an ID panics if that source is unavailable, and generating an ordered ID panics if the
system clock is set before 1970.

IDs use only `A-Z`, `a-z`, `0-9`, `-` and `_`. The alphabet is in ASCII order, unlike base64url, so
that ordered IDs sort correctly as strings.

## Features

- `std` (default): ordered IDs and `timestamp_micros()`, which need the system clock
- `serde`: `Serialize` and `Deserialize` for `ShortId`, as a validated string

### `no_std`

Without `std` the crate needs only `alloc`:

```toml
[dependencies]
short-id = { version = "0.6", default-features = false }
```

On targets with no operating system, `getrandom` has no random source of its own and will not
compile until you
[provide a custom backend](https://docs.rs/getrandom/latest/getrandom/#custom-backend).

## Rust version

Edition 2024, MSRV 1.85, checked in CI.

## Contributing

Contributions are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md). To report a vulnerability, see
[SECURITY.md](SECURITY.md). Maintainers: see [RELEASE.md](RELEASE.md).

## License

MIT
