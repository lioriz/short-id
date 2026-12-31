#!/usr/bin/env bash
# Run the three ordering tests of short-id 0.5.0 many times, from a clone that has the v0.5.0 tag.
# A run counts as failed if at least one of the three tests fails.
# Usage: old-tests.sh [runs]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
runs=${1:-1500}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git archive v0.5.0 | tar x -C "$work"
bin=$(cd "$work" && cargo test --all-features --test integration --no-run --message-format=json |
      sed -n 's/.*"executable":"\([^"]*integration-[^"]*\)".*/\1/p' | tail -1)
[ -x "$bin" ] || { echo "could not build the 0.5.0 tests" >&2; exit 1; }
failed=0
for _ in $(seq "$runs"); do
  "$bin" sorts_by_creation_time >/dev/null 2>&1 || failed=$((failed + 1))
  sleep "0.0$((RANDOM % 10))"            # start each run at a different point in the cycle
done
echo "$failed of $runs runs failed"
