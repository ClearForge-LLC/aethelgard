#!/usr/bin/env bash
# AET-WO-4420 (1): the cost of hashing each tool, as its whole tree and as its principal files, in the pinned image.
# Read-only. Each set is hashed twice; the second, warm (page cache) run is the per-run cost a CLI would pay.
set -u
[ -e /run/.containerenv ] || exit 2
k=$(ldd /usr/bin/kicad-cli | awk '/=>/ {print $3}' | grep -i 'libki' | xargs readlink -f)
tc=/opt/rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu
set_kicad_tree="/usr/bin/kicad-cli /usr/bin/_pcbnew.kiface /usr/bin/_eeschema.kiface $(ldd /usr/bin/kicad-cli | awk '/=>/ {print $3}' | xargs readlink -f)"
cost() { # cost NAME FILE...: count, bytes, warm seconds
  name=$1; shift
  find "$@" -type f -print0 2>/dev/null | xargs -0 cat >/dev/null 2>&1
  s=$EPOCHREALTIME; n=$(find "$@" -type f 2>/dev/null | sort -u | xargs sha256sum 2>/dev/null | wc -l); e=$EPOCHREALTIME
  b=$(find "$@" -type f -printf '%s\n' 2>/dev/null | awk '{s+=$1} END {print s+0}')
  printf '%-26s files=%-5s bytes=%-11s warm_s=%s\n' "$name" "$n" "$b" "$(awk -v a="$s" -v b="$e" 'BEGIN {printf "%.2f", b - a}')"
}
cost kicad-principal /usr/bin/kicad-cli /usr/bin/_pcbnew.kiface /usr/bin/_eeschema.kiface $k
cost kicad-closure $set_kicad_tree
cost renode-principal /opt/renode/renode /opt/renode/Renode.dll /opt/renode/Infrastructure.dll /opt/renode/libcoreclr.so
cost renode-tree /opt/renode
cost cargo-principal $tc/bin/cargo $tc/bin/rustc
cost toolchain-tree $tc
cost kani-principal /opt/cargo/bin/cargo-kani /opt/kani/kani-0.68.0/bin/kani-driver /opt/kani/kani-0.68.0/bin/kani-compiler /opt/kani/kani-0.68.0/bin/cbmc
cost kani-tree /opt/kani
echo "nproc=$(nproc)"
