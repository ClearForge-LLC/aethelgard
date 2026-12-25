#!/bin/sh
# container/tool-manifest.sh: the tools image's manifest of every file each executed tool runs or loads (AET-WO-4420,
# Q1 (a), ruled 2026-12-24T14:48Z). POSIX sh, find, sort, sha256sum, ldd, head, od and awk only.
#
#   sh container/tool-manifest.sh write OUT        at image build: writes the manifest to OUT
#   sh container/tool-manifest.sh check MANIFEST PINS
#                                                  on the built image: every file line is the file's bytes now, the
#                                                  set lines follow from them, and they are PINS' set lines exactly
#   sh container/tool-manifest.sh planted MANIFEST PINS
#                                                  `check` (it must pass), then on copies each changed once, each of
#                                                  which must be refused by the check named beside it below; then, in
#                                                  a throwaway container only (it writes /opt/rustup and puts it back),
#                                                  the stable toolchain's components file unsorted, written and checked
#
# A tool's set is its entry paths (the names the CLI finds on PATH), its install tree, and the `ldd` closure of every
# ELF among them, each file named by the path a loader or `PATH` reaches it by and hashed through any link. A set's
# sha256 is the sha256 of its `<sha256>  <path>` lines, sorted by path in byte order (LC_ALL=C): sha256sum's own lines.
# The manifest is:
#   aethelgard-tools-manifest 1
#   set <tool> <sha256> <files>          one per tool, in TOOLS' order
#   file <tool> <sha256> <path>          one per file of the set, sorted as hashed
# PINS (container/TOOLS) holds the first line and the set lines: the engine's pins, held to the image here. A refusal
# for them prints, on stderr, the set lines that differ and each differing set's file lines.
set -eu
export LC_ALL=C
TOOLS="kicad-cli renode cargo rustc cargo-kani ngspice-library"
STABLE=/opt/rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu
NIGHTLY=/opt/rustup/toolchains/nightly-2026-08-21-x86_64-unknown-linux-gnu

# roots TOOL: the entry paths and trees of TOOL, one per line.
roots() {
  case $1 in
    kicad-cli) echo /usr/bin/kicad-cli; find /usr/bin -maxdepth 1 -name '_*.kiface' ;;
    renode) echo /usr/local/bin/renode; find /opt/renode -path /opt/renode/tviburi -prune -o -type f -print ;;
    cargo) echo /opt/cargo/bin/cargo; find "$STABLE" -type f ;;
    rustc) echo /opt/cargo/bin/rustc; find "$STABLE" -type f ;;
    cargo-kani) echo /opt/cargo/bin/cargo-kani; echo /opt/cargo/bin/cargo; find /opt/kani "$NIGHTLY" -type f ;;
    ngspice-library) echo /usr/lib/x86_64-linux-gnu/libngspice.so.0 ;;
    *) echo "tool-manifest: no such tool $1" >&2; exit 2 ;;
  esac
}

# set TOOL: every path of TOOL's set, sorted, unique: its roots and the loader's closure of each ELF among them.
set_of() {
  roots "$1" >"$w/roots"
  cp "$w/roots" "$w/all"
  while read -r p; do
    [ "$(head -c 4 "$p" | od -An -c | tr -d ' ')" = '177ELF' ] || continue
    ldd "$p" 2>/dev/null | awk '$2 == "=>" && $3 ~ /^\// {print $3} $1 ~ /^\// {print $1}' >>"$w/all" || true
  done <"$w/roots"
  sort -u "$w/all"
}

write() {
  out=$1
  echo "aethelgard-tools-manifest 1" >"$w/head"
  : >"$w/files"
  for t in $TOOLS; do
    set_of "$t" | while read -r p; do [ -f "$p" ] || { echo "tool-manifest: $t's $p is not a file" >&2; exit 1; }; echo "$p"; done >"$w/set"
    tr '\n' '\0' <"$w/set" | xargs -0 sha256sum >"$w/sums"
    echo "set $t $(sha256sum <"$w/sums" | cut -c1-64) $(wc -l <"$w/sums")" >>"$w/head"
    awk -v t="$t" '{print "file " t " " $1 " " substr($0, 67)}' "$w/sums" >>"$w/files"
  done
  cat "$w/head" "$w/files" >"$out"
}

