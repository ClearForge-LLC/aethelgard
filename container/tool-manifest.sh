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

# What a tool loads or runs beyond its entry paths, its trees and their `ldd` closure, found by tracing every open and
# exec of two real verifies (AET-WO-4420 CR-H1, ruled 2026-12-25T15:05Z CQ1 (a); spike/4420/out/stage-b/cr-h1.md):
# the Sentinel-01-bench and the Sentinel-03 package, each traced in this image plus strace with
# spike/4420/probe-opens.py. After a tool update, trace both again; a file a tool newly opens is in no set until it is
# named here. Fonts, the image-wide files (ld.so.cache, gconv-modules.cache, passwd, nsswitch.conf, localtime, the CA
# bundles, openssl.cnf), libc.so's ld script, kicad.mo and the API schema are excluded; cr-h1.md says why.
SETTINGS=/opt/rustup/settings.toml # the toolchain each rustup proxy runs
# goto-cc preprocesses through gcc: exactly the headers the two traces opened, not /usr/include's tree (15:35Z).
HEADERS="/usr/include/features.h /usr/include/features-time64.h /usr/include/stdc-predef.h /usr/include/stdint.h
/usr/include/string.h /usr/include/strings.h /usr/include/x86_64-linux-gnu/bits/libc-header-start.h
/usr/include/x86_64-linux-gnu/bits/long-double.h /usr/include/x86_64-linux-gnu/bits/stdint-intn.h
/usr/include/x86_64-linux-gnu/bits/stdint-least.h /usr/include/x86_64-linux-gnu/bits/stdint-uintn.h
/usr/include/x86_64-linux-gnu/bits/time64.h /usr/include/x86_64-linux-gnu/bits/timesize.h
/usr/include/x86_64-linux-gnu/bits/types.h /usr/include/x86_64-linux-gnu/bits/typesizes.h
/usr/include/x86_64-linux-gnu/bits/types/__locale_t.h /usr/include/x86_64-linux-gnu/bits/types/locale_t.h
/usr/include/x86_64-linux-gnu/bits/wchar.h /usr/include/x86_64-linux-gnu/bits/wordsize.h
/usr/include/x86_64-linux-gnu/gnu/stubs-64.h /usr/include/x86_64-linux-gnu/gnu/stubs.h
/usr/include/x86_64-linux-gnu/sys/cdefs.h /usr/lib/gcc/x86_64-linux-gnu/14/include/stddef.h
/usr/lib/gcc/x86_64-linux-gnu/14/include/stdint.h"

# roots TOOL: the entry paths and trees of TOOL, one per line.
roots() {
  case $1 in
    # libtbbmalloc and the UTF-32 gconv module are dlopened.
    kicad-cli) echo /usr/bin/kicad-cli; find /usr/bin -maxdepth 1 -name '_*.kiface'
      echo /lib/x86_64-linux-gnu/libtbbmalloc.so.2; echo /usr/lib/x86_64-linux-gnu/gconv/UTF-32.so ;;
    # .NET dlopens libssl, libcrypto and libzstd.
    renode) echo /usr/local/bin/renode; find /opt/renode -path /opt/renode/tviburi -prune -o -type f -print
      echo /lib/x86_64-linux-gnu/libssl.so.3; echo /lib/x86_64-linux-gnu/libcrypto.so.3
      echo /lib/x86_64-linux-gnu/libzstd.so.1 ;;
    cargo) echo /opt/cargo/bin/cargo; echo $SETTINGS; find "$STABLE" -type f ;;
    rustc) echo /opt/cargo/bin/rustc; echo $SETTINGS; find "$STABLE" -type f ;;
    # Kani's toolchain/ is a symlink to $NIGHTLY, so its bin/cargo is in the set by that path.
    cargo-kani) echo /opt/cargo/bin/cargo-kani; echo /opt/cargo/bin/cargo; echo $SETTINGS; find /opt/kani "$NIGHTLY" -type f
      echo /usr/bin/gcc; echo /usr/libexec/gcc/x86_64-linux-gnu/14/cc1; printf '%s\n' $HEADERS ;;
    # By the loader's path, as the bridge loads it and as every other set names its libraries: /lib, not /usr/lib
    # (the same file, under merged /usr). Its code models are dlopened, and it runs spinit at load.
    ngspice-library) echo /lib/x86_64-linux-gnu/libngspice.so.0; find /usr/lib/x86_64-linux-gnu/ngspice -name '*.cm'
      echo /usr/share/ngspice/scripts/spinit ;;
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
  # loaded-<file> (CQ1, ruled 2026-12-25T15:05Z): one file of each kind the traces found beyond the ldd closure, a
  # byte appended (through any link), the manifest written from the image as the build writes it. PINS must refuse
  # it, naming each set the file is in; then the file is put back. Throwaway container only, as above.
  for pair in /usr/share/ngspice/scripts/spinit:ngspice-library \
    /usr/lib/x86_64-linux-gnu/ngspice/analog.cm:ngspice-library \
    $SETTINGS:cargo,rustc,cargo-kani /usr/libexec/gcc/x86_64-linux-gnu/14/cc1:cargo-kani \
    /usr/include/stdint.h:cargo-kani /lib/x86_64-linux-gnu/libssl.so.3:renode \
    /lib/x86_64-linux-gnu/libtbbmalloc.so.2:kicad-cli /usr/lib/x86_64-linux-gnu/gconv/UTF-32.so:kicad-cli; do
    f=${pair%%:*} sets=${pair#*:} name=loaded-${f##*/}
    cat "$f" >"$w/kept"
    printf x >>"$f"
    if cmp -s "$f" "$w/kept"; then echo "PLANTED $name WROTE NO CHANGE"; bad=1
    elif out=$(write "$w/m" && check "$w/m" "$pins" 2>"$w/err"); then echo "PLANTED $name PASSED, which it must not: $out"; bad=1
    else
      missed=""
      for s in $(echo "$sets" | tr , ' '); do grep -q "^+ set $s " "$w/err" || missed="$missed $s"; done
      case $out in
        *"set lines are not"*) if [ -n "$missed" ]; then echo "PLANTED $name REFUSED BUT NOT NAMING$missed: $out"; bad=1
          else echo "planted $name refused by its own check, naming $sets: $out"; fi ;;
        *) echo "PLANTED $name REFUSED BY ANOTHER CHECK: $out"; bad=1 ;;
      esac
    fi
    cat "$w/kept" >"$f"
    cmp -s "$f" "$w/kept" || { echo "PLANTED $name NOT PUT BACK: $f"; exit 1; }
  done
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
