"""AET-WO-4414 (1) proto, env-gated: R1 one remap per rip-up event; R1b clone_from."""
import pathlib, sys
p = pathlib.Path(sys.argv[1]) / "crates/aethelgard-eda/src/route.rs"
s = p.read_text()
E = [
('''                r.rip(net);
                r.release(net, true);
                queue.retain(|q| !by.contains(q));
                for &b in by.iter().rev() {
                    r.rip(b);
                    queue.push_front(b);
                }''',
'''                if crate::prof::batch() {
                    r.unlay(net);
                    r.release(net, true);
                    queue.retain(|q| !by.contains(q));
                    for &b in by.iter().rev() {
                        r.unlay(b);
                        queue.push_front(b);
                    }
                    r.remap();
                } else {
                r.rip(net);
                r.release(net, true);
                queue.retain(|q| !by.contains(q));
                for &b in by.iter().rev() {
                    r.rip(b);
                    queue.push_front(b);
                }
                }'''),
('''        for &b in by.iter().chain(&[g]) {
            r.rip(b);
            queue.push_back(b);
        }''',
'''        if crate::prof::batch() {
            for &b in by.iter().chain(&[g]) {
                r.unlay(b);
                queue.push_back(b);
            }
            r.remap();
        } else {
        for &b in by.iter().chain(&[g]) {
            r.rip(b);
            queue.push_back(b);
        }
        }'''),
('''        self.release(net, false);
        self.remap();
    }''',
'''        self.release(net, false);
        self.remap();
    }

    /// [`Router::rip`] without the remap (proto R1).
    fn unlay(&mut self, net: usize) {
        self.edges[net] = Default::default();
        self.vias.retain(|_, n| *n != net);
        self.release(net, false);
    }'''),
('''        self.track = self.hard_track.clone();
        self.via = self.hard_via.clone();
        for j in self.junction.iter_mut().flatten() {
            j.near.clone_from(&j.fixed);
        }''',
'''        let span = crate::prof::Span::new(12);
        if crate::prof::clone_from() {
            self.track.clone_from(&self.hard_track);
            self.via.clone_from(&self.hard_via);
        } else {
        self.track = self.hard_track.clone();
        self.via = self.hard_via.clone();
        }
        for j in self.junction.iter_mut().flatten() {
            j.near.clone_from(&j.fixed);
        }
        drop(span);
        let _span2 = crate::prof::Span::new(13);'''),
]
for old, new in E:
    assert s.count(old) == 1, old[:50]
    s = s.replace(old, new)
p.write_text(s)
print("proto applied")
