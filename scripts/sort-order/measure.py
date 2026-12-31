#!/usr/bin/env python3
"""Reproduce the numbers about ordered IDs in short-id 0.2 to 0.5.

Old format: 8-byte big-endian microsecond timestamp + 2 random bytes,
base64url without padding. New alphabet: the same 64 characters in ASCII order.

A pair is "in the wrong order" if the ID with the earlier timestamp is greater
as a string. Each ID gets its own random bytes. Python standard library only.

Usage: python3 measure.py [seed]
"""
import base64
import random
import sys
from datetime import datetime, timedelta, timezone

PAIRS = 200_000
OLD = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_"
NEW = "-0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz"
TO_NEW = str.maketrans(OLD, NEW)
EPOCH = datetime(1970, 1, 1, tzinfo=timezone.utc)
US, MS, S = 1, 1_000, 1_000_000
HOUR, DAY = 3_600 * S, 86_400 * S

rng = random.Random(int(sys.argv[1]) if len(sys.argv) > 1 else 1)


def micros(*date):
    return (datetime(*date, tzinfo=timezone.utc) - EPOCH) // timedelta(microseconds=1)


def when(us):
    return (EPOCH + timedelta(microseconds=us)).strftime("%Y-%m-%d %H:%M:%S UTC")


def old_id(us, rand=None):
    rand = rng.getrandbits(16) if rand is None else rand
    raw = us.to_bytes(8, "big") + rand.to_bytes(2, "big")
    return base64.urlsafe_b64encode(raw).decode().rstrip("=")


def wrong_order(gap, pairs):
    """Start times are uniform in 2026."""
    first, last = micros(2026, 1, 1), micros(2027, 1, 1)
    starts = (rng.randrange(first, last) for _ in range(pairs))
    return sum(old_id(t) > old_id(t + gap) for t in starts)


print("Example IDs, random bytes set to zero")
for day in (29, 31):
    print(f"  2026-12-{day} 00:00 UTC  {old_id(micros(2026, 12, day), 0)}")

print(f"\nPairs in the wrong order, {PAIRS:,} pairs per row")
for name, gap in [("1 microsecond", US), ("1 millisecond", MS), ("1 second", S),
                  ("1 hour", HOUR), ("1 day", DAY), ("1 week", 7 * DAY), ("2 weeks", 14 * DAY)]:
    bad = wrong_order(gap, PAIRS)
    print(f"  {name:<14} {bad:>6,}  {bad / PAIRS:6.1%}")

print("\nSweep: 200 gaps from 5 microseconds to 10 days, 5,000 pairs each")
rates = sorted(wrong_order(round(5 * (10 * DAY / 5) ** (i / 199)), 5_000) / 5_000 for i in range(200))
print(f"  lowest {rates[0]:.1%}, median {rates[100]:.1%}, highest {rates[-1]:.1%}")

print("\nMoments when an ID sorts before the one made a microsecond earlier")
for n, step, since, until in [(5, 2**34, micros(2026, 12, 1), micros(2027, 1, 1)),
                              (4, 2**40, micros(2025, 11, 16), micros(2027, 12, 1))]:
    for t in range((since // step + 1) * step, until, step):
        if old_id(t, 0) < old_id(t - 1, 65_535):
            print(f"  character {n}: {when(t)}  {old_id(t - 1, 65_535)} -> {old_id(t, 0)}")

print("\n200,000 IDs, one per microsecond: IDs that sort before the previous one")
start = micros(2026, 12, 24)
ids = [old_id(start + i) for i in range(200_000)]
new = [i.translate(TO_NEW) for i in ids]
print(f"  old alphabet {sum(b < a for a, b in zip(ids, ids[1:])):,}, "
      f"new alphabet {sum(b < a for a, b in zip(new, new[1:])):,}")

raw = sorted(rng.randbytes(10) for _ in range(100_000))
text = [base64.urlsafe_b64encode(r).decode().rstrip("=").translate(TO_NEW) for r in raw]
assert text == sorted(text) and "".join(sorted(OLD)) == NEW
print("  100,000 random 10-byte values: byte order equals string order in the new alphabet")
