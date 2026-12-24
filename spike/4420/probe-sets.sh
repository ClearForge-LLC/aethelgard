#!/usr/bin/env bash
# AET-WO-4420 (1): which toolchain `build` gets outside the repository (its scratch), and KiCad's set with the kiface
# modules' own library closure. Read-only, in the pinned image.
set -u
[ -e /run/.containerenv ] || exit 2
cd /tmp && echo "outside /repo, rustup's active toolchain: $(rustup show active-toolchain 2>&1 | head -1)"
echo "rustup default: $(rustup default 2>&1)"
echo "installed: $(ls /opt/rustup/toolchains | tr '\n' ' ')"
for t in /opt/rustup/toolchains/*; do echo "$(basename $t): files=$(find $t -type f | wc -l) bytes=$(find $t -type f -printf '%s\n' | awk '{s+=$1} END {print s}')"; done
libs() { ldd "$1" | awk '/=>/ {print $3}' | xargs readlink -f; }
{ echo /usr/bin/kicad-cli; ls /usr/bin/_*.kiface; libs /usr/bin/kicad-cli; for k in /usr/bin/_*.kiface; do libs $k; done; } | sort -u > /tmp/kicad-set
echo "kicad-cli + every kiface + the closure of each: files=$(wc -l < /tmp/kicad-set) bytes=$(xargs stat -c %s < /tmp/kicad-set | awk '{s+=$1} END {print s}')"
s=$EPOCHREALTIME; xargs cat < /tmp/kicad-set > /dev/null; xargs sha256sum < /tmp/kicad-set > /dev/null; e=$EPOCHREALTIME
echo "warm sha256: $(awk -v a=$s -v b=$e 'BEGIN {printf "%.2f", b - a}') s (includes one cat)"
echo "libs beyond kicad-cli's own closure: $(comm -13 <({ echo /usr/bin/kicad-cli; libs /usr/bin/kicad-cli; } | sort -u) /tmp/kicad-set | grep -v kiface | wc -l)"
