#!/usr/bin/env python3
"""AET-WO-4423 A0 (RUL-22): judge a Sentinel-03 CI run against ci/expect/sentinel-03.json.

The expectation file is the one source; this script holds no figure of its own.

  s03-expect.py EXPECT verify CODE REPORT      `verify`'s exit code and its last JSON line
  s03-expect.py EXPECT fab CODE REPORT OUT     `verify --fab-out`, and the package directory it may write
  s03-expect.py EXPECT windows CODE REPORT     `extract` on Sentinel-03's board: each supervisor window, whole

Exit 0 when the run is the expected one; otherwise an assertion names the difference.
"""
import json
import os
import sys


def last_json(path):
    return json.loads(open(path).read().strip().splitlines()[-1])


def extract_gate(v):
    extract = [g for g in v["gates"] if g["gate"] == "extract"]
    assert len(extract) == 1, extract
    return extract[0]


def verify(exp, code, v):
    assert "error" not in v, f"refused before its gates: {v['error']}"
    want = exp["verify"]
    assert (code, v["verdict"]) == ({"pass": 0, "fail": 1}[want["verdict"]], want["verdict"]), (code, v["verdict"])
    failing = sorted({g["gate"] for g in v["gates"] if g["verdict"] != "pass"})
    assert failing == sorted(want["failing_gates"]), failing
    g = extract_gate(v)
    assert g["verdict"] == exp["extract"]["verdict"], g["verdict"]
    got = sorted((f["kind"], f["message"]) for f in g["findings"])
    wanted = sorted((f["kind"], f["message"]) for f in exp["extract"]["findings"])
    assert got == wanted, got
    print("Sentinel-03's verify is as ci/expect/sentinel-03.json states:", want["verdict"], *[m for _, m in got], sep="\n  ")


def fab(exp, code, v, out):
    # AET-WO-4424 A7: readiness passes, every gate passes, and the package carries each bound part's credit by name in
    # FAB-NOTES (R2; `windows` holds the extract verdict's conditions to them). A refusal, expected until A7, fails here.
    want = exp["fab_out"]
    assert want["status"] == "written", want
    verify(exp, code, v)
    assert code == 0 and v["fab"]["status"] == "written", (code, v.get("fab"))
    notes = open(os.path.join(out, "FAB-NOTES.md")).read()
    for c in want["credits"]:
        assert c in notes, ("not in FAB-NOTES.md", c)
    print("Sentinel-03's package is written as ci/expect/sentinel-03.json states:", *want["credits"], sep="\n  ")


def windows(exp, code, x):
    # AET-WO-4424 (F50 3): `verify`'s JSON carries no window, so `extract`'s own report is judged. Each window is
    # compared whole (both halves, the bounds, the bottom, the verdict, its conditions and a tied monitor's legs),
    # with its domain. Since stage 2 the board is Sentinel-03's own (R4).
    assert "error" not in x, f"refused before its gates: {x['error']}"
    want = exp["extract"]["verdict"]
    assert (code, x["verdict"]) == ({"pass": 0, "fail": 1}[want], want), (code, x["verdict"])
    got = [dict(w, domain=s["domain"]) for s in x["supplies"] for w in s.get("windows", [])]
    assert got == exp["windows"], json.dumps(got, indent=1)
    for c in exp["fab_out"]["credits"]:
        assert c in x["conditions"], ("not in the extract verdict's conditions", c)
    print("Sentinel-03's windows are as ci/expect/sentinel-03.json states:",
          *[f"{w['device']} by {w['monitor']}: {w['verdict']}, bottom {w['bottom_microvolts']} uV" for w in got],
          sep="\n  ")


def main(argv):
    if len(argv) < 5 or argv[2] not in ("verify", "fab", "windows"):
        sys.exit(__doc__)
    exp = json.load(open(argv[1]))
    mode, code, v = argv[2], int(argv[3]), last_json(argv[4])
    if mode == "verify":
        verify(exp, code, v)
    elif mode == "windows":
        assert len(argv) == 5, __doc__
        windows(exp, code, v)
    else:
        assert len(argv) == 6, __doc__
        fab(exp, code, v, argv[5])


if __name__ == "__main__":
    main(sys.argv)
