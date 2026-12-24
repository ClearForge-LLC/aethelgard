#!/usr/bin/env bash
# AET-WO-4420 (1): the image's stock stm32h7 .repl files against v0.1.0's MANIFEST, and v0.1.0's ledger shape. Read-only.
set -u
[ -e /run/.containerenv ] || exit 2
for f in platforms/cpus/stm32h7.repl platforms/cpus/stm32h743.repl platforms/cpus/stm32h753.repl; do echo "image $f $(sha256sum /opt/renode/$f | cut -c1-64)"; done
echo "v0.1.0 MANIFEST first line: $(head -1 /opt/renode/tviburi/MANIFEST)"
grep '^stock' /opt/renode/tviburi/MANIFEST || echo "v0.1.0 MANIFEST has no stock lines"
echo "v0.1.0 ledger line 1: $(head -1 /opt/renode/tviburi/LEDGER.jsonl)"
echo "v0.1.0 ledger line 2 keys: $(sed -n 2p /opt/renode/tviburi/LEDGER.jsonl | grep -o '"[a-z_]*":' | tr -d '":' | tr '\n' ' ')"
echo "v0.1.0 ledger rows: $(wc -l < /opt/renode/tviburi/LEDGER.jsonl)"
