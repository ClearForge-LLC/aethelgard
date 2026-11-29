#!/bin/sh
# container/check-tviburi.sh: the binding check of the Tviburi release the tools image carries (AET-WO-4417b, ruled
# 2026-11-29T18:59Z), on the built image. POSIX sh, tar, head, tail, sed, grep, cmp, wc and sha256sum only.
#
#   sh container/check-tviburi.sh check DIR PINS [RENODE_ROOT]
#   sh container/check-tviburi.sh planted DIR PINS RENODE_ROOT
#
# DIR is where the image put the release (/opt/renode/tviburi), PINS is container/TVIBURI. `check` holds, from the
# release's own MANIFEST, what Tviburi's spike/2100/consumer-verify.sh (Tviburi 53478fa, MIT OR Apache-2.0) holds of the
# tarball:
#   - the tarball holds exactly the four files, each once (its own sha256 is checked by the Dockerfile at build);
#   - the MANIFEST's sha256 is PINS' `release` (the release hash, never a name or a path: Tviburi RUL-10 (c));
#   - `file <sha> TviburiRelease.cs.template` is the template's bytes;
#   - `overlay <sha> <n> Tviburi.cs` is Tviburi.cs's first n bytes, and its tail is exactly the template with its one
#     placeholder replaced by the MANIFEST's sha256;
#   - LEDGER.jsonl's first line names the release, its other lines hash to `ledger-rows`, and the whole is PINS' `ledger`;
#   - with RENODE_ROOT, its Renode.dll and Infrastructure.dll are the `build` lines' sha256s;
# and, beyond the tarball:
#   - the four files in DIR are the tarball's, byte for byte (what a run reads is what was bound);
#   - DIR/model holds exactly the MANIFEST's ten `source … model/stm32h7-*-restate.repl` files, each with its line's sha256.
# Exit 0 and "TVIBURI BOUND" only if all hold; otherwise the first that failed, and exit 1.
# `planted` runs `check` on DIR (it must pass), then on six copies, each of which must fail, each caught by a different
# check: a byte of the tarball's MANIFEST changed, one byte of Tviburi.cs changed alike in the tarball and as extracted (which
# only the overlay's own line catches), a byte of the extracted Tviburi.cs alone, a byte
# of a restate file, PINS with another release hash, and PINS with another ledger hash. Exit 0 only if all seven are as said.
set -eu
mode=${1:-}
case $mode in check|planted) ;; *) echo "usage: check-tviburi.sh check|planted DIR PINS [RENODE_ROOT]" >&2; exit 2;; esac
dir=$2 pins=$3 root=${4:-}
pin() { sed -n "s/^$1 //p" "$pins"; }
sha() { sha256sum | cut -c1-64; }

