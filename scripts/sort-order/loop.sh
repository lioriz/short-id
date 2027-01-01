#!/usr/bin/env bash
# How do ordered IDs sort when a loop creates them without a pause?
# Downloads each version from crates.io and tests it in a temporary project.
# Usage: loop.sh [version...]   (0.6.0 or later, default: 0.6.2 0.6.3)
set -euo pipefail

[ $# -gt 0 ] || set -- 0.6.2 0.6.3
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
mkdir "$dir/src"

cat > "$dir/src/main.rs" <<'RUST'
use short_id::{ShortId, short_id_ordered};
use std::time::{SystemTime, UNIX_EPOCH};

// Each measurement runs in its own process, so that one burst cannot affect the other
fn main() {
    if std::env::args().any(|arg| arg == "order") {
        let ids: Vec<String> = (0..200_000).map(|_| short_id_ordered()).collect();
        let pairs = ids.len() - 1;
        let wrong = ids.windows(2).filter(|pair| pair[1] < pair[0]).count();
        let equal = ids.windows(2).filter(|pair| pair[1] == pair[0]).count();
        let percent = 100.0 * wrong as f64 / pairs as f64;
        println!("  {wrong} of {pairs} IDs sorted before the previous one ({percent:.1}%), {equal} were equal to it");
    } else {
        let mut last = ShortId::ordered();
        for _ in 1..1_000_000 {
            last = ShortId::ordered();
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_micros() as i64;
        let ahead = (last.timestamp_micros() as i64 - now).max(0) / 1_000;
        println!("  after 1,000,000 IDs, the last timestamp was {ahead} ms ahead of the clock");
    }
}
RUST

for version in "$@"; do
    printf '[package]\nname = "loop"\nversion = "0.0.0"\nedition = "2024"\n\n[dependencies]\nshort-id = "=%s"\n' \
        "$version" > "$dir/Cargo.toml"
    echo "short-id $version"
    rm -f "$dir/Cargo.lock"
    for measurement in order ahead; do
        cargo run --quiet --release --manifest-path "$dir/Cargo.toml" -- "$measurement"
    done
done