check() (
  m=$1 pins=$2
  no() { echo "TOOLS UNBOUND: $*"; exit 1; }
  [ "$(head -n 1 "$m")" = "aethelgard-tools-manifest 1" ] || no "$m's first line is not the format"
  for t in $TOOLS; do
    awk -v t="$t" '$1 == "file" && $2 == t {print $3 "  " substr($0, length($1 " " $2 " " $3 " ") + 1)}' "$m" >"$w/listed"
    set_of "$t" >"$w/set"
    [ "$(cut -c67- "$w/listed")" = "$(cat "$w/set")" ] || no "$t's files on disk are not the ones $m lists"
    tr '\n' '\0' <"$w/set" | xargs -0 sha256sum >"$w/sums"
    cmp -s "$w/sums" "$w/listed" || no "$t: a file's bytes are not the ones $m lists"
    [ "$(grep "^set $t " "$m")" = "set $t $(sha256sum <"$w/sums" | cut -c1-64) $(wc -l <"$w/sums")" ] || no "$t's set line does not follow from its files"
  done
  grep -v '^file ' "$m" >"$w/have"
  if ! cmp -s "$w/have" "$pins"; then
    # The refusal names its culprit (architect, 2026-12-24T18:07Z): the set lines that differ, PINS' (-) and the
    # image's (+), then every file line of each set that differs, to diff against a known image's manifest.
    {
      echo "tool-manifest: the set lines that differ, $pins (-) and $m (+):"
      grep -vxF -f "$w/have" "$pins" | sed 's/^/- /' || true
      grep -vxF -f "$pins" "$w/have" | sed 's/^/+ /' || true
      for t in $(grep -vxF -f "$pins" "$w/have" | awk '$1 == "set" {print $2}'); do
        echo "tool-manifest: $m's file lines of $t:"
        grep "^file $t " "$m"
      done
    } >&2
    no "$m's set lines are not $pins'"
  fi
  echo "TOOLS BOUND: $(grep -c '^set ' "$m") sets, $(grep -c '^file ' "$m") files, each equal to $pins"
)

planted() {
  m=$1 pins=$2 bad=0
  check "$m" "$pins"
  first=$(grep -m 1 '^file kicad-cli ' "$m")
  for case in format file-bytes file-dropped set-line pins; do
    cp "$m" "$w/m"; cp "$pins" "$w/pins"
    case $case in
      format) sed -i '1s/ 1$/ 2/' "$w/m"; by="first line is not the format" ;;
      file-bytes) awk -v l="$first" '$0 == l {$3 = "0000000000000000000000000000000000000000000000000000000000000000"} 1' "$m" >"$w/m"; by="kicad-cli: a file's bytes" ;;
      file-dropped) grep -vxF "$first" "$m" >"$w/m"; by="kicad-cli's files on disk" ;;
      set-line) sed -i 's/^set kicad-cli [0-9a-f]\{64\}/set kicad-cli 0000000000000000000000000000000000000000000000000000000000000000/' "$w/m"; by="kicad-cli's set line" ;;
      pins) sed -i 's/^set ngspice-library [0-9a-f]\{64\}/set ngspice-library 0000000000000000000000000000000000000000000000000000000000000000/' "$w/pins"; by="set lines are not" ;;
    esac
    if out=$(check "$w/m" "$w/pins" 2>"$w/err"); then
      echo "PLANTED $case PASSED, which it must not: $out"; bad=1
    else
      case $out in
        *"$by"*)
          # The pins plant's refusal must also name its set, from both sides, and list the image's files of it.
          if [ $case = pins ] && ! { grep -q '^- set ngspice-library 0\{64\} ' "$w/err" && grep -q '^+ set ngspice-library ' "$w/err" && grep -q '^file ngspice-library ' "$w/err"; }; then
            echo "PLANTED pins REFUSED WITHOUT NAMING ITS SET: $out"; bad=1
          else
            echo "planted $case refused by its own check: $out"
          fi ;;
        *) echo "PLANTED $case REFUSED BY ANOTHER CHECK (wanted \"$by\"): $out"; bad=1 ;;
      esac
    fi
  done
  # components-order (architect, 2026-12-24T19:19Z): rustup writes a toolchain's components file in the order its
  # downloads land, and the image sorts it. An image built with it unsorted, its manifest written from that image as
  # the build writes it, must be refused by PINS and named as cargo's and rustc's sets.
  c=$STABLE/lib/rustlib/components
  cp -p "$c" "$w/components"
  sort -r "$w/components" >"$c"
  if cmp -s "$c" "$w/components"; then echo "PLANTED components-order WROTE NO CHANGE"; bad=1
  elif out=$(write "$w/m" && check "$w/m" "$pins" 2>"$w/err"); then echo "PLANTED components-order PASSED, which it must not: $out"; bad=1
  elif case $out in *"set lines are not"*) false ;; *) true ;; esac \
    || ! grep -q '^+ set cargo ' "$w/err" || ! grep -q '^+ set rustc ' "$w/err"; then
    echo "PLANTED components-order REFUSED BUT NOT AS cargo's AND rustc's SETS: $out"; bad=1
  else echo "planted components-order refused by its own check: $out"
  fi
  cp -p "$w/components" "$c"
  cmp -s "$c" "$w/components" || { echo "PLANTED components-order NOT PUT BACK: $c"; exit 1; }
  [ $bad -eq 0 ] && echo "TOOLS PLANTED: the image bound, and each planted change refused by its own check"
  return $bad
}

mode=${1:-}
w=$(mktemp -d)
trap 'rm -rf "$w"' EXIT
case $mode in
  write) [ $# -eq 2 ] || { echo "usage: tool-manifest.sh write OUT" >&2; exit 2; }; write "$2" ;;
  check|planted) [ $# -eq 3 ] || { echo "usage: tool-manifest.sh $mode MANIFEST PINS" >&2; exit 2; }; "$mode" "$2" "$3" ;;
  *) echo "usage: tool-manifest.sh write OUT | check MANIFEST PINS | planted MANIFEST PINS" >&2; exit 2 ;;
esac