check() {
  (
  d=$1 p=$2 r=$3
  no() { echo "TVIBURI UNBOUND: $*"; exit 1; }
  want() { sed -n "s/^$1 //p" "$p"; }
  tar=$d/tviburi-release.tar
  [ -f "$tar" ] || no "$tar is absent"
  four="LEDGER.jsonl MANIFEST Tviburi.cs TviburiRelease.cs.template "
  [ "$(tar -tf "$tar" | LC_ALL=C sort | tr '\n' ' ')" = "$four" ] || no "the tarball's members are not exactly the four files"
  x=$(mktemp -d)
  trap 'rm -rf "$x"' EXIT
  tar -C "$x" -xf "$tar"
  m=$(sha <"$x/MANIFEST")
  [ "sha256:$m" = "$(want release)" ] || no "the MANIFEST is sha256:$m, not the pinned $(want release)"
  M=$x/MANIFEST
  t=$(sed -n 's/^file \([0-9a-f]\{64\}\) TviburiRelease\.cs\.template$/\1/p' "$M")
  [ -n "$t" ] && [ "$(sha <"$x/TviburiRelease.cs.template")" = "$t" ] || no "the template's bytes"
  o=$(sed -n 's/^overlay \([0-9a-f]\{64\}\) [0-9]* Tviburi\.cs$/\1/p' "$M")
  n=$(sed -n 's/^overlay [0-9a-f]\{64\} \([0-9]*\) Tviburi\.cs$/\1/p' "$M")
  [ -n "$o" ] && [ "$(head -c "$n" "$x/Tviburi.cs" | sha)" = "$o" ] || no "Tviburi.cs's first $n bytes"
  [ "$(grep -o '@@MANIFEST_SHA256@@' "$x/TviburiRelease.cs.template" | wc -l)" -eq 1 ] || no "the template's placeholder is not there once"
  sed "s/@@MANIFEST_SHA256@@/$m/" "$x/TviburiRelease.cs.template" >"$x/tail.expected"
  [ "$(wc -c <"$x/Tviburi.cs")" -eq $((n + $(wc -c <"$x/tail.expected"))) ] || no "Tviburi.cs's length is not the overlay's plus the filled template's"
  [ "$(tail -c +$((n + 1)) "$x/Tviburi.cs" | sha)" = "$(sha <"$x/tail.expected")" ] || no "Tviburi.cs's tail is not the template filled with sha256:$m"
  [ "$(head -n 1 "$x/LEDGER.jsonl")" = "{\"ledger\":\"tviburi\",\"release\":\"sha256:$m\",\"schema\":2}" ] || no "LEDGER.jsonl's first line does not name the release"
  l=$(sed -n 's/^ledger-rows \([0-9a-f]\{64\}\) LEDGER\.jsonl$/\1/p' "$M")
  [ -n "$l" ] && [ "$(tail -n +2 "$x/LEDGER.jsonl" | sha)" = "$l" ] || no "LEDGER.jsonl's rows"
  [ "sha256:$(sha <"$x/LEDGER.jsonl")" = "$(want ledger)" ] || no "LEDGER.jsonl is not the pinned $(want ledger)"
  if [ -n "$r" ]; then
    for asm in renode:Renode.dll infrastructure:Infrastructure.dll; do
      w=$(sed -n "s/^build ${asm%%:*} [^ ]* \([0-9a-f]\{64\}\)$/\1/p" "$M")
      [ -n "$w" ] && [ -f "$r/${asm#*:}" ] && [ "$(sha <"$r/${asm#*:}")" = "$w" ] || no "$r/${asm#*:} is not the assembly the release names"
    done
  fi
  sed -n 's/^source \([0-9a-f]\{64\}\) \(model\/stm32h7-[a-z0-9]*-restate\.repl\)$/\1 \2/p' "$M" >"$x/restate"
  [ "$(wc -l <"$x/restate")" -eq 10 ] || no "the MANIFEST names $(wc -l <"$x/restate") restate files, not 10"
  [ "$(ls -A "$d/model" | LC_ALL=C sort | tr '\n' ' ')" = "$(sed 's/^[0-9a-f]* model\///' "$x/restate" | LC_ALL=C sort | tr '\n' ' ')" ] \
    || no "$d/model holds other than the MANIFEST's ten restate files"
  while read -r h f; do
    [ "$(sha <"$d/$f")" = "$h" ] || no "$d/$f is not the MANIFEST's $f"
  done <"$x/restate"
  for f in $four; do cmp -s "$x/$f" "$d/$f" || no "$d/$f is not the tarball's"; done
  echo "TVIBURI BOUND: release sha256:$m, ledger $(want ledger), the tarball and its four files, ten restate files${r:+, $r's assemblies}"
  )
}

if [ "$mode" = check ]; then check "$dir" "$pins" "$root"; exit; fi
[ -n "$root" ] || { echo "planted needs RENODE_ROOT" >&2; exit 2; }
check "$dir" "$pins" "$root"
w=$(mktemp -d)
trap 'rm -rf "$w"' EXIT
flip() { # flip FILE OFFSET: one byte changed in place
  b=$(dd if="$1" bs=1 skip="$2" count=1 2>/dev/null | od -An -tu1 | tr -d ' ')
  printf "$(printf '\\%03o' $(((b + 1) % 256)))" | dd of="$1" bs=1 seek="$2" count=1 conv=notrunc 2>/dev/null
}
planted=0
# The tarball's members in order (tar -tv): MANIFEST (18,767 bytes, so 512 + 18,944 with its header and padding), then
# Tviburi.cs, whose data starts at 19,968.
for case in manifest overlay extracted restate release ledger; do
  rm -rf "$w/d"; cp -R "$dir" "$w/d"; cp "$pins" "$w/pins"
  case $case in
    manifest) flip "$w/d/tviburi-release.tar" 600 ;;
    overlay) flip "$w/d/tviburi-release.tar" 20068; flip "$w/d/Tviburi.cs" 100 ;;
    extracted) flip "$w/d/Tviburi.cs" 100 ;;
    restate) flip "$w/d/model/stm32h7-rcc-restate.repl" 100 ;;
    release) sed -i "s/^release sha256:.*/release sha256:$(printf '0%.0s' $(seq 64))/" "$w/pins" ;;
    ledger) sed -i "s/^ledger sha256:.*/ledger sha256:$(printf '0%.0s' $(seq 64))/" "$w/pins" ;;
  esac
  if out=$(check "$w/d" "$w/pins" "$root"); then
    echo "PLANTED $case PASSED, which it must not: $out"; planted=1
  else
    echo "planted $case refused: $out"
  fi
done
[ $planted -eq 0 ] && echo "TVIBURI PLANTED: the release bound, and each planted change refused"
exit $planted
