#!/bin/sh
# container/check-tviburi.sh: the binding check of the Tviburi release the tools image carries (AET-WO-4417b, ruled
# 2026-11-29T18:59Z; format 3, AET-WO-4420, ruled 2026-12-24T14:48Z), on the built image. POSIX sh, tar, head, tail, sed,
# grep, cmp, wc, od, dd, awk and sha256sum only.
#
#   sh container/check-tviburi.sh check DIR PINS [RENODE_ROOT]
#   sh container/check-tviburi.sh planted DIR PINS RENODE_ROOT FORMAT2_TAR
#
# DIR is where the image put the release (/opt/renode/tviburi), PINS is container/TVIBURI. `check` holds, from the
# release's own MANIFEST, what Tviburi's consumer check holds of the tarball, in this order:
#   - the MANIFEST's first line is `tviburi-release-manifest 3`;
#   - the tarball's members are exactly MANIFEST, Tviburi.cs, TviburiRelease.cs.template, LEDGER.jsonl, then each
#     restate file a `file` line names, in the `file` lines' order (the order a platform loads them), each once;
#   - the MANIFEST's sha256 is PINS' `release` (the release hash, never a name or a path: Tviburi RUL-10 (c));
#   - `file <sha> TviburiRelease.cs.template` is the template's bytes, and each restate's `file` line its bytes;
#   - `overlay <sha> <n> Tviburi.cs` is Tviburi.cs's first n bytes, and its tail is exactly the template with its one
#     placeholder replaced by the MANIFEST's sha256;
#   - LEDGER.jsonl's first line names the release at schema 3, its other lines hash to `ledger-rows`, and the whole is
#     PINS' `ledger`;
#   - with RENODE_ROOT, its Renode.dll and Infrastructure.dll are the `build` lines' sha256s, and each `stock` line's
#     file under it is that line's sha256;
# and, beyond the tarball, what a run reads is what was bound:
#   - the four files in DIR are the tarball's, byte for byte;
#   - DIR/model holds exactly the tarball's restate files, byte for byte.
# Exit 0 and "TVIBURI BOUND" only if all hold; otherwise "TVIBURI UNBOUND: <the first that failed>", and exit 1.
# `planted` runs `check` on DIR (it must pass), then on copies, each changed once and each of which must be refused by
# the check named beside it in the cases below (a refusal by another check fails the plant, so a check removed is seen).
# FORMAT2_TAR is Tviburi v0.1.0's real tarball (format 2, ruled Q5), which the workflow fetches by its digest.
set -eu
mode=${1:-}
case $mode in
  check) [ $# -ge 3 ] ;;
  planted) [ $# -eq 5 ] ;;
  *) false ;;
esac || { echo "usage: check-tviburi.sh check DIR PINS [RENODE_ROOT] | planted DIR PINS RENODE_ROOT FORMAT2_TAR" >&2; exit 2; }
dir=$2 pins=$3 root=${4:-}
sha() { sha256sum | cut -c1-64; }

