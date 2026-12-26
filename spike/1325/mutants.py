#!/usr/bin/env python3
"""AET-WO-1325: one mutant per guard the work order adds, each against the suite it lives in.

    python3 -I spike/1325/mutants.py LOGDIR [ID ...]

For each mutant: the one unique `old` text in `file` is replaced by `new`, the named tests run
(release, CARGO_BUILD_JOBS=6, RUST_TEST_THREADS=6), and the source is restored byte for byte and
touched. A mutant is KILLED only when a test failed (`test result: FAILED` in its log); a build
error is BUILD, never a kill. Prints one line per mutant: <id> <KILLED|SURVIVED|BUILD> <secs>.
"""
import os, subprocess, sys, time

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
IR = ("aethelgard-ir", ["--test", "envelope"])
ENV = ("aethelgard-eda", ["--test", "envelope_1325"])
FRAME = ("aethelgard-eda", ["--lib", "the_frame_judge"])
E = "crates/aethelgard-ir/src/envelope.rs"
P = "crates/aethelgard-eda/src/pcb.rs"
S = "crates/aethelgard-eda/src/schematic.rs"
R = "crates/aethelgard-eda/src/route/read.rs"
F = "if false {"

MUTANTS = [
    # the IR's refusals (validate)
    ("ir-outline-max", E, "if value == 0 || value > MAX_OUTLINE_UM {", "if value == 0 {", IR),
    ("ir-outline-over-bound", E, "&& (o.width > m.width || o.height > m.height)", "&& false", IR),
    ("ir-drill", E, "let Some(row) = mounting_hole_row(hole.drill_um) else {",
     "let Some(row) = mounting_hole_row(hole.drill_um).or(mounting_hole_row(3_200)) else {", IR),
    ("ir-keep-out-under-pad", E, "if hole.keep_out_um < row.pad_radius_um {", F, IR),
    ("ir-hole-off-board", E, "if x < r || y < r || x + r > w || y + r > h {", "if x < r || y < r || x + r > w {", IR),
    ("ir-hole-pad-edge", E, "hole.keep_out_um.max(row.pad_radius_um + EDGE_CLEARANCE_UM)", "hole.keep_out_um", IR),
    ("ir-holes-overlap", E, "if dx * dx + dy * dy < reach * reach {", "if dx * dx + dy * dy < reach {", IR),
    ("ir-fixed-rotation", E, "if !matches!(f.rotation, 0 | 90 | 180 | 270) {", F, IR),
    ("ir-fixed-back", E, "if f.side == Side::Back {", F, IR),
    ("ir-fixed-off-board", E, "if !inside(f.x_um, f.y_um) {", F, IR),
    ("ir-keep-out-area", E, "if k.x0_um >= k.x1_um || k.y0_um >= k.y1_um {", F, IR),
    ("ir-keep-out-off-board", E, "if !inside(k.x1_um, k.y1_um) {", F, IR),
    ("ir-keep-out-no-layer", E, "if k.layers.is_empty() {", F, IR),
    ("ir-keep-out-layer", E, "if !copper.contains(layer) || !seen.insert(layer.as_str()) {",
     "if !seen.insert(layer.as_str()) {", IR),
    ("ir-hole-reference", E, "let why = if !numbered {", "let why = if false {", IR),
    ("ir-fixed-unknown", E, "let why = if !parts.contains(&k) {", "let why = if false {", IR),
    ("ir-board-calls-validate", "crates/aethelgard-ir/src/board.rs",
     "e.validate(self.max_outline_um, self.copper_layers)\n                .map_err(E::Envelope)?;",
     "let _ = e;", IR),
    ("ir-validate-calls-references", "crates/aethelgard-ir/src/lib.rs",
     "e.validate_references(&declared)\n                .map_err(IrValidationError::Envelope)?;",
     "let _ = (e, declared);", IR),
    # the placer and the emitter
    ("eda-unsupported-radio", P, '(false, _) => Some("a radio module, whose corner sets the outline\'s top-right"),',
     "(false, _) => None,", ENV),
    ("eda-no-spot-named", P, "let no_spot = |reference: &str| match frame {",
     "let no_spot = |reference: &str| match None::<&Frame> {", ENV),
    ("eda-anchored-displaced", P, "if frame.is_some() && free < taken.len() {", F, ENV),
    ("eda-fixed-rotation", P,
     "if (Some(i) == mcu || items[i].part.seat.is_some()) && f.rotation != items[i].rotation {", F, ENV),
    ("eda-fixed-off-board", P, "        if !board.contains(p.courtyard) {", "        " + F, ENV),
    ("eda-fixed-on-hole", P, "if let Some((hole, _)) = holes.iter().find(|(_, r)| r.overlaps(p.courtyard)) {",
     "if let Some((hole, _)) = holes.iter().filter(|_| false).find(|(_, r)| r.overlaps(p.courtyard)) {", ENV),
    ("eda-fixed-on-keep-out", P, "if let Some(k) = keep_outs.iter().position(|r| r.overlaps(p.courtyard)) {",
     "if let Some(k) = keep_outs.iter().filter(|_| false).position(|r| r.overlaps(p.courtyard)) {", ENV),
    ("eda-fixed-overlap", P, "if let Some((_, b)) = fixed[n + 1..].iter().find(|(_, b)| b.keep.overlaps(a.keep)) {",
     "if let Some((_, b)) = fixed[n + 1..].iter().filter(|_| false).find(|(_, b)| b.keep.overlaps(a.keep)) {", ENV),
    ("eda-blocked-keep-outs", P, ".chain(self.keep_outs.iter().copied())", "", ENV),
    ("eda-judge-moved", P, "if placed[*i] != *p {", F, FRAME),
    ("eda-judge-off-board", P, "if !f.board.contains(p.courtyard) || !f.board.contains(p.keep) {", F, FRAME),
    ("eda-judge-on-hole", P, "if let Some((hole, _)) = f.holes.iter().find(|(_, r)| r.overlaps(p.keep)) {",
     "if let Some((hole, _)) = f.holes.iter().filter(|_| false).find(|(_, r)| r.overlaps(p.keep)) {", FRAME),
    ("eda-judge-on-keep-out", P, "if let Some(k) = f.keep_outs.iter().position(|r| r.overlaps(p.keep)) {",
     "if let Some(k) = f.keep_outs.iter().filter(|_| false).position(|r| r.overlaps(p.keep)) {", FRAME),
    ("eda-hole-reference-on-fab", P, "|| part.lib_id == schematic::MOUNTING_HOLE", "|| false", ENV),
    ("eda-hole-zone-connect", P, ".is_none_or(|net| net.starts_with(parity::UNCONNECTED))", ".is_none_or(|_| false)", ENV),
    ("eda-hole-out-of-bom", S, ".filter(|p| p.lib_id != TEST_POINT && p.lib_id != MOUNTING_HOLE)",
     ".filter(|p| p.lib_id != TEST_POINT)", ENV),
    ("eda-outline-bound", S, ".map(|e| e.outline_um)\n        .or(spec.board.max_outline_um)", ".and(spec.board.max_outline_um)", ENV),
    ("eda-holes-drawn", S, "parts.extend(holes(spec));", "", ENV),
    # the router, the judge, the reader and --spec
    ("route-tracks-blocked", "crates/aethelgard-eda/src/route/search.rs",
     "for node in grid.nodes(e.rect.grow(r.width_nm / 2 + EPS_NM)) {",
     "for node in grid.nodes(e.rect.grow(r.width_nm / 2 + EPS_NM)).take(0) {", ENV),
    ("route-vias-blocked", "crates/aethelgard-eda/src/route/search.rs",
     "for node in grid.nodes(e.rect.grow(r.via_nm / 2 + EPS_NM)) {",
     "for node in grid.nodes(e.rect.grow(r.via_nm / 2 + EPS_NM)).take(0) {", ENV),
    # survives: no measured board has an escape stub the grid's own blocking leaves free
    ("route-escape-clear", "crates/aethelgard-eda/src/route/search.rs",
     ".all(|e| e.routed_layer() != Some(Layer::F) || Shape { rect: e.rect, r: 0 }.clear(shape, 0))",
     ".all(|_| true)", ENV),
    ("judge-copper", "crates/aethelgard-eda/src/route/judge.rs", "if forbidden && item.shape.enters(e.rect) {", F, ENV),
    ("judge-courtyard", "crates/aethelgard-eda/src/route/judge.rs", "if yard.is_some_and(|y| y.overlaps(e.rect)) {", F, ENV),
    ("read-area-form", R, "        .find(exact)", "        .next()", ENV),
    ("spec-outline", R, "    if (w, h) != want {", "    " + F, ENV),
    ("spec-hole", R, "if (lib.as_deref(), origin, rotation, layer.as_deref()) != want",
     "if (lib.as_deref(), want.1, rotation, layer.as_deref()) != want", ENV),
    ("spec-hole-count", R, "if drawn != holes {", F, ENV),
    ("spec-fixed", R, "if (origin, rotation, layer.as_deref()) != want {", F, ENV),
    ("spec-areas", R, "if areas != derived {", F, ENV),
    ("fab-hole-named", "crates/aethelgard-eda/src/fab.rs",
     ".is_some_and(|e| e.holes().iter().any(|h| h.reference == part.reference));", ".is_some_and(|_| false);", ENV),
]


