#!/bin/bash
# AET-WO-4423 A3, ruled 2026-12-17T05:55Z: `ci/s03-fill.py judge` passes the board ci/expect/s03-bound-fill.tsv states
# and fails each drift it exists to catch, on runs planted from that file. Run by the `tools` job; no KiCad.
set -u
cd "$(dirname "$0")/.." || exit 1
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
fail=0
E=ci/expect/s03-bound-fill.tsv
echo '{"verdict": "fail", "findings": []}' > "$t/x.json"
echo '{"error": {"kind": "ReadRefused", "message": "planted"}}' > "$t/refused.json"
# plant NAME PY: writes $t/NAME.tsv (the run) and $t/NAME-e.tsv (the expectation), the committed file's rows
# edited by PY: `run` is the a3 rows as a run measures them, `exp` every row of the file; both lists of field lists.
plant() {
  python3 -I - "$E" "$t/$1" "$2" <<'EOF'
import sys
lines = [l.rstrip("\n").split("\t") for l in open(sys.argv[1]) if l.strip() and not l.startswith("#")]
exp = lines
run = [f[1:] for f in lines if f[0] == "a3"]
def flip(rows, pad, to, board=None):
    hit, o = 0, 0 if board is None else 1
    for f in rows:
        if (board is None or f[0] == board) and f[o] == "touch" and f[o + 1] == pad:
            f[o + 4] = to
            hit += 1
    assert hit, pad
exec(sys.argv[3])
open(sys.argv[2] + ".tsv", "w").write("".join("\t".join(f) + "\n" for f in run))
open(sys.argv[2] + "-e.tsv", "w").write("".join("\t".join(f) + "\n" for f in exp))
EOF
  [ $? = 0 ] || { echo "FAIL plant: $1"; fail=1; }
}
check() { # NAME WANT(0|1) PLANT [EXTRACT]
  local name=$1 want=$2 got=0
  python3 -I ci/s03-fill.py judge "$t/$3-e.tsv" "$t/$3.tsv" "${4:-$t/x.json}" > "$t/out" 2>&1 || got=1
  if [ "$got" = "$want" ]; then echo "PASS $name"; else echo "FAIL $name (exit $got, want $want)"; cat "$t/out"; fail=1; fi
}
# A pad the base's fill touched and the a3 board's still does, and the first sense pin the file names.
other=$(awk -F'\t' '$1=="a3" && $2=="touch" && $6=="yes" {print $3; exit}' "$E")
sense=$(awk -F'\t' '$1=="a3" && $2=="sense" {print $3; exit}' "$E")
[ -n "$other" ] && [ -n "$sense" ] || { echo "FAIL the file names no touched pad or no sense pin"; exit 1; }

plant same ''
check "the board the file states passes" 0 same
check "a board extract refused fails" 1 same "$t/refused.json"
plant area 'run = [f[:3] + [str(float(f[3]) + 1)] + f[4:] if f[0] == "island" else f for f in run]'
check "an island's area moved is reported, not gated" 0 area
plant touch "flip(run, '$other', 'no')"
check "a run whose contact the file does not state fails" 1 touch
plant isl 'run = run + [["island", "GND", "F.Cu", "1.000", "1.0", "1.0"]]'
check "a run with an island the file does not state fails" 1 isl
untouched=$(awk -F'\t' '$1=="a3" && $2=="touch" && $6=="no" {print $3; exit}' "$E")
plant untouched "flip(run, '$untouched', 'yes')"
check "a run touching a pad the file states untouched fails" 1 untouched
plant twice 'run = run + [f for f in run if f[0] == "touch"][:1]'
check "a pad measured twice fails" 1 twice
# a keep-out on a layer its pin is not on (a branch with a via) names no contact to lose
plant layer "exp = exp + [['a3', 'sense', '$sense', 'GND', 'B.Cu']]; run = run + [['sense', '$sense', 'GND', 'B.Cu']]"
check "a sense keep-out on a layer its pin is not on passes" 0 layer
# each judgement on its own: the file and the run moved alike
plant lost "flip(exp, '$other', 'no', 'a3'); flip(run, '$other', 'no')"
check "another pad losing its fill contact fails" 1 lost
plant kept "flip(exp, '$sense', 'yes', 'a3'); flip(run, '$sense', 'yes')"
check "a named sense pin keeping its fill contact fails" 1 kept
plant unnamed "exp = [f for f in exp if not (f[0] == 'a3' and f[1] == 'sense' and f[2] == '$sense')]; run = [f for f in run if not (f[0] == 'sense' and f[1] == '$sense')]"
check "a pad losing contact the board names no keep-out for fails" 1 unnamed
plant mode 'exp = [f[:4] + ["2"] if f[:2] == ["a3", "mode"] and f[2] == "GND" else f for f in exp]; run = [f[:3] + ["2"] if f[0] == "mode" and f[1] == "GND" else f for f in run]'
check "a fill zone keeping its islands fails" 1 mode
plant pads 'exp = [f for f in exp if not (f[0] == "base" and f[1] == "touch" and f[2] == "'"$other"'")]'
check "a run whose filled pads are not the base's fails" 1 pads
exit $fail
