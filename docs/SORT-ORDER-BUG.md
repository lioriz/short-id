# The sort order bug

Ordered IDs created by short-id 0.2 through 0.5 often sort in the wrong order. Version 0.6.0 fixed
IDs with different timestamps, and 0.6.3 fixed IDs created in a fast loop. This page explains what
went wrong, how often, and what to check in your own code.

*Claude, an AI assistant, ran the measurements and wrote this page for the maintainer.*

## Who is affected

| Version | Dates | Order of ordered IDs, compared as strings |
|---|---|---|
| 0.2 to 0.5 | November 16, 2025 to December 25, 2026 | Often wrong, even for IDs created days apart |
| 0.6.0 to 0.6.2 | December 25, 2026 to January 1, 2027 | Wrong only for IDs from the same microsecond |
| 0.6.3 and later | since January 1, 2027 | Right within one running process. Between processes it depends on their clocks, and IDs from the same microsecond have no defined order |

Random IDs are not affected, because they have no order. Version 0.1.0 had a different format with
the same alphabet, so it has the same kind of problem, but it was not measured.

By January 1, 2027, nobody had opened an issue about this.

**What to do:** if you sort ordered IDs from 0.5 or earlier, upgrade before July 24, 2027, when
[the order gets worse](#it-gets-worse-in-july-2027). If you store IDs, read the
[migration guide](MIGRATION-0.5-TO-0.6.md) first, because old and new IDs do not mix freely.

## What went wrong

An old ordered ID was an 8-byte timestamp in microseconds and 2 random bytes, written in base64url.
The timestamp came first and was big-endian, so the raw bytes sorted correctly. The text did not.

Here are two old IDs created two days apart, with the random bytes set to zero:

```text
2026-12-29 00:00 UTC   AAZjuniuAAAAAA
2026-12-31 00:00 UTC   AAZj4rRcwAAAAA
```

The fifth character goes from `u` to `4`. In base64url, digits come after letters. In ASCII, every
digit comes before every letter, so the newer ID sorts first:

```text
base64url:  A-Z  a-z  0-9  -  _
ASCII:      -  0-9  A-Z  _  a-z
```

An ID jumps back each time a character goes from `z` to `0`, or from `9` to `-`. This property of
base64 is well known. Choosing it for IDs that must sort was the mistake.

## How often the order was wrong

Each row is a simulation of 200,000 pairs of old IDs. The first ID of each pair has a random creation
time in 2026, and each ID has its own random bytes. Real IDs often come in bursts, so the rate in
your data can differ.

| Time between the two IDs | Pairs in the wrong order |
|---:|---:|
| 1 microsecond | 8% |
| 1 millisecond | 4% |
| 1 second | 20% |
| 1 hour | 19% |
| 1 day | 10% |
| 1 week | 19% |
| 2 weeks | 0 of 200,000 |

The rate goes up and down because each gap moves a different character, by a different number of
steps. One millisecond moves the ninth character by about one step out of 64, so it rarely crosses
from the letters to the digits. One hour moves the sixth character by about 13 steps, so it crosses
much more often. In a separate run with 200 different gaps between 5 microseconds and ten days, the
rate was between 3% and 21%.

## It gets worse in July 2027

At two weeks the order was right only because the fourth character has not reached a digit yet. It
will on July 24, 2027, at 01:40 UTC. From then on and for 140 days, every ordered ID that 0.5 or
earlier creates will sort before all those it created until then.

## Why the tests did not catch it

There was no test for the order until version 0.5.0 (April 2026). That version added three, all like
this one:

```rust
let id1 = short_id_ordered();
std::thread::sleep(std::time::Duration::from_millis(2));
let id2 = short_id_ordered();
assert!(id1 < id2);
```

They read the real clock, so they could only check the moment they happened to run. In 1,500 runs of
all three together, at least one failed in 81 runs, about 5%. They also ran rarely, because there
were no commits between April 3 and December 24, 2026. The bug was found in December 2026, in a
stress test of the library.

With the alphabet in a constant, this line would have failed every time:

```rust
assert!(ALPHABET.is_sorted());
```

## The fix in 0.6.0

Version 0.6.0 uses the same 64 characters in ASCII order. A larger value now always has a larger
character code, so for IDs of the same length, string order is byte order. Firebase push IDs have
used this alphabet since at least 2015, with the comment
["Modeled after base64 web-safe chars, but ordered by ASCII"](https://gist.github.com/mikelehen/3596a30bd69384624c11).

The same release shortened the timestamp from 8 bytes to 7 to make room for a third random byte. As
a result, new ordered IDs start with `0` and old ones with `A`, so every new ID sorts before every
old one. The release notes did not say so. The migration guide was added six days later.

## The fix in 0.6.3

Two IDs from the same microsecond differ only in their random bytes, and a fast loop creates several
IDs in each microsecond. Of 200,000 IDs created in a loop with 0.6.2, about a third sorted before the
previous one.

Since 0.6.3 the crate remembers the last timestamp it used in the process. If the clock has not
passed it, the new ID takes the next microsecond. IDs from one running process therefore increase in
the order in which they are created, on any thread, and never repeat. The format did not change.

This is the order of creation, not of storage. If two threads each create an ID and then save it, the
later ID can still be saved first.

The fix has a cost: after a fast burst, or after the clock was set back, timestamps run ahead of the
clock until it catches up. Until then, the IDs of this process sort after those that another process
creates at the same moment. In one test, one million IDs in a row ended about 0.7 seconds ahead.

## What to check in your own code

- **The alphabet is in ASCII order**, if you sort encoded bytes as strings.
- **The database column compares bytes.** Of 4,999 pairs of neighbours among test IDs in the new
  format, one millisecond apart, 312 were in the wrong order in PostgreSQL 16.16 with the collation
  `en-US-x-icu` (ICU collation version 153.121). With `COLLATE "C"`, none were.
- **The tests choose their own timestamps** instead of using the current time.
- **IDs created without a pause between them are tested too.**

If you can, sort by a `created_at` column. If you do not need an ID this short, look at UUIDv7 and
[ULID](https://github.com/ulid/spec) first. Both have a specification and more random bits: up to 74
and 80, where a default ordered short-id has 24.

## Reproduce the numbers

The [scripts](https://github.com/lioriz/short-id/tree/main/scripts/sort-order) reproduce the table,
the July 2027 date, the failing tests, the PostgreSQL result and the two measurements in a fast loop.
The numbers from the loop depend on the speed of the computer.
