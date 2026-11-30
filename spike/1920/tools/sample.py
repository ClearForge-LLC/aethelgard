#!/usr/bin/env python3
"""AET-WO-1920: sample one capped-run scope from the host, every 0.5 s, until it is gone.

Derived from spike/1918/tools/sample.py (its floor rule kept): reads the scope from capped-run's
`scope=` stderr line and keeps, per sample, the cgroup's memory.current and memory.peak, memory.stat's
anon, shmem, file and kernel, the summed VmRSS of every process in the scope, and the largest one's
comm and VmRSS. At the end it writes one summary line: the peaks of each, and the last memory.peak
read (a high-water mark of the cgroup's charge, page cache included).

If the host's MemAvailable falls under 12 GiB, the scope (ours) is SIGKILLed and a STOP line written.
usage: sample.py <capped-run stderr log> <out.jsonl>     Stdlib only; run with python3 -I.
"""
import json
import os
import subprocess
import sys
import time

FLOOR_KIB = int(os.environ.get("AET1920_FLOOR_GIB", "12")) * 1024 * 1024
STAT_KEYS = ("anon", "file", "shmem", "kernel")


def read(path):
    try:
        with open(path) as f:
            return f.read()
    except OSError:
        return None


def avail():
    for line in (read("/proc/meminfo") or "").splitlines():
        if line.startswith("MemAvailable:"):
            return int(line.split()[1])
    return FLOOR_KIB


def rss(pid):
    comm = (read(f"/proc/{pid}/comm") or "?").strip()
    for line in (read(f"/proc/{pid}/status") or "").splitlines():
        if line.startswith("VmRSS:"):
            return comm, int(line.split()[1])
    return comm, 0


def scope_from(log):
    for _ in range(1200):
        for line in (read(log) or "").splitlines():
            if line.startswith("capped-run: scope="):
                return line.split()[1].split("=", 1)[1]
        time.sleep(0.1)
    sys.exit("sample.py: no scope= line in 120 s")


def main():
    log, out = sys.argv[1], sys.argv[2]
    scope = scope_from(log)
    d = "/sys/fs/cgroup" + scope
    unit = os.path.basename(scope)
    t0 = time.time()
    stopped = False
    pk = {"current": 0, "anon": 0, "anon_shmem": 0, "anon_shmem_kernel": 0, "rss_sum_kib": 0, "rss_top_kib": 0}
    top_comm = ""
    last_peak = None
    n = 0
    with open(out, "w") as f:
        f.write(json.dumps({"scope": scope, "t0": t0}) + "\n")
        while os.path.isdir(d):
            t = time.time()
            cur, peak = read(d + "/memory.current"), read(d + "/memory.peak")
            if cur is None:
                break
            stat = {}
            for line in (read(d + "/memory.stat") or "").splitlines():
                k, v = line.split()
                if k in STAT_KEYS:
                    stat[k] = int(v)
            pids = [int(x) for x in (read(d + "/cgroup.procs") or "").split()]
            procs = [rss(p) for p in pids]
            s = {"t": round(t - t0, 2), "current": int(cur), "peak": int(peak) if peak else None, **stat,
                 "rss_sum_kib": sum(r for _, r in procs)}
            big = max(procs, key=lambda x: x[1], default=("", 0))
            s["top"] = big
            if peak:
                last_peak = int(peak)
            pk["current"] = max(pk["current"], s["current"])
            pk["anon"] = max(pk["anon"], stat.get("anon", 0))
            pk["anon_shmem"] = max(pk["anon_shmem"], stat.get("anon", 0) + stat.get("shmem", 0))
            pk["anon_shmem_kernel"] = max(pk["anon_shmem_kernel"], stat.get("anon", 0) + stat.get("shmem", 0) + stat.get("kernel", 0))
            pk["rss_sum_kib"] = max(pk["rss_sum_kib"], s["rss_sum_kib"])
            if big[1] > pk["rss_top_kib"]:
                pk["rss_top_kib"], top_comm = big[1], big[0]
            n += 1
            # Every sample for the first minute, then one in ten (the summary keeps every peak).
            if n <= 120 or n % 10 == 0:
                f.write(json.dumps(s) + "\n")
                f.flush()
            a = avail()
            if stopped or a < FLOOR_KIB:
                env = dict(os.environ, XDG_RUNTIME_DIR=f"/run/user/{os.getuid()}")
                r = subprocess.run(["systemctl", "--user", "kill", "-s", "KILL", unit], env=env,
                                   capture_output=True, text=True, check=False)
                f.write(json.dumps({"STOP": "MemAvailable under the floor", "avail_kib": a, "t": s["t"], "rc": r.returncode}) + "\n")
                f.flush()
                stopped = True
            time.sleep(max(0.0, 0.5 - (time.time() - t)))
        f.write(json.dumps({"summary": pk, "rss_top_comm": top_comm, "memory_peak_last": last_peak,
                            "samples": n, "end": round(time.time() - t0, 2), "stopped": stopped}) + "\n")


if __name__ == "__main__":
    main()
