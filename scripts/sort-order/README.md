# Sort order of ordered IDs

These scripts measure how ordered IDs created by 0.2 through 0.5 sorted as strings, and check the
format that replaced them in 0.6.0. They are not part of the published crate. The results are
explained in [The sort order bug](../../docs/SORT-ORDER-BUG.md).

| Script | What it shows | Needs |
|---|---|---|
| `measure.py [seed]` | How often two old IDs are in the wrong order, by the time between them, and the moments when new IDs jump back | Python 3.9 |
| `old-tests.sh [runs]` | How often the ordering tests of 0.5.0 failed | Rust, access to crates.io, and a clone with tags |
| `loop.sh [version...]` | How often IDs from a fast loop are in the wrong order in 0.6.2 and 0.6.3, and how far the timestamps run ahead of the clock | Rust 1.85, and access to crates.io |
| `collation.sql` | How many 0.6 IDs a language-aware collation puts in the wrong order | PostgreSQL with ICU |

`measure.py` gives the same output every time for the same seed, and `collation.sql` always uses the
same IDs. Its second number can change with the ICU version. `old-tests.sh` depends on the clock, so
expect about 5% of runs to fail, not an exact number, and a little more on a busy computer. The
results of `loop.sh` depend on the speed of the computer.
