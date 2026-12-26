#!/usr/bin/env bash
# AET-WO-3311: deliver the kit at HEAD to KIT_DIR, then check it: every ELF by sha256sum -c against SHA256SUMS, the
# package ELF against the delivered MANIFEST.json through the kit's own manifest.sh, every other file by cmp against
# the commit, and bor.done against the 2026-12-24 sitting's. Run from the repository root, with bench/aet clean.
#   deliver.sh KIT_DIR ELF_DIR BOR_DONE      ELF_DIR holds the ELFs SHA256SUMS names
set -euo pipefail
K=${1:?}; E=${2:?}; B=${3:?}
git diff --quiet HEAD -- bench/aet fab/sentinel-01-bench/package || { echo "deliver: bench/aet or the package differs from HEAD" >&2; exit 2; }
KIT=(run.sh bor.sh probe.sh manifest.sh rows.tsv rank.tsv SHA256SUMS README.md)
mkdir -p "$K/elf"
for f in "${KIT[@]}"; do cp "bench/aet/$f" "$K/$f"; done
cp fab/sentinel-01-bench/package/MANIFEST.json "$K/"
cp fab/sentinel-01-bench/package/sentinel-01-bench.elf "$K/elf/"
for n in $(awk '{ print $2 }' bench/aet/SHA256SUMS); do cp "$E/$n" "$K/elf/$n"; done
cp "$B" "$K/bor.done"
git rev-parse HEAD > "$K/KIT-COMMIT"
# The checks, on the delivered copy.
(cd "$K/elf" && sha256sum -c ../SHA256SUMS)
. "$K/manifest.sh"
want=$(manifest_sha "$K/MANIFEST.json" sentinel-01-bench.elf)
[ "$(sha256sum "$K/elf/sentinel-01-bench.elf" | cut -d' ' -f1)" = "$want" ] && echo "sentinel-01-bench.elf: OK (MANIFEST.json ${want:0:12}…)"
for f in "${KIT[@]}"; do git show "HEAD:bench/aet/$f" | cmp - "$K/$f"; done
git show HEAD:fab/sentinel-01-bench/package/MANIFEST.json | cmp - "$K/MANIFEST.json"
cmp "$B" "$K/bor.done"
echo "delivered $(cat "$K/KIT-COMMIT") to $K: ${#KIT[@]} kit files, MANIFEST.json and bor.done by cmp; bor.sh $(sha256sum "$K/bor.sh" | cut -c1-12)…"
