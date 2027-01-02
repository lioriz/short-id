# Migrating from 0.5 to 0.6

Your code will most likely compile unchanged: 0.6 removes nothing from the 0.5 API. What changed is
the ID format. The same bytes are now written with a different alphabet, so IDs you stored earlier
and IDs you generate now do not mix freely.

This guide also applies to IDs created by 0.2.0 through 0.4, which use the same format as 0.5. If
you upgrade from those versions, 0.5.0 also had breaking API changes: see the
[changelog](../CHANGELOG.md).

Ordered IDs from 0.1.0 have a different timestamp, in whole seconds. Converted, they sort by that
timestamp, but after all other ordered IDs.

## Are you affected?

| What you do with IDs | What to do |
|---|---|
| Generate them and never store them (request IDs, logs, test data) | Nothing |
| Store random IDs as strings and compare them for equality | Nothing. Old and new IDs can share a column |
| Parse stored IDs into `ShortId` | [Old IDs are now rejected](#old-ids-are-rejected-by-shortid) |
| Sort stored ordered IDs | [New IDs sort before all old ones](#new-ordered-ids-sort-before-old-ones) |
| Sort ordered IDs and plan to stay on 0.5 | [Their order is wrong, and it gets worse in July 2027](#old-ordered-ids-do-not-sort-reliably) |
| Run 0.5 and 0.6 services that exchange `ShortId`s | [Upgrade them in the right order](#running-both-versions-at-once) |
| Read the timestamp out of ordered IDs with your own code | The timestamp is now 7 bytes, not 8, and the alphabet differs. Use `ShortId::timestamp_micros()` |

You also need Rust 1.85 or later.

## Telling old and new IDs apart

A default 14-character ID always shows its version in its last character:

- `A`, `Q`, `g` or `w`: created by 0.5 or earlier
- `-`, `F`, `V` or `k`: created by 0.6 or later

```rust
/// Works only for default 14-character IDs, not for custom lengths.
fn is_pre_0_6(id: &str) -> bool {
    id.len() == 14 && id.ends_with(['A', 'Q', 'g', 'w'])
}

assert!(is_pre_0_6("AAZj6J49GUCcrQ"));
assert!(!is_pre_0_6("0aEcbYohAcVGA-"));
```

It follows that an old default ID and a new one can never be equal.

Custom-length IDs do not always have such a marker. If you need to tell those apart, record the
version or creation time next to the ID.

## Old IDs are rejected by `ShortId`

`ShortId::try_from` and `ShortId::from_str` return `ShortIdError::InvalidString` for every ID
created by 0.5 or earlier. The `serde` feature is new in 0.6.0 and validates the same way, so a
field that held old IDs as `String` will fail to deserialize if you change its type to `ShortId`.

You have two choices.

**Keep old IDs as they are.** This is the safe choice when IDs have left your control, for example
in URLs, emails or other systems. Store and compare them as `String`, and parse into `ShortId` only
where you know the ID is new:

```rust
use short_id::{ShortId, ShortIdError};

enum StoredId {
    /// Created by 0.5 or earlier. Compare it as a string.
    Legacy(String),
    Current(ShortId),
}

fn read_id(s: String) -> Result<StoredId, ShortIdError> {
    if s.len() == 14 && s.ends_with(['A', 'Q', 'g', 'w']) {
        // Add your own character check here if the input is untrusted.
        return Ok(StoredId::Legacy(s));
    }
    ShortId::try_from(s).map(StoredId::Current)
}

assert!(matches!(read_id("AAZj6J49GUCcrQ".into()), Ok(StoredId::Legacy(_))));
assert!(matches!(read_id("0aEcbYohAcVGA-".into()), Ok(StoredId::Current(_))));
```

**Convert old IDs.** Do this only if you can update every place that holds the ID, including foreign
keys, in one step. [How to convert](#converting-old-ids) is below.

## Old ordered IDs do not sort reliably

This is the bug that 0.6.0 fixed. It is not limited to IDs created close together. In a simulation
of IDs created in 2026, with 200 different gaps between 5 microseconds and 10 days, about 3% to 21%
of pairs were in the wrong order. [The sort order bug](SORT-ORDER-BUG.md) explains why.

It gets worse if you stay on 0.2 to 0.5. From July 24, 2027, at 01:40 UTC, and for about 140 days,
every ordered ID that those versions create will sort before all the ordered IDs they created until
that moment. Upgrade before that date if you rely on the order.

## New ordered IDs sort before old ones

Old ordered IDs start with `A`. New ones start with `0`, which comes earlier in ASCII. In a column
that holds both, every new ID sorts before every old one, so "latest first" shows the wrong rows.

You can fix this in three ways:

- **Sort by a separate `created_at` column**, if you have one.
- **[Convert the old IDs](#converting-old-ids).** If the column compares bytes, converted IDs sort
  before all new ones, and in timestamp order among themselves.
- **Convert them only for sorting.** In PostgreSQL, for default-length IDs:

  ```sql
  ORDER BY
    CASE WHEN right(id, 1) IN ('A', 'Q', 'g', 'w')
      THEN translate(id,
        'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_',
        '-0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz')
      ELSE id
    END COLLATE "C"
  ```

  This puts old IDs first and in timestamp order, without changing the stored data. For "latest
  first", add `DESC` at the end. You can start using it before you upgrade.

  A plain index on `id` cannot serve this sort. For a large table, create one on the same
  expression: `CREATE INDEX ON events ((CASE ... END) COLLATE "C")`.

## Converting old IDs

Both encodings use 64 characters and pack bits the same way, so conversion replaces each character
with the one at the same position in the new alphabet. It works for random and ordered IDs of any
length, and different IDs stay different.

```rust
/// Converts an ID created by short-id 0.2.0 through 0.5 to the 0.6 alphabet.
/// Returns `None` if the string contains any other character.
///
/// Do not pass it an ID that is already in the new format: it cannot tell.
fn convert_pre_0_6(old: &str) -> Option<String> {
    const OLD: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    const NEW: &[u8; 64] = b"-0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz";
    old.chars()
        .map(|c| OLD.find(c).map(|i| char::from(NEW[i])))
        .collect()
}

use short_id::ShortId;

// An ordered ID created by 0.5.0
let converted = convert_pre_0_6("AAZj6J49GUCcrQ").unwrap();
assert_eq!(converted, "--OYu8sx5J1RfF");

let id = ShortId::try_from(converted).unwrap();
assert!(id < ShortId::ordered());
```

In PostgreSQL, for default-length IDs, the `translate` call
[above](#new-ordered-ids-sort-before-old-ones) does the same:

```sql
UPDATE events SET id = translate(...) WHERE right(id, 1) IN ('A', 'Q', 'g', 'w');
```

An ordinary foreign key to `id` makes this fail. With `ON UPDATE CASCADE` it works, and it updates
the other table too.

Before you convert real data:

- Back up first, and run the conversion only once. Converting an ID twice gives a different, wrong
  ID. For 14-character IDs, convert only those for which `is_pre_0_6` returns true.
- First upgrade every program that creates IDs. Otherwise, IDs in the old format keep arriving.
- Make the column compare bytes, before or after the conversion. Otherwise the converted IDs still
  sort wrongly. In PostgreSQL, this locks the table while it rebuilds the indexes:

  ```sql
  ALTER TABLE events ALTER COLUMN id TYPE text COLLATE "C";
  ```

- Links that contain the old ID stop working unless you keep a lookup from old to new.
- `timestamp_micros()` on a converted ordered ID returns the original timestamp divided by 256,
  because the old timestamp was one byte longer. Multiply by 256 to get the creation time to within
  256 microseconds.

## Running both versions at once

| | reads 0.5 IDs as `ShortId` | reads 0.6 IDs as `ShortId` |
|---|---|---|
| 0.5.0 | yes | yes |
| 0.5.1 | yes | **no** |
| 0.6 | **no** | yes |

If services pass IDs around as plain strings, you can upgrade them in any order. If they parse them
into `ShortId`:

1. First upgrade the services that read IDs, using the `StoredId` approach above so that they accept
   both formats.
2. Then upgrade the services that create IDs.

## Rolling back

IDs created by 0.6 stay in your data if you go back. As plain strings they are still fine to compare
for equality, but the ordered ones sort before every ordered ID from 0.5, older or newer. 0.5.0
still parses them into `ShortId`, and 0.5.1 does not.
