#!/usr/bin/env python3
"""AET-WO-4420 CR-H1: what each tool opens at run time, against its set in /TOOLS-MANIFEST.

usage: python3 -I spike/4420/probe-opens.py TRACE.txt TOOLS-MANIFEST OUT.tsv

TRACE.txt is `strace -f -e trace=execve,execveat,open,openat,openat2,clone,clone3,fork,vfork -e status=successful`
of one real CLI run, made in the tools image with strace added (spike/4420/out/stage-b/cr-h1.md says how).
Each process is given the tool whose entry path it or an ancestor executed: the first such entry under the CLI names
it, except that Renode started by the bridge is Renode's, and cargo-kani started by `cargo kani` is cargo-kani's. A file it opened that is not in that tool's set, and is
not under the run's own trees (the checkout, HOME, /tmp, /proc, /sys, /dev, /run, and the CLI's scratch under
/var/lib/aethelgard), is listed in OUT.tsv with the tool
and the count. The summary groups those files by directory.
"""
import collections
import re
import sys

ENTRY = {  # an executed path -> the tool it starts (container/tool-manifest.sh's roots)
    "/usr/bin/kicad-cli": "kicad-cli",
    "/usr/local/bin/renode": "renode",
    "/opt/cargo/bin/cargo": "cargo",
    "/opt/cargo/bin/rustc": "rustc",
    "/opt/cargo/bin/cargo-kani": "cargo-kani",
}
BRIDGE = re.compile(r"/aethelgard-bridge$")
SETS = {  # the tool a process is given -> the sets its files are held to
    "kicad-cli": ["kicad-cli"],
    "renode": ["renode"],
    "cargo": ["cargo", "rustc"],
    "rustc": ["rustc", "cargo"],
    "cargo-kani": ["cargo-kani"],
    "bridge": ["ngspice-library"],
}
RUN_TREES = ("/repo/", "/cache/", "/tmp/", "/proc/", "/sys/", "/dev/", "/run/", "/var/lib/aethelgard/")
LINE = re.compile(r"^(\d+) +(?:<\.\.\. (\w+) resumed>|(\w+)\()(.*)$")
PATH = re.compile(r'"((?:[^"\\]|\\.)*)"')
RET = re.compile(r"= (\d+)(?: <[^>]*>)?$")


def main(trace, manifest, out):
    sets = collections.defaultdict(set)
    for l in open(manifest):
        f = l.split()
        if f and f[0] == "file":
            sets[f[1]].add(f[3])
    parent, tool, opened = {}, {}, collections.defaultdict(collections.Counter)
    pending = {}  # pid -> (syscall, args) of an unfinished call
    for raw in open(trace, errors="replace"):
        raw = raw.rstrip("\n")
        m = LINE.match(raw)
        if not m:
            continue
        pid, resumed, call, rest = int(m.group(1)), m.group(2), m.group(3), m.group(4)
        if rest.endswith("<unfinished ...>"):
            pending[pid] = (call, rest)
            continue
        if resumed:
            call0, rest0 = pending.pop(pid, (resumed, ""))
            call, rest = call0, rest0 + rest
        if pid not in tool:
            tool[pid] = tool.get(parent.get(pid), "cli")
        if call in ("clone", "clone3", "fork", "vfork"):
            r = RET.search(rest)
            if r:
                child = int(r.group(1))
                parent[child] = pid
                tool[child] = tool[pid]
        elif call in ("execve", "execveat"):
            p = PATH.search(rest)
            if not p:
                continue
            path = p.group(1)
            if tool[pid] == "cli" and path in ENTRY:
                tool[pid] = ENTRY[path]
            elif tool[pid] == "cli" and BRIDGE.search(path):
                tool[pid] = "bridge"
            elif tool[pid] in ("cargo", "rustc") and ENTRY.get(path) == "cargo-kani":
                tool[pid] = "cargo-kani"  # `cargo kani` runs cargo-kani as cargo's child
            elif tool[pid] == "bridge" and path in ENTRY:
                tool[pid] = ENTRY[path]
            opened[tool[pid]][path] += 1
        elif call in ("open", "openat", "openat2"):
            if "O_DIRECTORY" in rest:
                continue  # a directory listed, not a file read
            p = PATH.search(rest)
            if p:
                opened[tool[pid]][p.group(1)] += 1

    rows = []
    for t, files in sorted(opened.items()):
        if t not in SETS:
            continue
        held = set().union(*(sets[s] for s in SETS[t]))
        for path, n in sorted(files.items()):
            if path in held or path.startswith(RUN_TREES) or not path.startswith("/"):
                continue
            rows.append((t, path, n))
    with open(out, "w") as o:
        o.write("tool\tpath\topens\n")
        for r in rows:
            o.write("\t".join(map(str, r)) + "\n")
    print(f"processes: {len(tool)}; by tool: {dict(collections.Counter(tool.values()))}")
    for t in SETS:
        files = opened.get(t, {})
        held = set().union(*(sets[s] for s in SETS[t]))
        inset = sum(1 for p in files if p in held)
        outside = [r for r in rows if r[0] == t]
        rel = sum(1 for p in files if not p.startswith("/"))
        print(f"{t}: {len(files)} distinct paths opened or run; {inset} in its set; {len(outside)} outside it and the "
              f"run's trees; {rel} relative")
        dirs = collections.Counter(r[1].rsplit("/", 1)[0] for r in outside)
        for d, c in dirs.most_common(40):
            print(f"    {c:5d}  {d}/")
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 4:
        print("usage: probe-opens.py TRACE.txt TOOLS-MANIFEST OUT.tsv", file=sys.stderr)
        sys.exit(2)
    sys.exit(main(*sys.argv[1:]))
