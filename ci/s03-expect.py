#!/usr/bin/env python3
"""AET-WO-4423 A0 (RUL-22): judge a Sentinel-03 CI run against ci/expect/sentinel-03.json.

The expectation file is the one source; this script holds no figure of its own.

  s03-expect.py EXPECT verify CODE REPORT      `verify`'s exit code and its last JSON line
  s03-expect.py EXPECT fab CODE REPORT OUT     `verify --fab-out`, and the package directory it may write
  s03-expect.py EXPECT bound CODE REPORT OUT   the planted binding's `verify --fab-out` (ci/plant-s03-bound.py)
  s03-expect.py EXPECT windows CODE REPORT     `extract` on the planted board: each supervisor window, whole

Exit 0 when the run is the expected one; otherwise an assertion names the difference.
"""
import json
import os
import sys


def last_json(path):
    return json.loads(open(path).read().strip().splitlines()[-1])


def gates_but_extract_pass(v):
    others = [(g["gate"], g["verdict"]) for g in v["gates"] if g["gate"] != "extract" and g["verdict"] != "pass"]
    assert not others, others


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
    want = exp["fab_out"]
    # a written package is a later stage's (A7) expectation: until then this script knows only a refusal
    assert want["status"] == "refused", want
    e = v["error"]
    assert (code, e["kind"], e["id"]) == (2, want["kind"], want["id"]), (code, e)
    m = e["message"]
    for part in want["unsensed"]:
        phrase = f"monitored by U32, but U32 does not sense at {part}'s pin; the drop between is not bounded"
        assert phrase in m, (phrase, m)
    n = len(want["unsensed"])
    assert m.count("powered part(s)") == 1 and f"{n} powered part(s)" in m, m
    assert not os.path.exists(out), "a package was written"
    print("Sentinel-03's readiness refuses it as ci/expect/sentinel-03.json states:", m)


def bound(exp, code, v, out):
    want = exp["planted_binding"]
    assert "error" not in v, f"refused before its gates: {v['error']}"
    assert code == 1 and v["verdict"] == "fail", (code, v["verdict"])
    g = extract_gate(v)
    assert g["verdict"] == "fail", g
    kinds = sorted(f["kind"] for f in g["findings"])
    assert kinds == sorted(want["extract_kinds"]), kinds
    untapped = sorted(f["message"] for f in g["findings"] if f["kind"] == "monitor_untapped")
    assert len(untapped) == len(want["untapped"]), untapped
    for m, part in zip(untapped, sorted(want["untapped"])):
        assert m.startswith(part + " (`monitor_bound`), and the copper does not tap it"), m
        sides = [s for s in ("rail", "ground") if f"refused: {s}: " in m or f"; {s}: " in m]
        assert sides == want["untapped_sides"], (sides, m)
    gates_but_extract_pass(v)
    assert v["fab"]["status"] == "not_written", v["fab"]
    assert not os.path.exists(out), "a package was written"
    print("the planted binding is refused by its copper:", *untapped, sep="\n  ")


def windows(exp, code, x):
    # AET-WO-4424 (F50 3): `verify`'s JSON carries no window, so `extract`'s own report is judged. Each window is
    # compared whole (both halves, the bounds, the bottom, the verdict and its conditions), with its domain.
    want = exp["planted_binding"]
    assert "error" not in x, f"refused before its gates: {x['error']}"
    assert (code, x["verdict"]) == (1, "fail"), (code, x["verdict"])
    got = [dict(w, domain=s["domain"]) for s in x["supplies"] for w in s.get("windows", [])]
    assert got == want["windows"], json.dumps(got, indent=1)
    print("the planted board's windows are as ci/expect/sentinel-03.json states:",
          *[f"{w['device']} by {w['monitor']}: {w['verdict']}, bottom {w['bottom_microvolts']} uV" for w in got],
          sep="\n  ")


def main(argv):
    if len(argv) < 5 or argv[2] not in ("verify", "fab", "bound", "windows"):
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
        (fab if mode == "fab" else bound)(exp, code, v, argv[5])


if __name__ == "__main__":
    main(sys.argv)
