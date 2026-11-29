#!/usr/bin/env python3
"""apply-counts.py <tree>: per-router work and rip-up counts, for the hash list.

Spike only (AET-WO-4414 (2), the Q4 ruling: per-rung router work and rip-up
counts identical before and after, on every board). Inert unless
AET4414_COUNTS names a file. Each Router logs one line when dropped:
the rung it routed (Debug), its work, and the rip-ups route_measured counted
for it. It anchors on lines this WO does not change, so it applies to the
tree before and after alike; each anchor must occur exactly as counted.
"""
import pathlib
import sys

tree = pathlib.Path(sys.argv[1])
src = tree / "crates/aethelgard-eda/src"

COUNTS = '''//! AET-WO-4414 spike only: per-router work and rip-up counts. Never on the branch.
use std::cell::{Cell, RefCell};
use std::io::Write;
thread_local! {
    static TAG: RefCell<String> = const { RefCell::new(String::new()) };
    static RIP: Cell<usize> = const { Cell::new(0) };
}
pub fn begin(tag: String) {
    TAG.with(|t| *t.borrow_mut() = tag);
    RIP.with(|c| c.set(0));
}
pub fn rip(n: usize) {
    RIP.with(|c| c.set(c.get() + n));
}
pub fn done(work: u64) {
    let Ok(path) = std::env::var("AET4414_COUNTS") else {
        return;
    };
    let tag = TAG.with(|t| t.borrow().clone());
    let rips = RIP.with(|c| c.replace(0));
    let line = format!("{tag}\\twork={work}\\tripups={rips}\\n");
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    f.write_all(line.as_bytes()).unwrap();
}
'''


def edit(path, old, new, count):
    s = path.read_text()
    n = s.count(old)
    if n != count:
        sys.exit(f"{path}: anchor found {n} times, wanted {count}: {old!r}")
    path.write_text(s.replace(old, new))


(src / "counts.rs").write_text(COUNTS)
edit(src / "lib.rs", "pub mod flow;\n", "pub mod counts;\npub mod flow;\n", 1)
route = src / "route.rs"
edit(route,
     "pub fn route_measured(board: &Board, rung: Rung, limit: u64) -> Result<(Routed, u64), Unroutable> {\n",
     "pub fn route_measured(board: &Board, rung: Rung, limit: u64) -> Result<(Routed, u64), Unroutable> {\n"
     "    crate::counts::begin(format!(\"{rung:?}\"));\n", 1)
# the zone loop's (8 spaces), then the net queue's (16): the newline keeps
# the first from matching inside the second
edit(route, "\n        ripups += by.len();\n",
     "\n        ripups += by.len();\n        crate::counts::rip(by.len());\n", 1)
edit(route, "\n                ripups += by.len();\n",
     "\n                ripups += by.len();\n                crate::counts::rip(by.len());\n", 1)
s = route.read_text()
s += "\nimpl Drop for Router<'_> {\n    fn drop(&mut self) {\n        crate::counts::done(self.work);\n    }\n}\n"
route.write_text(s)
print("counts applied to", tree)
