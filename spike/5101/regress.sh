#!/usr/bin/env bash
# AET-WO-5101 regression proof (architect, 2026-12-25T00:45Z; reviewed
# 02:20Z): the copied reader, run at 8225ebd1, reproduces
# spike/1219/out/inventory.json byte for byte.
#
# Usage: regress.sh <a checkout of 8225ebd1> <scratch dir>
#   e.g. git worktree add --detach /scratch/forge/aethelgard-5101-reg 8225ebd1
#
# It builds its own dump at the checkout, as run.sh does (dump.rs is
# 1219's, byte for byte), so it needs no file from 1219's session. The
# independent review got the same inventory sha this way as from 1219's own
# dump (~/.cache/aet-1219/dump.jsonl).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
co=$(cd "$1" && pwd)
s=$(mkdir -p "$2" && cd "$2" && pwd)
[ "$(git -C "$co" rev-parse HEAD)" = 8225ebd17a1642e1f16a0235934f0a12258b8670 ] || { echo "not 8225ebd1: $co" >&2; exit 2; }
export PATH=$HOME/.cargo/bin:$PATH
mkdir -p "$s/dump/src"
cp "$here/dump.rs" "$s/dump/src/main.rs"
cat > "$s/dump/Cargo.toml" <<TOML
[package]
name = "aet-1219-dump"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
aethelgard-ir = { path = "$co/crates/aethelgard-ir" }
serde_json = "1"
TOML
cp "$co/Cargo.lock" "$s/dump/Cargo.lock"
nice -n 10 cargo build -q --release --offline --manifest-path "$s/dump/Cargo.toml" --target-dir "$s/target"
mapfile -t files < <(git -C "$co" ls-files '*.json' | sed "s|^|$co/|")
"$s/target/release/aet-1219-dump" "${files[@]}" > "$s/dump.jsonl"
cp "$here/citations.tsv" "$s/citations.tsv"
nice -n 10 python3 -I "$here/reader.py" --repo "$co" --dump "$s/dump.jsonl" --out "$s/out"
cmp "$s/out/inventory.json" "$here/../1219/out/inventory.json"
echo "regression: inventory.json identical to 1219's ($(sha256sum "$s/out/inventory.json" | cut -c1-16))"
