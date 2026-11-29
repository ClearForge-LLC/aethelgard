"""Second layer of AET-WO-4414 (1) instrumentation: function spans in route.rs."""
import pathlib, sys
p = pathlib.Path(sys.argv[1]) / "crates/aethelgard-eda/src/route.rs"
lines = p.read_text().split("\n")
SIGS = [("    fn search(", 0), ("    fn connect(", 1), ("    fn unhop(", 2), ("    fn blockers(", 3),
        ("    fn commit(", 4), ("    fn rip(", 5), ("    fn remap(", 6), ("    fn release(", 7),
        ("    fn add(&mut self, grid: &Grid", 8), ("    fn pick(&self)", 8),
        ("    fn route_ground(", 9), ("    fn prune(", 10), ("    fn zone_blockers(", 11)]
out = list(lines)
inserts = []
for sig, k in SIGS:
    idx = [i for i, l in enumerate(lines) if l.startswith(sig)]
    if len(idx) != 1:
        sys.exit(f"{sig}: {len(idx)} matches")
    j = idx[0]
    while not lines[j].endswith("{"):
        j += 1
    inserts.append((j, k))
for j, k in sorted(inserts, reverse=True):
    out.insert(j + 1, f"        let _span = crate::prof::Span::new({k});")
s = "\n".join(out)
old = '''    crate::prof::line(&ptag, "S8_zone_loop",'''
new = '''    crate::prof::line(&ptag, "S7_fns", std::time::Instant::now(), &crate::prof::take_acc());
    crate::prof::line(&ptag, "S8_zone_loop",'''
assert s.count(old) == 1
s = s.replace(old, new)
old = '''    let ptag = crate::prof::tag(rung);'''
assert s.count(old) == 1
s = s.replace(old, old + "\n    crate::prof::take_acc();")
p.write_text(s)
print("spans applied")
