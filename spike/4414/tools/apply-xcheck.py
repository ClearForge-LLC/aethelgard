#!/usr/bin/env python3
"""apply-xcheck.py <tree> [mutant]: R2's cross-check, full rebuild against incremental.

Spike only (AET-WO-4414 (2), the Q2 ruling). Apply after apply-counts.py,
whose rung tag it reuses. Inert unless AET4414_XCHECK names a file.

After every Router::refresh, it copies the incremental maps (every kind and
layer of `track` and `via`, every junction's `near`) and checks that the
dirty marks are all clear. It then runs the full Router::remap, compares the
two, and logs one line per refresh:
    tag  kind  event  nets  ok | MISMATCH <first differing node per map, count>
Here `kind` is queue (the net queue's rip-up event) or zone (Router::rip,
which the zone loop calls), `event` counts per router, and `nets` are the
nets taken up. The incremental maps are then put back, so the run's bytes
are R2's own, not the full rebuild's.

Mutants (one per binary), each the guard it plants against:
  edge-short  edge_box one PITCH_NM short (the re-claim clipped a cell short)
  via-reach   via_box drops the via's copper reach (keeps the hole reach only)
  near-kept   unlay leaves the ripped net's junction `near` as it was
  no-refresh  the net queue's event never refreshes (the R1 mutant; judged by
              bytes, not by this check)
"""
import pathlib
import sys

tree = pathlib.Path(sys.argv[1])
mutant = sys.argv[2] if len(sys.argv) > 2 else None
src = tree / "crates/aethelgard-eda/src"

XCHECK = '''//! AET-WO-4414 spike only: R2's cross-check log. Never on the branch.
use std::cell::{Cell, RefCell};
use std::io::Write;
thread_local! {
    static KIND: Cell<u8> = const { Cell::new(0) };
    static EVENT: Cell<usize> = const { Cell::new(0) };
    static NETS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}
pub fn on() -> bool {
    std::env::var_os("AET4414_XCHECK").is_some()
}
pub fn begin() {
    EVENT.with(|e| e.set(0));
    NETS.with(|n| n.borrow_mut().clear());
}
pub fn kind(k: u8) {
    KIND.with(|c| c.set(k));
}
pub fn unlaid(net: &str) {
    NETS.with(|n| n.borrow_mut().push(net.to_owned()));
}
pub fn checked(diff: &str) {
    let Some(path) = std::env::var_os("AET4414_XCHECK") else {
        return;
    };
    let kind = match KIND.with(|c| c.replace(0)) {
        1 => "queue",
        2 => "zone",
        _ => "other",
    };
    let event = EVENT.with(|e| {
        e.set(e.get() + 1);
        e.get()
    });
    let nets = NETS.with(|n| std::mem::take(&mut *n.borrow_mut())).join(",");
    let tag = crate::counts::tag();
    let verdict = if diff.is_empty() { "ok".to_owned() } else { format!("MISMATCH{diff}") };
    let line = format!("{tag}\\t{kind}\\t{event}\\t{nets}\\t{verdict}\\n");
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    f.write_all(line.as_bytes()).unwrap();
}
'''

CHECK = '''        self.dirty_nodes.clear();
        if crate::xcheck::on() {
            let clean = self.dirty_nodes.is_empty()
                && !self.dirty.iter().any(|&d| d)
                && !self.dirty_tiles.iter().any(|&d| d);
            let (t, v) = (self.track.clone(), self.via.clone());
            let near: Vec<Option<Vec<bool>>> = self
                .junction
                .iter()
                .map(|j| j.as_ref().map(|j| j.near.clone()))
                .collect();
            self.remap();
            let mut diff = String::new();
            let mut first = |name: String, a: &[u32], b: &[u32]| {
                let bad: Vec<usize> = (0..a.len()).filter(|&n| a[n] != b[n]).collect();
                if let Some(&n) = bad.first() {
                    diff += &format!(" {name}@{n}:{}!={}x{}", a[n], b[n], bad.len());
                }
            };
            for k in 0..t.len() {
                for l in 0..2 {
                    first(format!("track[{k}][{l}]"), &t[k][l], &self.track[k][l]);
                }
                first(format!("via[{k}]"), &v[k], &self.via[k]);
            }
            for (i, (mine, full)) in near.iter().zip(&self.junction).enumerate() {
                if let (Some(a), Some(b)) = (mine, full) {
                    let bad = (0..a.len()).filter(|&n| a[n] != b.near[n]).count();
                    if bad > 0 {
                        diff += &format!(" near[{}]x{bad}", self.nets[i]);
                    }
                }
            }
            if !clean {
                diff += " dirty-not-clear";
            }
            crate::xcheck::checked(&diff);
            self.track = t;
            self.via = v;
            for (j, n) in self.junction.iter_mut().zip(near) {
                if let (Some(j), Some(n)) = (j, n) {
                    j.near = n;
                }
            }
        }
'''


def edit(path, old, new, count=1):
    s = path.read_text()
    n = s.count(old)
    if n != count:
        sys.exit(f"{path}: anchor found {n} times, wanted {count}: {old!r}")
    path.write_text(s.replace(old, new))


counts = src / "counts.rs"
if "pub fn tag()" not in counts.read_text():
    s = counts.read_text()
    s += "pub fn tag() -> String {\n    TAG.with(|t| t.borrow().clone())\n}\n"
    s = s.replace("    RIP.with(|c| c.set(0));\n}\n",
                  "    RIP.with(|c| c.set(0));\n    crate::xcheck::begin();\n}\n", 1)
    counts.write_text(s)
(src / "xcheck.rs").write_text(XCHECK)
edit(src / "lib.rs", "pub mod flow;\n", "pub mod flow;\npub mod xcheck;\n")
route = src / "route.rs"
edit(route, "    fn unlay(&mut self, net: usize) {\n",
     "    fn unlay(&mut self, net: usize) {\n        crate::xcheck::unlaid(&self.nets[net]);\n")
edit(route, "        self.unlay(net);\n        self.refresh();\n",
     "        self.unlay(net);\n        crate::xcheck::kind(2);\n        self.refresh();\n")
edit(route, "\n                r.refresh();\n",
     "\n                crate::xcheck::kind(1);\n                r.refresh();\n")
edit(route, "        self.dirty_nodes.clear();\n    }\n", CHECK + "    }\n")

if mutant == "edge-short":
    edit(route, ".grow(self.rule(net).width_nm / 2 + reach.max().unwrap_or(0))",
         ".grow(self.rule(net).width_nm / 2 + reach.max().unwrap_or(0) - PITCH_NM)")
elif mutant == "via-reach":
    edit(route,
         "            (own.via_nm / 2 + self.board.track_reach(r).max(self.board.via_reach(r)))\n"
         "                .max(hole_reach(own, r))\n",
         "            hole_reach(own, r)\n")
elif mutant == "near-kept":
    edit(route,
         "        self.vias.retain(|_, n| *n != net);\n        if let Some(j) = &mut self.junction[net] {\n"
         "            j.near.clone_from(&j.fixed);\n        }\n",
         "        self.vias.retain(|_, n| *n != net);\n")
elif mutant == "no-refresh":
    edit(route, "\n                crate::xcheck::kind(1);\n                r.refresh();\n", "\n")
elif mutant is not None:
    sys.exit(f"unknown mutant {mutant}")
print("xcheck applied to", tree, "mutant", mutant)