def main():
    logdir = sys.argv[1]
    only = set(sys.argv[2:])
    os.makedirs(logdir, exist_ok=True)
    env = dict(os.environ, CARGO_BUILD_JOBS="6", RUST_TEST_THREADS="6")
    for mid, path, old, new, (crate, args) in MUTANTS:
        if only and mid not in only:
            continue
        full = os.path.join(REPO, path)
        with open(full, "rb") as f:
            orig = f.read()
        text = orig.decode()
        n = text.count(old)
        if n != 1:
            print(f"{mid} NOT-UNIQUE {n}", flush=True)
            continue
        t0 = time.time()
        try:
            with open(full, "w") as f:
                f.write(text.replace(old, new))
            log = os.path.join(logdir, mid + ".log")
            with open(log, "w") as out:
                rc = subprocess.run(["cargo", "test", "--release", "-p", crate] + args,
                                    cwd=REPO, env=env, stdout=out, stderr=subprocess.STDOUT).returncode
        finally:
            with open(full, "wb") as f:
                f.write(orig)
            os.utime(full)
        body = open(log).read()
        if "test result: FAILED" in body:
            verdict = "KILLED"
        elif rc != 0:
            verdict = "BUILD"
        else:
            verdict = "SURVIVED"
        print(f"{mid} {verdict} {time.time() - t0:.0f}", flush=True)


if __name__ == "__main__":
    main()
