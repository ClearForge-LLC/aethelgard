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

# fab (AET-WO-4424 A7): the written package as the file states it, its credits in FAB-NOTES; then each drift: a
# credit missing, a package not written, the exit code, a refusal
python3 -I - "$E" "$t" <<'EOF'
import json, os, sys
e = json.load(open(sys.argv[1]))
credits = e["fab_out"]["credits"]
def report(name, status="written", notes=credits):
    gates = [{"gate": "drc", "verdict": "pass"},
             {"gate": "extract", "verdict": e["extract"]["verdict"],
              "findings": [dict(f, severity="error") for f in e["extract"]["findings"]]}]
    v = {"verdict": e["verify"]["verdict"], "gates": gates, "fab": {"status": status}}
    open(f"{sys.argv[2]}/{name}.json", "w").write("progress line\n" + json.dumps(v) + "\n")
    os.makedirs(f"{sys.argv[2]}/{name}", exist_ok=True)
    open(f"{sys.argv[2]}/{name}/FAB-NOTES.md", "w").write("# notes\n" + "".join(f"- {c}\n" for c in notes))
report("f")
report("f-notes", notes=credits[:-1])
report("f-unwritten", status="not_written")
open(f"{sys.argv[2]}/f-refused.json", "w").write(json.dumps({"ok": False, "error": {"kind": "FabricationNotReady", "id": "U31.B", "message": "no package"}}) + "\n")
EOF
check "the expected package passes" 0 "$E" fab 0 "$t/f.json" "$t/f"
check "a credit missing from FAB-NOTES fails" 1 "$E" fab 0 "$t/f-notes.json" "$t/f-notes"
check "a package not written fails" 1 "$E" fab 0 "$t/f-unwritten.json" "$t/f-unwritten"
check "an exit code the verdict does not give fails" 1 "$E" fab 1 "$t/f.json" "$t/f"
check "a readiness refusal fails" 1 "$E" fab 2 "$t/f-refused.json" "$t/none"

# windows (AET-WO-4424, F50 3): extract's report built from the file's windows, then each drift the whole-window
# comparison exists to catch
python3 -I - "$E" "$t" <<'EOF'
import copy, json, sys
e = json.load(open(sys.argv[1]))
ws = e["windows"]
def report(path, f=lambda w: None):
    w = copy.deepcopy(ws)
    f(w)
    supplies = {}
    for x in w:
        supplies.setdefault(x["domain"], []).append({k: v for k, v in x.items() if k != "domain"})
    v = {"verdict": e["extract"]["verdict"], "conditions": c, "supplies": [{"domain": d, "windows": s} for d, s in supplies.items()]}
    open(f"{sys.argv[2]}/{path}.json", "w").write("progress line\n" + json.dumps(v) + "\n")
c = ["another"] + e["fab_out"]["credits"]
report("w")
report("w-bottom", lambda w: w[0].update(bottom_microvolts=str(int(w[0]["bottom_microvolts"]) + 1)))
report("w-rail", lambda w: w[-1]["rail"].update(bound_microvolts=w[-1]["rail"]["bound_microvolts"] + 1))
report("w-ground", lambda w: w[0].update(ground={"refused": "planted"}))
report("w-bounds", lambda w: w[-1]["bounds_microohms"].update(tap=1))
report("w-verdict", lambda w: w[0].update(verdict="fail"))
report("w-condition", lambda w: w[-1]["conditions"].pop())
report("w-leg", lambda w: w[0]["leg"].update(drop_microvolts=w[0]["leg"]["drop_microvolts"] + 1))
report("w-groundleg", lambda w: w[-1]["leg"]["ground"].update(drop_microvolts=w[-1]["leg"]["ground"]["drop_microvolts"] + 1))
report("w-gone", lambda w: w.pop())
report("w-order", lambda w: w.reverse())
c = c[:-1]
report("w-credit")
EOF
wcode=$(python3 -I -c 'import json,sys; print({"pass":0,"fail":1}[json.load(open(sys.argv[1]))["extract"]["verdict"]])' "$E")
check "Sentinel-03's expected windows pass" 0 "$E" windows "$wcode" "$t/w.json"
for d in bottom rail ground bounds verdict condition leg groundleg gone order credit; do
  check "a window whose $d moved fails" 1 "$E" windows "$wcode" "$t/w-$d.json"
done
check "an extract whose exit code moved fails" 1 "$E" windows "$((1 - wcode))" "$t/w.json"

check "an unknown mode is refused" 1 "$E" bless 1 "$t/w.json"
exit $fail
