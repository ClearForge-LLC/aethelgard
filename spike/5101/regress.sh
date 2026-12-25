#!/usr/bin/env bash
# AET-WO-5101 regression proof (architect, 2026-12-25T00:45Z): the copied
# reader, run at 8225ebd1 with 1219's own dump, reproduces
# spike/1219/out/inventory.json byte for byte.
#
# Usage: regress.sh <a checkout of 8225ebd1> <scratch dir>
#   e.g. git worktree add --detach /scratch/forge/aethelgard-5101-reg 8225ebd1
#
# 1219's dump (~/.cache/aet-1219/dump.jsonl, sha256 c50da70c…) keys each
# record by the absolute path of 1219's worktree, /home/forge/aethelgard-1219,
# which no longer exists. The reader matches a specification to its dump
# record by that path, so the prefix is rewritten to the checkout's in a
# scratch copy; no other byte of the dump changes.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
co=$(cd "$1" && pwd)
s=$2
[ "$(git -C "$co" rev-parse HEAD)" = 8225ebd17a1642e1f16a0235934f0a12258b8670 ] || { echo "not 8225ebd1: $co" >&2; exit 2; }
mkdir -p "$s"
sed "s|\"file\":\"/home/forge/aethelgard-1219/|\"file\":\"$co/|" "$HOME/.cache/aet-1219/dump.jsonl" > "$s/dump.jsonl"
cp "$here/citations.tsv" "$s/citations.tsv"
nice -n 10 python3 -I "$here/reader.py" --repo "$co" --dump "$s/dump.jsonl" --out "$s/out"
cmp "$s/out/inventory.json" "$here/../1219/out/inventory.json"
echo "regression: inventory.json identical to 1219's ($(sha256sum "$s/out/inventory.json" | cut -c1-16))"
