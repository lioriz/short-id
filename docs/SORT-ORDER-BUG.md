# The sort order bug

Ordered IDs created by short-id 0.2 through 0.5 often sort in the wrong order. Version 0.6.0 fixed
the order of IDs with different timestamps, and 0.6.3 fixed it for IDs that one process creates in a
fast loop. Upgrading does not repair IDs that are already stored. If you do not use the crate, go to
[What to check in your own code](#what-to-check-in-your-own-code).

*Claude, an AI assistant, ran the measurements and wrote this page for the maintainer.*

## Who is affected

| Version | When it was the latest on crates.io | Order of ordered IDs, compared byte by byte |
|---|---|---|
| 0.2.0 to 0.5.1 | November 16, 2025 to December 25, 2026 | Often wrong, even for IDs created days apart |
| 0.6.0 to 0.6.2 | December 25, 2026 to January 1, 2027 | Follows the clock, but IDs from the same microsecond have no defined order |
| 0.6.3 and later | since January 1, 2027 | Right within one running process, with [three limits](#the-fix-in-063). Between processes, as in 0.6.0 to 0.6.2 |

Ordered IDs come from the functions with `ordered` in their name, and all lengths are affected.
Random IDs are not, because they have no order. Version 0.1.0 has the same kind of problem in
another format. Its rate was not measured.

It is not known whether anyone was affected. By January 1, 2027, nobody had opened an issue.

## What to do

- **You stored IDs from 0.5 or earlier:** read the [migration guide](MIGRATION-0.5-TO-0.6.md) before
  you upgrade. New ordered IDs sort before all old ones, and old ones stay out of order until you
  convert them.
- **You sort ordered IDs from 0.2 to 0.5:** upgrade to 0.6.3 or later before July 24, 2027, when
  [the order gets worse](#it-gets-worse-in-july-2027). For 0.1.0 that date is January 7, 2027.
- **You use 0.6.0 to 0.6.2:** run `cargo update -p short-id`. The format is the same.
- **You sort in a database:** the column [must compare bytes](#what-to-check-in-your-own-code).

Default 14-character IDs from 0.5 or earlier end in `A`, `Q`, `g` or `w`. If you created at least
one ordered ID a day for a month with 0.2 to 0.5, some of them are out of order.

## What went wrong

An old ordered ID was an 8-byte timestamp in microseconds followed by random bytes (2 by default).
All of it was written in base64url (URL-safe base64). The timestamp had its most significant byte
first, so the raw bytes sorted correctly. The text did not.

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

An ID jumps back when a character goes from `z` to `0`, or from `9` to `-`, and the characters
before it stay the same. This property of base64 is well known. Choosing base64url for IDs that must
sort was the mistake.

## How often the order was wrong

Each row is a simulation of 200,000 pairs of old IDs, the first created at a random time in 2026.
Real IDs often come in bursts, so the rate in your data can differ.

| Time between the two IDs | Pairs in the wrong order |
|---:|---:|
| 1 microsecond | 8% |
| 1 millisecond | 4% |
| 1 second | 20% |
| 1 hour | 19% |
| 1 day | 10% |
| 1 week | 19% |
| 2 weeks | 0 of 200,000 |

The rate depends on which character the gap moves, and how far. One millisecond moves the ninth
character by about one of its 64 steps, and one hour moves the sixth by about 13, so an hour crosses
a jump more often. Across 200 gaps between 5 microseconds and 10 days, the rate was about 3% to 21%.

## It gets worse in July 2027

The fourth character of an ID from 0.2 to 0.5 moves one step every 12.7 days. In 2026 it was always
a letter, so IDs two weeks apart were in order. On July 24, 2027, at 01:40 UTC, it reaches the
digits. For about 140 days from then, every new ordered ID from those versions will sort before all
those created until that moment.

In 0.1.0, which used a 4-byte timestamp in seconds, the same jump comes on January 7, 2027, at 21:13
UTC, and lasts about 133 days.

## Why the tests did not catch it

There was no test for the order until version 0.5.0 (April 2026) added three, written with the help
of an AI assistant. All were like this one:

```rust
let id1 = short_id_ordered();
std::thread::sleep(std::time::Duration::from_millis(2));
let id2 = short_id_ordered();
assert!(id1 < id2);
```

Two IDs created that close together are usually in the right order, even with the bug. When all
three tests were later run 1,500 times, at least one failed in 81 runs, about 5%. An AI assistant
found the bug when the maintainer asked it to go over edge cases and stress test the crate. The
0.5.1 release notes still described the bug as limited to IDs created microseconds apart.

With the alphabet in a constant, this line would have failed every time:

```rust
assert!(ALPHABET.is_sorted());
```

## The fix in 0.6.0

Version 0.6.0 uses the same 64 characters in ASCII order, so for IDs of the same length, string
order is byte order.

The timestamp also went from 8 bytes to 7, to make room for a third random byte. New ordered IDs
start with `0` today and old ones with `A`, so every new one sorts before every old one. The release
notes did not say so. The migration guide was added six days later.

## The fix in 0.6.3

A fast loop creates several IDs in each microsecond, and before 0.6.3 those differed only in their
random bytes. On one computer, about a third of 200,000 IDs from a loop with 0.6.2 sorted before the
previous one.

Since 0.6.3 the crate remembers the last timestamp it used in the process. If the clock has not
passed it, the new ID takes the next microsecond. So within one running process, on any thread, each
ID has a later timestamp than the one before.

Three limits remain:

- **Threads.** If two threads create IDs at the same time, either ID can be the smaller one, and the
  larger one can be saved first.
- **Copies of the crate.** Two copies in one program, for example a plugin with its own, behave like
  separate processes. So does a forked process.
- **Time.** After a fast burst, or after the clock was set back, timestamps run ahead of the clock
  until it catches up. Until then, these IDs sort after those that another process creates at the
  same moment. If the process restarts before the clock catches up, its new IDs can sort before its
  earlier ones. On one computer, a million IDs without a pause ended about 0.7 seconds ahead. Longer
  bursts go further.

## What to check in your own code

- **The alphabet is in ASCII order**, if you sort encoded bytes as strings. Hex is. Base64,
  base64url and standard base32 are not. If you cannot change the encoding, sort the decoded bytes.
- **The database column compares bytes**, not text by language rules. Its collation decides this. Of
  5,000 new IDs, created one millisecond apart, PostgreSQL 16.16 sorted 312 before the previous one
  with the collation `en-US-x-icu`, and none with `COLLATE "C"`. The README
  [covers MySQL](../README.md#what-ordered-means).
- **The tests choose their own timestamps** instead of using the current time.
- **IDs created without a pause between them are tested too.**

If you can, sort by a `created_at` column. If you do not need an ID this short, look at UUIDv7 and
[ULID](https://github.com/ulid/spec) first. Both have a specification and
[more random bits](../README.md#compared-with-other-ids) than a default ordered short-id.

## Reproduce the numbers

The [scripts](https://github.com/lioriz/short-id/tree/main/scripts/sort-order) reproduce the table
and the July 2027 date (`measure.py`, which needs only Python), the failing tests, the PostgreSQL
result and the two measurements in a fast loop. The results of the tests and the loop depend on the
computer.
