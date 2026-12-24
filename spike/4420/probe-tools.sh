#!/usr/bin/env bash
# AET-WO-4420 (1): what a sha256 of each executed tool's found path binds, in the pinned image. Read-only; run in the
# image only (container/IMAGE), under capped-run. Prints one block per tool: what PATH finds, where it really lives,
# what kind of file it is, its sha256, and what it loads or runs beyond itself, each counted and hashed as a tree.
set -u
[ -e /run/.containerenv ] || { echo "probe-tools.sh: not in a container; refusing" >&2; exit 2; }
echo "PATH=$PATH"
echo "RUSTUP_HOME=${RUSTUP_HOME:-} CARGO_HOME=${CARGO_HOME:-} KANI_HOME=${KANI_HOME:-}"
# tree DIR...: the file count, bytes, and one sha256 over every regular file's "sha256  path" line, sorted.
tree() {
  find "$@" -type f -print0 2>/dev/null | LC_ALL=C sort -z | xargs -0 sha256sum >/tmp/tree.$$ 2>/dev/null
  printf 'files=%s bytes=%s tree_sha256=%s\n' "$(wc -l </tmp/tree.$$)" \
    "$(find "$@" -type f -printf '%s\n' 2>/dev/null | awk '{s+=$1} END {print s+0}')" "$(sha256sum </tmp/tree.$$ | cut -c1-64)"
}
for t in kicad-cli renode cargo cargo-kani rustc ngspice; do
  echo "=== $t"
  p=$(command -v "$t") || { echo "not on PATH"; continue; }
  r=$(readlink -f "$p")
  echo "found $p -> $r"
  file -b "$r" | cut -c1-120
  echo "sha256 $(sha256sum "$r" | cut -c1-64) size $(stat -c %s "$r")"
  if file -b "$r" | grep -q ELF; then
    echo "shared libraries: $(ldd "$r" 2>/dev/null | grep -c '=>')"
  fi
done
echo "=== renode launcher (first 30 lines)"
head -30 "$(readlink -f "$(command -v renode)")"
echo "=== renode root /opt/renode"
tree /opt/renode
for f in Renode.dll Infrastructure.dll; do echo "$f $(sha256sum /opt/renode/$f | cut -c1-64)"; done
echo "stock stm32h7 platform files:"; find /opt/renode -name '*.repl' -path '*stm32h7*' | head -20
echo "dotnet: $(command -v dotnet; readlink -f "$(command -v dotnet)" 2>/dev/null)"
echo "=== kicad"
kicad-cli version 2>/dev/null | head -1
ldd "$(readlink -f "$(command -v kicad-cli)")" | grep -i kicad | head -10
echo "kiface files:"; find / -xdev -name '*.kiface' 2>/dev/null | head
echo "=== rust"
rustup --version 2>&1 | head -2
rustup show active-toolchain 2>&1
for b in cargo rustc; do echo "rustup which $b: $(rustup which $b 2>&1)"; w=$(rustup which $b 2>/dev/null) && echo "  sha256 $(sha256sum "$w" | cut -c1-64)"; done
echo "proxy identity: cargo and rustc proxies the same bytes? $(cmp -s "$(readlink -f "$(command -v cargo)")" "$(readlink -f "$(command -v rustc)")" && echo yes || echo no)"
ls -la "$CARGO_HOME/bin" | head -20
echo "toolchain tree:"; tree "$RUSTUP_HOME/toolchains"
echo "=== kani"
cargo-kani --version 2>&1 | head -2
ls -la "$KANI_HOME" | head; find "$KANI_HOME" -maxdepth 3 -type f -perm -u+x | head -30
echo "kani tree:"; tree "$KANI_HOME"
echo "=== ngspice library"
find / -xdev -name 'libngspice*' 2>/dev/null | while read -r f; do echo "$f -> $(readlink -f "$f") $(sha256sum "$(readlink -f "$f")" | cut -c1-64)"; done
echo "=== tviburi in the image"
ls -la /opt/renode/tviburi /opt/renode/tviburi/model 2>&1 | head -30
echo "=== any manifest of binary hashes in the image?"
find / -xdev \( -name '*.sha256' -o -name 'MANIFEST*' -o -name '*manifest*' \) -not -path '/proc/*' -not -path '/opt/cargo/registry/*' -not -path '/usr/share/*' 2>/dev/null | head -20
