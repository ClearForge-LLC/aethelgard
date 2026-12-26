#!/usr/bin/env bash
# AET-WO-1325 step 1, the route.rs split. Two modes:
#   split.sh make  OLD DIR   writes DIR/route.rs and DIR/route/{grid,search,judge}.rs from OLD by split.tsv
#   split.sh prove OLD DIR   proves DIR's four files are OLD's ranges, in order, with nothing else changed
# "Nothing else" is: each new module's `//!` header and `use super::*;`, the `mod`/`pub use` lines route.rs
# gains, and `pub(super) ` inserted where an item or field crosses a module boundary. `prove` removes
# exactly those, then requires each file's characters, all whitespace removed, to equal its ranges'
# characters in order (so `cargo fmt` may rewrap a signature `pub(super)` lengthened, and nothing may move),
# and the ranges to partition OLD's non-blank lines. It prints one line per file and exits non-zero on the
# first difference.
set -euo pipefail
mode=$1 old=$2 dir=$3 src=$2
map=$(dirname "$0")/split.tsv
# OLD is read once per range, so a pipe (`<(git show …)`) is copied to a file first
copy=$(mktemp)
trap 'rm -f "$copy"' EXIT
cat "$old" >"$copy"
old=$copy
ranges() { awk -F'\t' -v m="$1" '!/^#/ && $3==m {print $1" "$2}' "$map"; }
cut_ranges() { # the module's ranges of OLD, joined by one blank line
  local first=1
  while read -r a b; do
    [ $first = 1 ] || echo
    first=0
    sed -n "${a},${b}p" "$old"
  done < <(ranges "$1")
}
header() {
  case $1 in
    grid) echo "//! The router's geometry and grid: shapes, the occupancy grid and its claims, through-hole joins and thermal arrays, and the grid helpers the search uses (split from \`route.rs\`, roadmap §6; \`AET-WO-1325\`)." ;;
    search) echo "//! The router's search: the \`Router\`, its search, rip-up and commit, the escapes for pads the grid cannot reach, and coupled pairs' laying (split from \`route.rs\`, roadmap §6; \`AET-WO-1325\`)." ;;
    judge) echo "//! The router's own judgement of a routed board, exact: coupled pairs, clearance and connectivity (split from \`route.rs\`, roadmap §6; \`AET-WO-1325\`)." ;;
  esac
  echo
  echo "use super::*;"
  echo
}
case $mode in
  make)
    mkdir -p "$dir/route"
    for m in grid search judge; do { header $m; cut_ranges $m; } >"$dir/route/$m.rs"; done
    # route.rs: its own ranges, with the three modules declared and re-exported beside `mod read;`
    cut_ranges route | awk '{print} /^pub use read::\*;$/ {print "mod grid;\npub use grid::*;\nmod judge;\npub use judge::*;\nmod search;\npub use search::*;"}' >"$dir/route.rs"
    ;;
  prove)
    # the ranges partition OLD's non-blank lines
    n=$(wc -l <"$old")
    awk -F'\t' -v n="$n" -v old="$old" '
      !/^#/ { for (i=$1;i<=$2;i++) { if (seen[i]++) { print "line " i " in two ranges"; bad=1 } } }
      END { while ((getline l < old) > 0) { k++; if (!(k in seen) && l != "") { print "line " k " in no range"; bad=1 } }
            exit bad }' "$map"
    norm() { # drop blank lines and the move's own additions; strip `pub(super) `
      sed -e 's/pub(super) //g' | grep -v -E '^$|^//! .*split from `route\.rs`|^use super::\*;$|^(pub use |mod )(grid|search|judge)(::\*)?;$'
    }
    for m in route grid search judge; do
      f=$dir/route/$m.rs
      [ $m = route ] && f=$dir/route.rs
      if [ "$(cut_ranges $m | tr -d ' \t\n' | sed 's/,)/)/g' | sha256sum)" = "$(norm <"$f" | tr -d ' \t\n' | sed 's/,)/)/g' | sha256sum)" ]; then
        printf '%s: identical to its ranges of %s (%s lines)\n' "$f" "$src" "$(wc -l <"$f")"
      else
        printf '%s: DIFFERS\n' "$f"
        diff <(cut_ranges $m | grep -v '^$') <(norm <"$f") | head -20
        exit 1
      fi
    done
    ;;
esac
