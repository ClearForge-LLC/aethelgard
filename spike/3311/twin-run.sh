#!/usr/bin/env bash
# AET-WO-3311: inside the pinned image, the whole self-test against the twin, then the kit mutants
# (spike/3311/mutants.py made MUT_DIR on the host). Run from a read-only checkout; OUT and MUT_DIR are writable.
#   twin-run.sh ELF_DIR HELD_REPL REF_REPL FIX_REPL PKG_REPL OUT MUT_DIR
set -u
cd "$(dirname "$0")/../.."
mkdir -p "$6"
bash bench/aet/selftest.sh "$1" "$2" "$3" "$4" "$6/selftest" "$5" > "$6/selftest.log" 2>&1
echo "selftest exit $?: $(tail -n 1 "$6/selftest.log")"
bash spike/3311/mutants.sh "$7" "$1" "$2" "$3" "$4" "$5" > "$6/mutants.txt" 2>&1
tail -n 1 "$6/mutants.txt"
