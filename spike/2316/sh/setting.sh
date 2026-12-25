#!/bin/bash
# AET-WO-2316 step 0 item 3: a setting's copy of the CLI's capture (2315's cli12/2), never a hand edit. Its monitor
# lines go after the platform loads (the machine and its time source exist then) and before the ELF.
# Usage: setting.sh NAME 'monitor line; monitor line'   ->  ~/.cache/aet-2316/cap/NAME/{argv.bin,cwd.txt,tool/}
set -eu
case ${1:-} in ''|cli12*|*/*) echo "setting.sh NAME 'lines'" >&2; exit 64;; esac
SRC=$HOME/.cache/aet-2316/cap/cli12/2
DST=$HOME/.cache/aet-2316/cap/$1
rm -rf "$DST"
mkdir -p "$DST"
cp -a "$SRC/cwd.txt" "$SRC/tool" "$DST/"
gawk -v add="$2" 'BEGIN { RS = "\0"; ORS = "\0" }
  prev == "-e" { if (sub(/machine LoadPlatformDescription @[^;]*; /, "&" add "; ") != 1) { print "no insertion point" > "/dev/stderr"; exit 1 } }
  { print; prev = $0 }' "$SRC/argv.bin" > "$DST/argv.bin"
echo "$1: $2" >> "$HOME/.cache/aet-2316/kit/settings.log"
