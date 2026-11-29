"""AET-WO-4414 (1): one emit's profile lines (spike/4414/proto/prof.patch) as tables.

Usage: python3 -I profile.py <lines.tsv> [<lines.tsv> ...]
Each file holds one emit's lines: pid, tag, stage, seconds, counts.
Prints, per file: the once-only stages; each step's wall and serial judging;
per (step, rung) each stage's seconds and the router's counts.
"""
import collections
import sys

ONCE = ["S1_validate_design_stack", "S2_placed", "S3_extract_lines",
        "S13a_ladder_record", "S13b_sheet_bom", "ladder_total", "emit_moved_total"]
RUNG = ["S4_join_part_of", "S5_router_new", "S6_pairs", "S7_net_queue", "S8_zone_loop",
        "S9a_segments_judge_work", "S9b_check", "S9c_connectivity", "S9d_pairs",
        "S5_S9_route_with", "S10_copper_write", "S11_extract_read", "S12_bound_joined"]


def counts(extra):
    out = {}
    for kv in extra.split():
        if "=" in kv:
            k, v = kv.split("=", 1)
            out[k] = v
    return out


def load(path):
    rows = []
    with open(path) as f:
        for line in f:
            parts = line.rstrip("\n").split("\t")
            if len(parts) < 4:
                continue
            pid, tag, stage, secs = parts[:4]
            rows.append((pid, tag, stage, float(secs), counts(parts[4] if len(parts) > 4 else "")))
    return rows


def report(path):
    rows = load(path)
    print(f"## {path}\n")
    once = {r[2]: r for r in rows if r[1] == "emit"}
    print("| stage | s | counts |\n|---|---|---|")
    for s in ONCE:
        if s in once:
            print(f"| {s} | {once[s][3]:.2f} | {' '.join(f'{k}={v}' for k, v in once[s][4].items())} |")
    steps = sorted({r[1] for r in rows if r[1].startswith("s") and "r" not in r[1]})
    print("\n| step | threads wall s | serial judge s |\n|---|---|---|")
    for st in steps:
        d = {r[2]: r[3] for r in rows if r[1] == st}
        print(f"| {st} | {d.get('step_threads_wall', 0):.2f} | {d.get('step_judge_serial', 0):.2f} |")
    per = collections.defaultdict(dict)
    cnt = collections.defaultdict(dict)
    for _, tag, stage, secs, c in rows:
        if tag.startswith("s") and "r" in tag:
            per[tag][stage] = per[tag].get(stage, 0) + secs
            cnt[tag].update({f"{stage[:3]}.{k}": v for k, v in c.items()})
    print("\n| rung | " + " | ".join(s.split("_", 1)[0] for s in RUNG) + " |")
    print("|---|" + "---|" * len(RUNG))
    tot = collections.Counter()
    for tag in sorted(per, key=lambda t: (int(t[1:t.index('r')]), t[t.index('r') + 1:])):
        print(f"| {tag} | " + " | ".join(f"{per[tag].get(s, 0):.2f}" for s in RUNG) + " |")
        for s in RUNG:
            tot[s] += per[tag].get(s, 0)
    print("| sum | " + " | ".join(f"{tot[s]:.2f}" for s in RUNG) + " |")
    print("\n| rung | counts |\n|---|---|")
    for tag in sorted(cnt):
        print(f"| {tag} | {' '.join(f'{k}={v}' for k, v in sorted(cnt[tag].items()))} |")
    print()


for p in sys.argv[1:]:
    report(p)
