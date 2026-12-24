#!/bin/bash
# AET-WO-4423 A0 (RUL-22): ci/s03-expect.py passes the runs ci/expect/sentinel-03.json states and fails
# each drift it exists to catch, on planted reports built from that file. Run by the `tools` job.
set -u
cd "$(dirname "$0")/.." || exit 1
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
fail=0
E=ci/expect/sentinel-03.json
check() { # NAME WANT(0|1) ARGS...
  local name=$1 want=$2; shift 2
  local got=0
  python3 -I ci/s03-expect.py "$@" > "$t/out" 2>&1 || got=1
  if [ "$got" = "$want" ]; then echo "PASS $name"; else echo "FAIL $name (exit $got, want $want)"; cat "$t/out"; fail=1; fi
}
# plant FILE PY [EXPECT]: writes a report as the CLI would, its last line built by PY from the expectation `e`
# (EXPECT, default the committed file)
plant() {
  python3 -I - "${3:-$E}" "$1" "$2" <<'EOF'
import json, sys
e = json.load(open(sys.argv[1]))
gates = [{"gate": "erc", "verdict": "pass"}, {"gate": "drc", "verdict": "pass"}]
x = {"gate": "extract", "verdict": e["extract"]["verdict"], "findings": [dict(f, severity="error") for f in e["extract"]["findings"]]}
gates.append(x)
v = {"verdict": e["verify"]["verdict"], "gates": gates}
exec(sys.argv[3])
open(sys.argv[2], "w").write("progress line\n" + json.dumps(v) + "\n")
EOF
  [ $? = 0 ] || { echo "FAIL plant: $2"; fail=1; }
}
code=$(python3 -I -c 'import json,sys; print({"pass":0,"fail":1}[json.load(open(sys.argv[1]))["verify"]["verdict"]])' "$E")

plant "$t/v.json" ''
check "the expected verify passes" 0 "$E" verify "$code" "$t/v.json"
plant "$t/v.json" 'x["findings"].append({"kind": "supply_drop_over_limit", "message": "planted", "severity": "error"})'
check "a finding the file does not state fails" 1 "$E" verify "$code" "$t/v.json"
# A finding's drift, on a planted expectation that states one (`AET-WO-4423` A1: the committed file has none
# since Sentinel-03 adopted its split), so these cases hold whatever the committed file states.
python3 -I -c 'import json,sys; e=json.load(open(sys.argv[1])); e["extract"]["verdict"]="fail"; e["extract"]["findings"]=[{"kind": "supply_drop_over_limit", "message": "VDD_3V3: 70400 uV over 60000 uV"}]; e["verify"]={"verdict": "fail", "failing_gates": ["extract"]}; json.dump(e,open(sys.argv[2],"w"))' "$E" "$t/withf.json"
plant "$t/v.json" '' "$t/withf.json"
check "a stated finding passes" 0 "$t/withf.json" verify 1 "$t/v.json"
plant "$t/v.json" 'x["findings"][0]["message"] = x["findings"][0]["message"].replace("uV", "uV ", 1)' "$t/withf.json"
check "a finding whose message moved fails" 1 "$t/withf.json" verify 1 "$t/v.json"
plant "$t/v.json" 'x["findings"].pop()' "$t/withf.json"
check "a finding gone fails" 1 "$t/withf.json" verify 1 "$t/v.json"
plant "$t/v.json" 'gates.append({"gate": "prove", "verdict": "fail"})'
check "another gate failing fails" 1 "$E" verify "$code" "$t/v.json"
plant "$t/v.json" ''
check "an exit code the verdict does not give fails" 1 "$E" verify "$((1 - code))" "$t/v.json"

# a planted expectation the board does not meet: the file moved, the run did not
python3 -I -c 'import json,sys; e=json.load(open(sys.argv[1])); e["extract"]["findings"].append({"kind": "supply_drop_over_limit", "message": "planted"}); json.dump(e,open(sys.argv[2],"w"))' "$E" "$t/moved.json" || exit 1
plant "$t/v.json" ''
check "an expectation edited away from the run fails" 1 "$t/moved.json" verify "$code" "$t/v.json"

