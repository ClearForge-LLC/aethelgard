#!/usr/bin/env python3
"""AET-WO-4423 A3, ruled 2026-12-17T04:30Z and 05:55Z: the planted Sentinel-03 board's fill, as KiCad fills it, against
ci/expect/s03-bound-fill.tsv.

  s03-fill.py measure BOARD > MEASURED.tsv
      KiCad's own fill of BOARD (pcbnew; the tools image), read-only. One row per fact, tab-separated:
        mode   NET LAYER MODE        each fill zone's island removal as the file sets it (`always`, or another)
        sense  REF.PAD NET LAYER     each pour keep-out the board names for a sense branch's monitor pin, by its name
        island NET LAYER MM2 X Y     each fill piece removing islands drops (filled with removal never, then always)
        touch  REF.PAD NET LAYER YES each pad on a filled net and layer: does the kept fill overlap its copper; a
                                     name a footprint repeats (J5.MP) is numbered in file order, REF.PAD#2 on
  s03-fill.py judge EXPECT MEASURED EXTRACT
      Exit 0 when MEASURED is the board EXPECT states and every pad the base's fill touched is still touched but
      exactly the sense pins the board names; otherwise an assertion names the difference. EXTRACT is `extract`'s
      report on the same board: its reader holds the board's keep-outs, names and all, to the ones the engine's
      sense branches derive (`route::sense::areas`), so the names here come from the derivation, never a list.

EXPECT holds the measured rows of three boards, each row prefixed by its board: `base` (the engine at 0f43995c) and
`margin` (the F33 fence alone, a probe) are historical and gate only through `base`; `a3` is this board as last
measured, and the run must reproduce its modes, senses, touches and island count per net and layer. Island areas
are reported, not gated.
"""
import json
import sys
from collections import Counter


def rows(path, board=None):
    out = []
    for line in open(path):
        if not line.strip() or line.startswith("#"):
            continue
        f = line.rstrip("\n").split("\t")
        if board is not None:
            if f[0] != board:
                continue
            f = f[1:]
        out.append(f)
    return out


