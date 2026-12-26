#!/bin/bash
# Gather WO §7's per-run files into spike/2316/out/runs/<setting>/<run>/, and sha256 for the files kept only in scratch.
set -eu
C=$HOME/.cache/aet-2316/runs O=/scratch/forge/aethelgard-2316/spike/2316/out
mkdir -p "$O/runs"
: > "$O/digests.txt"
for d in "$C"/*/r[0-9][0-9]; do
  s=$(basename "$(dirname "$d")") r=$(basename "$d")
  mkdir -p "$O/runs/$s/$r"
  for f in summary.json seconds.tsv setup.cmds setup.out woken.txt; do [ -e "$d/$f" ] && cp "$d/$f" "$O/runs/$s/$r/"; done
  for f in trace/trace.cbor state.tsv renode.log usart1.bin; do [ -e "$d/$f" ] && (cd "$C" && sha256sum "$s/$r/$f") >> "$O/digests.txt"; done
done
cp "$HOME/.cache/aet-2316/runs/tally.tsv" "$O/tally.tsv"
cp "$HOME/.cache/aet-2316/kit/caps.log" "$O/caps.log"