# fab: the refusal as the file states it, then a part the file names left out of the message
python3 -I - "$E" "$t/f.json" "$t/f-short.json" <<'EOF'
import json, sys
f = json.load(open(sys.argv[1]))["fab_out"]
parts = "; ".join(f"{p} (X) on `VDD_3V3_RF`: monitored by U32, but U32 does not sense at {p}'s pin; the drop between is not bounded" for p in f["unsensed"])
msg = f"no package: {len(f['unsensed'])} powered part(s) whose supply nothing guarantees: {parts}"
for path, m in [(sys.argv[2], msg), (sys.argv[3], msg.split("; ")[0])]:
    open(path, "w").write(json.dumps({"ok": False, "error": {"kind": f["kind"], "id": f["id"], "message": m}}) + "\n")
EOF
check "the expected readiness refusal passes" 0 "$E" fab 2 "$t/f.json" "$t/none"
check "a refusal naming fewer parts fails" 1 "$E" fab 2 "$t/f-short.json" "$t/none"
mkdir "$t/pkg"
check "a written package fails" 1 "$E" fab 2 "$t/f.json" "$t/pkg"

# bound: the planted binding's refusal, then one tap credited, then a ground side refused too
python3 -I - "$E" "$t/b.json" "$t/b-one.json" "$t/b-ground.json" <<'EOF'
import json, sys
b = json.load(open(sys.argv[1]))["planted_binding"]
def refusals(sides):
    untapped = iter(b["untapped"])
    why = "; ".join(f"{s}: x" for s in sides)
    return [{"kind": k, "message": (next(untapped) + f" (`monitor_bound`), and the copper does not tap it at X's pads, so its credit is refused: {why}") if k == "monitor_untapped" else "drop"} for k in b["extract_kinds"]]
fs = refusals(b["untapped_sides"])
for path, findings in [(sys.argv[2], fs), (sys.argv[3], fs[1:]), (sys.argv[4], refusals(["rail", "ground"]))]:
    v = {"verdict": "fail", "fab": {"status": "not_written"}, "gates": [{"gate": "drc", "verdict": "pass"}, {"gate": "extract", "verdict": "fail", "findings": findings}]}
    open(path, "w").write(json.dumps(v) + "\n")
EOF
check "the planted binding's expected refusal passes" 0 "$E" bound 1 "$t/b.json" "$t/none"
check "a planted tap gone from the refusal fails" 1 "$E" bound 1 "$t/b-one.json" "$t/none"
check "a planted ground side refused as well fails" 1 "$E" bound 1 "$t/b-ground.json" "$t/none"

# windows (AET-WO-4424, F50 3): extract's report built from the file's windows, then each drift the whole-window
# comparison exists to catch
python3 -I - "$E" "$t" <<'EOF'
import copy, json, sys
ws = json.load(open(sys.argv[1]))["planted_binding"]["windows"]
def report(path, f=lambda w: None, code_ok=True):
    w = copy.deepcopy(ws)
    f(w)
    supplies = {}
    for x in w:
        supplies.setdefault(x["domain"], []).append({k: v for k, v in x.items() if k != "domain"})
    v = {"verdict": "fail", "supplies": [{"domain": d, "windows": s} for d, s in supplies.items()]}
    open(f"{sys.argv[2]}/{path}.json", "w").write("progress line\n" + json.dumps(v) + "\n")
report("w")
report("w-bottom", lambda w: w[0].update(bottom_microvolts=str(int(w[0]["bottom_microvolts"]) + 1)))
report("w-rail", lambda w: w[-1]["rail"].update(bound_microvolts=w[-1]["rail"]["bound_microvolts"] + 1))
report("w-ground", lambda w: w[0].update(ground={"refused": "planted"}))
report("w-bounds", lambda w: w[-1]["bounds_microohms"].update(tap=1))
report("w-verdict", lambda w: w[0].update(verdict="fail"))
report("w-condition", lambda w: w[-1]["conditions"].pop())
report("w-gone", lambda w: w.pop())
report("w-order", lambda w: w.reverse())
EOF
check "the planted board's expected windows pass" 0 "$E" windows 1 "$t/w.json"
for d in bottom rail ground bounds verdict condition gone order; do
  check "a window whose $d moved fails" 1 "$E" windows 1 "$t/w-$d.json"
done
check "an extract that passed fails" 1 "$E" windows 0 "$t/w.json"

check "an unknown mode is refused" 1 "$E" bless 1 "$t/b.json"
exit $fail
