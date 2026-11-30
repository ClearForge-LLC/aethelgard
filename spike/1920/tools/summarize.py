#!/usr/bin/env python3
"""AET-WO-1920: one census tag's rows as a TSV, heaviest first.

Per row: the container's wall (host clock, lock wait excluded), cargo's `finished in` summed over the binaries
the row ran, tests passed/failed, the peak of anon + shmem (the ranking figure), the peak summed VmRSS, the
largest process and its VmRSS, the last memory.peak read (page cache included), the load average at start,
and the `Compiling` lines (a row that compiled is not a measurement of a fresh build).
usage: summarize.py CENSUS_DIR TAG > out.tsv        Stdlib only; run with python3 -I.
"""
import json, os, re, subprocess, sys

root, tag = sys.argv[1], sys.argv[2]
d = os.path.join(root, tag)
rows = []
for name in sorted(os.listdir(d)):
    r = os.path.join(d, name)
    if not os.path.exists(os.path.join(r, "result")):
        continue
    meta = dict(l.split("=", 1) for l in open(os.path.join(r, "meta")).read().splitlines() if "=" in l and not l.startswith("cmd"))
    log = ""
    if os.path.exists(os.path.join(r, "log.zst")):
        log = subprocess.run(["zstd", "-dc", os.path.join(r, "log.zst")], capture_output=True, text=True).stdout
    elif os.path.exists(os.path.join(r, "log")):
        log = open(os.path.join(r, "log")).read()
    err = open(os.path.join(r, "cap.log"), errors="replace").read()
    passed = failed = 0
    fin = 0.0
    for m in re.finditer(r"test result: \w+\. (\d+) passed; (\d+) failed;.*finished in ([0-9.]+)s", log + "\n" + err):
        passed += int(m.group(1)); failed += int(m.group(2)); fin += float(m.group(3))
    compiling = len(re.findall(r"^\s+Compiling ", err, re.M))
    summ = {}
    for line in open(os.path.join(r, "samples.jsonl")):
        if '"summary"' in line:
            summ = json.loads(line)
    s = summ.get("summary", {})
    gib = lambda b: round(b / 2**30, 2)
    rows.append([name, round(float(meta.get("wall", "nan")), 1), round(fin, 1), passed, failed,
                 open(os.path.join(r, "result")).read().strip(), gib(s.get("anon_shmem", 0)),
                 gib(s.get("rss_sum_kib", 0) * 1024), summ.get("rss_top_comm", ""), gib(s.get("rss_top_kib", 0) * 1024),
                 gib(summ.get("memory_peak_last") or 0), meta.get("load_start", "").split(" ")[0], compiling])
rows.sort(key=lambda x: -x[1])
print("\t".join(["row", "wall_s", "finished_in_s", "passed", "failed", "result", "anon_shmem_gib", "rss_sum_gib",
                 "top_comm", "top_rss_gib", "memory_peak_gib", "load1_start", "compiling"]))
for x in rows:
    print("\t".join(map(str, x)))