check() {
  (
  d=$1 p=$2 r=$3
  no() { echo "TVIBURI UNBOUND: $*"; exit 1; }
  want() { sed -n "s/^$1 //p" "$p"; }
  tar=$d/tviburi-release.tar
  [ -f "$tar" ] || no "$tar is absent"
  x=$(mktemp -d)
  trap 'rm -rf "$x"' EXIT
  tar -C "$x" -xf "$tar" MANIFEST 2>/dev/null || :
  M=$x/MANIFEST
  [ "$(head -n 1 "$M" 2>/dev/null)" = "tviburi-release-manifest 3" ] || no "the MANIFEST's format: its first line is not tviburi-release-manifest 3"
  sed -n 's/^file \([0-9a-f]\{64\}\) \(stm32h7-[a-z0-9]*-restate\.repl\)$/\1 \2/p' "$M" >"$x/restate"
  { printf 'MANIFEST\nTviburi.cs\nTviburiRelease.cs.template\nLEDGER.jsonl\n'; cut -c66- "$x/restate"; } >"$x/members"
  tar -tf "$tar" >"$x/held"
  cmp -s "$x/held" "$x/members" || no "the tarball's members are not the four files and the file lines' restates, in that order, each once"
  rm "$M"
  tar -C "$x" -xf "$tar"
  m=$(sha <"$M")
  [ "sha256:$m" = "$(want release)" ] || no "the MANIFEST is sha256:$m, not the pinned $(want release)"
  t=$(sed -n 's/^file \([0-9a-f]\{64\}\) TviburiRelease\.cs\.template$/\1/p' "$M")
  [ -n "$t" ] && [ "$(sha <"$x/TviburiRelease.cs.template")" = "$t" ] || no "the template's bytes"
  while read -r h f; do
    [ "$(sha <"$x/$f")" = "$h" ] || no "the tarball's $f is not its file line's"
  done <"$x/restate"
  o=$(sed -n 's/^overlay \([0-9a-f]\{64\}\) [0-9]* Tviburi\.cs$/\1/p' "$M")
  n=$(sed -n 's/^overlay [0-9a-f]\{64\} \([0-9]*\) Tviburi\.cs$/\1/p' "$M")
  [ -n "$o" ] && [ "$(head -c "$n" "$x/Tviburi.cs" | sha)" = "$o" ] || no "Tviburi.cs's first $n bytes"
  [ "$(grep -o '@@MANIFEST_SHA256@@' "$x/TviburiRelease.cs.template" | wc -l)" -eq 1 ] || no "the template's placeholder is not there once"
  sed "s/@@MANIFEST_SHA256@@/$m/" "$x/TviburiRelease.cs.template" >"$x/tail.expected"
  [ "$(wc -c <"$x/Tviburi.cs")" -eq $((n + $(wc -c <"$x/tail.expected"))) ] || no "Tviburi.cs's length is not the overlay's plus the filled template's"
  [ "$(tail -c +$((n + 1)) "$x/Tviburi.cs" | sha)" = "$(sha <"$x/tail.expected")" ] || no "Tviburi.cs's tail is not the template filled with sha256:$m"
  [ "$(head -n 1 "$x/LEDGER.jsonl")" = "{\"ledger\":\"tviburi\",\"release\":\"sha256:$m\",\"schema\":3}" ] || no "LEDGER.jsonl's first line does not name the release at schema 3"
  l=$(sed -n 's/^ledger-rows \([0-9a-f]\{64\}\) LEDGER\.jsonl$/\1/p' "$M")
  [ -n "$l" ] && [ "$(tail -n +2 "$x/LEDGER.jsonl" | sha)" = "$l" ] || no "LEDGER.jsonl's rows"
  [ "sha256:$(sha <"$x/LEDGER.jsonl")" = "$(want ledger)" ] || no "LEDGER.jsonl is not the pinned $(want ledger)"
  if [ -n "$r" ]; then
    for asm in renode:Renode.dll infrastructure:Infrastructure.dll; do
      w=$(sed -n "s/^build ${asm%%:*} [^ ]* \([0-9a-f]\{64\}\)$/\1/p" "$M")
      [ -n "$w" ] && [ -f "$r/${asm#*:}" ] && [ "$(sha <"$r/${asm#*:}")" = "$w" ] || no "$r/${asm#*:} is not the assembly the release names"
    done
    sed -n 's/^stock \([0-9a-f]\{64\}\) \(platforms\/[a-z0-9/_.-]*\.repl\)$/\1 \2/p' "$M" >"$x/stock"
    # belt-and-suspenders: the release hash already fixes every stock line, so no plant reaches this under one pin (its
    # mutant survives, AET-WO-4420 stage A). It backs the pattern above at the next pin: a stock line it does not match
    # would otherwise go unchecked without a word.
    [ -s "$x/stock" ] && [ "$(wc -l <"$x/stock")" -eq "$(grep -c '^stock ' "$M")" ] || no "the MANIFEST's stock lines"
    while read -r h f; do
      [ -f "$r/$f" ] && [ "$(sha <"$r/$f")" = "$h" ] || no "$r/$f is not the stock file the release was made from"
    done <"$x/stock"
  fi
  for f in MANIFEST Tviburi.cs TviburiRelease.cs.template LEDGER.jsonl; do cmp -s "$x/$f" "$d/$f" || no "$d/$f is not the tarball's"; done
  [ "$(ls -A "$d/model" | LC_ALL=C sort)" = "$(cut -c66- "$x/restate" | LC_ALL=C sort)" ] || no "$d/model holds other than the tarball's restate files"
  while read -r h f; do cmp -s "$x/$f" "$d/model/$f" || no "$d/model/$f is not the tarball's"; done <"$x/restate"
  echo "TVIBURI BOUND: release sha256:$m, ledger $(want ledger), the tarball's $(wc -l <"$x/members") members in order, $(wc -l <"$x/restate") restate files${r:+, $r's assemblies and $(wc -l <"$x/stock") stock files}"
  )
}

if [ "$mode" = check ]; then check "$dir" "$pins" "$root"; exit; fi
format2=$5
check "$dir" "$pins" "$root"
w=$(mktemp -d)
trap 'rm -rf "$w"' EXIT
flip() { # flip FILE OFFSET: one byte changed in place
  b=$(dd if="$1" bs=1 skip="$2" count=1 2>/dev/null | od -An -tu1 | tr -d ' ')
  printf "$(printf '\\%03o' $(((b + 1) % 256)))" | dd of="$1" bs=1 seek="$2" count=1 conv=notrunc 2>/dev/null
}
unpack() { rm -rf "$w/x"; mkdir "$w/x"; tar -C "$w/x" -xf "$w/d/tviburi-release.tar"; }
repack() { tar -C "$w/x" -cf "$w/d/tviburi-release.tar" "$@"; } # the members given, in that order
# Where a member's data starts in the tarball: a 512-byte header each, data padded to 512 (tar -tv's sizes).
at() { tar -tvf "$w/d/tviburi-release.tar" | awk -v want="$1" '{ o += 512; if ($NF == want) { print o; exit } o += int(($3 + 511) / 512) * 512 }'; }
rest=$(tar -tf "$dir/tviburi-release.tar" | tail -n +5)
r1=$(echo "$rest" | head -n 1)
planted=0
for case in format members-missing members-order manifest overlay extracted restate-member restate-model model-extra schema release ledger stock; do
  rm -rf "$w/d" "$w/root"; cp -R "$dir" "$w/d"; cp "$pins" "$w/pins"
  mkdir -p "$w/root/platforms/cpus"; cp "$root/Renode.dll" "$root/Infrastructure.dll" "$w/root/"
  cp "$root/platforms/cpus/stm32h7.repl" "$root/platforms/cpus/stm32h743.repl" "$root/platforms/cpus/stm32h753.repl" "$w/root/platforms/cpus/"
  case $case in
    format) cp "$format2" "$w/d/tviburi-release.tar"; by="the MANIFEST's format" ;;
    members-missing) unpack; repack MANIFEST Tviburi.cs TviburiRelease.cs.template LEDGER.jsonl $(echo "$rest" | tail -n +2); by="the tarball's members" ;;
    members-order) unpack; repack MANIFEST Tviburi.cs TviburiRelease.cs.template LEDGER.jsonl $(echo "$rest" | sed -n 2p) "$r1" $(echo "$rest" | tail -n +3); by="the tarball's members" ;;
    manifest) flip "$w/d/tviburi-release.tar" $(($(at MANIFEST) + 600)); by="the MANIFEST is sha256:" ;;
    overlay) flip "$w/d/tviburi-release.tar" $(($(at Tviburi.cs) + 100)); flip "$w/d/Tviburi.cs" 100; by="Tviburi.cs's first" ;;
    extracted) flip "$w/d/Tviburi.cs" 100; by="$w/d/Tviburi.cs is not the tarball's" ;;
    restate-member) flip "$w/d/tviburi-release.tar" $(($(at "$r1") + 100)); by="the tarball's $r1 is not its file line's" ;;
    restate-model) flip "$w/d/model/$r1" 100; by="$w/d/model/$r1 is not the tarball's" ;;
    model-extra) echo x >"$w/d/model/stm32h7-extra-restate.repl"; by="model holds other than the tarball's restate files" ;;
    schema) unpack; sed -i '1s/"schema":3}$/"schema":2}/' "$w/x/LEDGER.jsonl"; cp "$w/x/LEDGER.jsonl" "$w/d/LEDGER.jsonl"
      repack $(tar -tf "$dir/tviburi-release.tar"); by="at schema 3" ;;
    release) sed -i "s/^release sha256:.*/release sha256:$(printf '0%.0s' $(seq 64))/" "$w/pins"; by="not the pinned sha256:0000" ;;
    ledger) sed -i "s/^ledger sha256:.*/ledger sha256:$(printf '0%.0s' $(seq 64))/" "$w/pins"; by="LEDGER.jsonl is not the pinned" ;;
    stock) flip "$w/root/platforms/cpus/stm32h7.repl" 100; by="platforms/cpus/stm32h7.repl is not the stock file" ;;
  esac
  if out=$(check "$w/d" "$w/pins" "$w/root"); then
    echo "PLANTED $case PASSED, which it must not: $out"; planted=1
  else
    case $out in
      *"$by"*) echo "planted $case refused by its own check: $out" ;;
      *) echo "PLANTED $case REFUSED BY ANOTHER CHECK (wanted \"$by\"): $out"; planted=1 ;;
    esac
  fi
done
[ $planted -eq 0 ] && echo "TVIBURI PLANTED: the release bound, and each planted change refused by its own check"
exit $planted