def measure(path):
    import pcbnew

    b = pcbnew.LoadBoard(path)
    zones = [z for z in b.Zones() if not z.GetIsRuleArea()]
    for z in zones:
        for lid in z.GetLayerSet().CuStack():
            mode = "always" if z.GetIslandRemovalMode() == pcbnew.ISLAND_REMOVAL_MODE_ALWAYS else str(z.GetIslandRemovalMode())
            print(f"mode\t{z.GetNetname()}\t{b.GetLayerName(lid)}\t{mode}")
    for z in b.Zones():
        name = z.GetZoneName()
        if z.GetIsRuleArea() and name.startswith("sense "):
            ref, num = name[len("sense "):].split(".")
            pad = next(p for p in b.FindFootprintByReference(ref).Pads() if p.GetNumber() == num)
            print(f"sense\t{ref}.{num}\t{pad.GetNetname()}\t{b.GetLayerName(z.GetFirstLayer())}")

    def fill(mode):
        for z in zones:
            z.SetIslandRemovalMode(mode)
        pcbnew.ZONE_FILLER(b).Fill(b.Zones())
        out = {}
        for z in zones:
            for lid in z.GetLayerSet().CuStack():
                p = z.GetFilledPolysList(lid)
                out[(z.GetNetname(), b.GetLayerName(lid))] = p
        return out

    def pieces(p):
        return [(p.Outline(i).Area() / 1e12, p.Outline(i).BBox().GetCenter()) for i in range(p.OutlineCount())]

    def key(a, c):
        return (round(a, 2), c.x // 100000, c.y // 100000)

    kept_all = {k: pieces(p) for k, p in fill(pcbnew.ISLAND_REMOVAL_MODE_NEVER).items()}
    cut = fill(pcbnew.ISLAND_REMOVAL_MODE_ALWAYS)
    for (net, layer), p in sorted(cut.items()):
        kept = {key(a, c) for a, c in pieces(p)}
        for a, c in kept_all[(net, layer)]:
            if key(a, c) not in kept:
                print(f"island\t{net}\t{layer}\t{a:.3f}\t{c.x / 1e6:.1f}\t{c.y / 1e6:.1f}")
    for (net, layer), p in sorted(cut.items()):
        lid = b.GetLayerID(layer)
        seen = Counter()
        for fp in b.GetFootprints():
            for pad in fp.Pads():
                if pad.GetNetname() != net or not pad.IsOnLayer(lid):
                    continue
                s = pcbnew.SHAPE_POLY_SET()
                pad.TransformShapeToPolygon(s, lid, 0, 1000, pcbnew.ERROR_INSIDE)
                s.BooleanIntersection(p)
                name = f"{fp.GetReference()}.{pad.GetNumber()}"
                seen[name] += 1
                if seen[name] > 1:
                    name += f"#{seen[name]}"
                print(f"touch\t{name}\t{net}\t{layer}\t{'yes' if s.Area() > 0 else 'no'}")


def facts(rs):
    """Rows as the judge compares them: modes, senses and touches as sets, islands counted per net and layer."""
    by = {"mode": set(), "sense": set(), "touch": {}, "island": Counter()}
    for f in rs:
        if f[0] == "mode":
            by["mode"].add(tuple(f[1:]))
        elif f[0] == "sense":
            by["sense"].add(tuple(f[1:]))
        elif f[0] == "touch":
            assert tuple(f[1:4]) not in by["touch"], f"pad {f[1:4]} measured twice"
            by["touch"][tuple(f[1:4])] = f[4]
        elif f[0] == "island":
            by["island"][tuple(f[1:3])] += 1
        else:
            raise AssertionError(f"unknown row {f}")
    return by


def judge(expect, measured, extract):
    report = json.loads(open(extract).read().strip().splitlines()[-1])
    assert "error" not in report, f"extract refused the board, keep-outs unjudged: {report['error']}"
    now = facts(rows(measured))
    a3 = facts(rows(expect, "a3"))
    base = facts(rows(expect, "base"))
    assert now["mode"], "no fill zone"
    off = sorted(m for m in now["mode"] if m[2] != "always")
    assert not off, f"fill zone(s) keeping islands: {off}"
    assert now["sense"], "the board names no sense keep-out"
    for k in ("mode", "sense", "touch", "island"):
        run, file = (set(x.items()) if isinstance(x, dict) else x for x in (now[k], a3[k]))
        assert run == file, f"{k}: the board is not the one the file states: run only {sorted(run - file)}, file only {sorted(file - run)}"
    assert set(now["touch"]) == set(base["touch"]), "the board's filled pads are not the base's"
    lost = {k for k, v in base["touch"].items() if v == "yes" and now["touch"][k] != "yes"}
    # each sense pin the board names, on each layer its keep-out stands on where the base's fill touched it
    named = {k for k in now["sense"] if base["touch"].get(k) == "yes"}
    assert lost == named, f"pads whose fill contact is gone {sorted(lost)} are not the sense pins the board names where the base's fill touched them {sorted(named)}"
    gained = sorted(k for k, v in now["touch"].items() if v == "yes" and base["touch"].get(k) != "yes")
    print(f"pass: {len(now['mode'])} fill zone layer(s) removing islands; {sum(now['island'].values())} island(s); "
          f"fill contact lost only at the sense pins {sorted(p for p, _, _ in lost)}; named, never touched {sorted(now['sense'] - named)}; gained {gained}")


if __name__ == "__main__":
    if sys.argv[1] == "measure":
        measure(sys.argv[2])
    elif sys.argv[1] == "judge":
        judge(*sys.argv[2:5])
    else:
        sys.exit(f"usage: {sys.argv[0]} measure BOARD | judge EXPECT MEASURED EXTRACT")
