#!/usr/bin/env bash
# AET-WO-3311 adversarial pass (spike/3310/mutants.sh, with PKG_REPL): run each mutant mutants.py made against the self-test cases it names (ONLY), four at a
# time, inside the pinned image. A mutant is killed when at least one check ran and one failed.
#
#   mutants.sh MUT_DIR ELF_DIR HELD_REPL REF_REPL FIX_REPL PKG_REPL
# Prints one line per mutant (id, killed|SURVIVED, the selftest's last line, the guard) and the counts.
set -u
export LC_ALL=C
MUT=${1:?}; ELFS=${2:?}; HELD=${3:?}; REFP=${4:?}; FIXP=${5:?}; PKGP=${6:?}
one() {
  local id=$1 cases=$2 d=$MUT/$1 last
  ONLY=$cases bash "$d/bench/aet/selftest.sh" "$ELFS" "$HELD" "$REFP" "$FIXP" "$d/out" "$PKGP" > "$d/selftest.log" 2>&1
  last=$(tail -n 1 "$d/selftest.log")
  if [[ $last =~ ^selftest:\ ([0-9]+)\ ok,\ ([0-9]+)\ FAIL$ ]] && [ "${BASH_REMATCH[2]}" -gt 0 ]; then
    echo "$id killed ($last)"
  else
    echo "$id SURVIVED ($last)"
  fi
}
export -f one; export MUT ELFS HELD REFP FIXP PKGP
# "$*", not "$1": a mutant's cases are a space-separated list, which xargs splits into words.
cut -f1,3 "$MUT/mutants.tsv" | xargs -P 4 -L 1 bash -c 'one "$0" "$*"' | sort > "$MUT/results.txt"
join -t $'\t' <(sed 's/ /\t/' "$MUT/results.txt" | sort) <(cut -f1,4 "$MUT/mutants.tsv" | sort) | tr '\t' ' '
echo "killed $(grep -c ' killed ' "$MUT/results.txt"), survived $(grep -c ' SURVIVED ' "$MUT/results.txt")"
