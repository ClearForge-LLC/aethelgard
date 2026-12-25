//! The router's search: the `Router`, its search, rip-up and commit, the escapes for pads the grid cannot reach, and coupled pairs' laying (split from `route.rs`, roadmap §6; `AET-WO-1325`).

use super::*;

pub(super) struct Router<'a> {
    board: &'a Board,
    pub(super) grid: Grid,
    /// The distinct rules nets are laid by, the board's own first, and each
    /// net's index into them. A board that declares no class has one.
    kinds: Vec<Rule>,
    kind: Vec<usize>,
    /// Per rule and layer, who may centre a track laid by that rule at each
    /// node, by pads, pad fields and the edge alone.
    hard_track: Vec<[Vec<u32>; 2]>,
    hard_via: Vec<Vec<u32>>,
    /// The same with every routed net's copper.
    track: Vec<[Vec<u32>; 2]>,
    pub(super) via: Vec<Vec<u32>>,
    /// The nodes copper taken up since the maps were last rebuilt claimed
    /// ([`Router::unlay`]): by node, as a list, and by tile of
    /// `1 << TILE` nodes square (`AET-WO-4414`).
    dirty: Vec<bool>,
    dirty_nodes: Vec<usize>,
    dirty_tiles: Vec<bool>,
    nets: Vec<String>,
    /// Per net, per layer, unit edges `(a, b)` with `a < b`.
    pub(super) edges: Vec<[BTreeSet<(usize, usize)>; 2]>,
    /// Via nodes and their net.
    pub(super) vias: BTreeMap<usize, usize>,
    /// The extra cost of a F.Cu node in a pending escape corridor, each
    /// net's share of it, and whether that share is withdrawn.
    pending: Vec<u32>,
    corridors: Vec<Vec<(usize, u32)>>,
    /// A buck's thermal exits' cost per F.Cu node, and the nets free of it
    /// (`AET-WO-4411` (b)).
    exit: Vec<u32>,
    exit_free: Vec<bool>,
    /// The same for a via, whose copper blocks a corridor from further off.
    pending_via: Vec<u32>,
    via_corridors: Vec<Vec<(usize, u32)>>,
    released: Vec<bool>,
    /// Per layer, the cost a node has gathered by being contested.
    history: [Vec<u32>; 2],
    /// Via nodes a connection may not use: each made a via of its own path
    /// too close to another.
    pub(super) banned: BTreeSet<usize>,
    /// Whether searches may not change layer: a pair's breakouts (§1.3).
    no_vias: bool,
    /// By net: laid with no via (`AET-WO-4240c`, an oscillator net).
    pub(super) via_free: Vec<bool>,
    /// Each net's price for a via (`AET-WO-1314`).
    pub(super) via_cost: Vec<u32>,
    /// Fixed copper on every layer, with its net: through-hole pads and
    /// thermal-array vias. It cuts every other net's fill.
    cuts: Vec<(Option<usize>, Shape)>,
    /// Per net, the fixed copper its fill must reach.
    pub(super) anchors: Vec<Vec<Anchor>>,
    /// Per net, whether its copper is a coupled pair's, which no other net
    /// takes up: a pair is laid first and whole.
    pub(super) fixed: Vec<bool>,
    /// `AET-WO-4415b`: the held fan-outs' edges (layer, a, b) and vias: no
    /// other net takes them up, and `unlay` keeps them.
    held_e: BTreeSet<(usize, usize, usize)>,
    held_v: BTreeSet<usize>,
    /// Each pad's off-grid escape (`AET-WO-1310`), by the pad's box.
    escapes: BTreeMap<BoxKey, Escape>,
    /// `AET-WO-4415c` c2: per net of a necked class, the nodes too near a
    /// listed courtyard for its width ([`in_yard`]), on both layers, as its
    /// reader judges a track on either; `None` for every other net.
    yard: Vec<Option<Vec<bool>>>,
    /// Per net, its bound monitors' tap sides ([`Sense`]), and the fence
    /// one of them keeps while it routes (`AET-WO-4423` A4).
    pub(super) senses: Vec<Vec<Branch>>,
    pub(super) fence: Option<Fence>,
    /// The first run of pads that has no escape, if any: the board is refused.
    pub(super) exhausted: Option<(String, Vec<String>)>,
    /// Per net the supply gate judges, its junction regions
    /// (`AET-WO-1324`); `None` for every other net.
    pub(super) junction: Vec<Option<Junction>>,
    /// The work done so far, and the most this routing may do ([`WORK`]).
    pub(super) work: u64,
    pub(super) limit: u64,
    // The search's scratch, stamped per search.
    stamp: Vec<u16>,
    cost: Vec<u32>,
    prev: Vec<u8>,
    generation: u16,
}

impl<'a> Router<'a> {
    pub(super) fn new(
        board: &'a Board,
        grid: Grid,
        nets: Vec<String>,
        arrays: &[Array],
        pour_step: usize,
    ) -> Router<'a> {
        let n = grid.len();
        let count = nets.len();
        // One set of maps per distinct rule: each is the board's arithmetic
        // at that rule's width and via, so a board with no class is today's.
        let rules: Vec<Rule> = nets.iter().map(|net| board.rule(net)).collect();
        let mut kinds = vec![board.stack.default_rule()];
        for r in &rules {
            if !kinds.contains(r) {
                kinds.push(*r);
            }
        }
        let kind: Vec<usize> = rules
            .iter()
            .map(|r| kinds.iter().position(|k| k == r).unwrap_or(0))
            .collect();
        let mut track: Vec<[Vec<u32>; 2]> = kinds
            .iter()
            .map(|_| [vec![FREE; n], vec![FREE; n]])
            .collect();
        let mut via: Vec<Vec<u32>> = kinds.iter().map(|_| vec![FREE; n]).collect();
        let mut corridors = vec![Vec::new(); count];
        let mut via_corridors = vec![Vec::new(); count];
        let o = board.outline;
        for node in 0..n {
            let (x, y) = grid.at(node);
            let edge = to_edge(o, (x, y));
            for (k, r) in kinds.iter().enumerate() {
                if edge < EDGE_NM + r.width_nm / 2 + EPS_NM {
                    track[k][0][node] = BLOCKED;
                    track[k][1][node] = BLOCKED;
                }
                if edge < EDGE_NM + r.via_nm / 2 + EPS_NM {
                    via[k][node] = BLOCKED;
                }
            }
        }
        let index: BTreeMap<&str, usize> = nets
            .iter()
            .enumerate()
            .map(|(i, n)| (n.as_str(), i))
            .collect();
        let net_of = |pad: &Pad| pad.net.as_deref().and_then(|n| index.get(n).copied());
        let mut cuts = Vec::new();
        let mut anchors = vec![Vec::new(); count];
        // A drilled hole keeps every via's hole the gap away.
        let hole = |via: &mut Vec<Vec<u32>>, at: (i64, i64), drill: i64| {
            let centre = Shape {
                rect: Rect::point(at.0, at.1),
                r: 0,
            };
            for (k, r) in kinds.iter().enumerate() {
                let reach = hole_pitch(drill, r.drill_nm) + EPS_NM;
                claim(&mut via[k], &grid, centre, reach, BLOCKED);
            }
        };
        for array in arrays {
            let net = index.get(array.net.as_str()).copied();
            let who = net.map_or(BLOCKED, owner);
            for &at in &array.at {
                let shape = Shape {
                    rect: Rect::point(at.0, at.1),
                    r: array.via_nm / 2,
                };
                for (k, &r) in kinds.iter().enumerate() {
                    claim(&mut track[k][1], &grid, shape, board.track_reach(r), who);
                    claim(&mut via[k], &grid, shape, board.via_reach(r), who);
                }
                hole(&mut via, at, array.drill_nm);
                cuts.push((net, shape));
                if let Some(n) = net {
                    anchors[n].push(Anchor::Via(at));
                }
            }
        }
        for (pi, part) in board.parts.iter().enumerate() {
            for (i, pad) in part.pads.iter().enumerate() {
                let who = net_of(pad).map_or(BLOCKED, owner);
                let shape = Shape {
                    rect: pad.rect,
                    r: 0,
                };
                let layers = if pad.drill_nm.is_some() { 2 } else { 1 };
                for (k, &r) in kinds.iter().enumerate() {
                    for t in &mut track[k][..layers] {
                        claim(t, &grid, shape, board.track_reach(r), who);
                    }
                    claim(&mut via[k], &grid, shape, board.via_reach(r), who);
                }
                if let Some(d) = pad.drill_nm {
                    hole(&mut via, pad.rect.centre(), d);
                    cuts.push((net_of(pad), shape));
                    if let (Some(n), Ok(Some(join))) = (net_of(pad), join_of(board, part, pad)) {
                        anchors[n].push(Anchor::Pad((pi, i), join));
                    }
                }
            }
            // No via's copper in the courtyard, but in the part's own ring (K1).
            let hole = ring_interior(part);
            if let Some(yard) = part
                .courtyard
                .iter()
                .map(|&(a, b)| span(a, b))
                .reduce(|a, b| a.union(b))
            {
                for (k, r) in kinds.iter().enumerate() {
                    for node in grid.nodes(yard.grow(r.via_nm / 2)) {
                        if in_courtyard(part, hole, grid.at(node), r.via_nm / 2) {
                            via[k][node] = BLOCKED;
                        }
                    }
                }
            }
            // A keepout: no track of any net on its layer, and no via, where
            // the copper would reach into it (`AET-WO-4300d2` D2).
            for k_out in &part.keepouts {
                for (k, r) in kinds.iter().enumerate() {
                    if k_out.tracks {
                        for node in grid.nodes(k_out.rect.grow(r.width_nm / 2 + EPS_NM)) {
                            track[k][k_out.layer.index()][node] = BLOCKED;
                        }
                    }
                    if k_out.vias {
                        for node in grid.nodes(k_out.rect.grow(r.via_nm / 2 + EPS_NM)) {
                            via[k][node] = BLOCKED;
                        }
                    }
                }
            }
            // The pad field: on F.Cu, only inside a pad; no via near it;
            // except in a dense part's own ring interior (K1).
            let Some(field) = field(part) else {
                continue;
            };
            let own = |node: usize| {
                let (x, y) = grid.at(node);
                hole.is_some_and(|h| h.contains(Rect::point(x, y)))
            };
            for node in grid.nodes(field) {
                let (x, y) = grid.at(node);
                if !own(node) && !part.pads.iter().any(|p| p.rect.contains(Rect::point(x, y))) {
                    for t in &mut track {
                        t[0][node] = BLOCKED;
                    }
                }
            }
            for (k, r) in kinds.iter().enumerate() {
                for node in grid.nodes(field.grow(r.via_nm / 2 + board.s())) {
                    if !own(node) {
                        via[k][node] = BLOCKED;
                    }
                }
                // In the ring, a via of any net touches no pad (K1: no via in pad).
                for pad in &part.pads {
                    for node in grid.nodes(pad.rect.grow(r.via_nm / 2)) {
                        if own(node) && touches(pad, grid.at(node), r.via_nm / 2) {
                            via[k][node] = BLOCKED;
                        }
                    }
                }
            }
            for pad in &part.pads {
                if let Some(net) = net_of(pad) {
                    let r = rules[net];
                    let half = board.corridor_half(r);
                    corridors[net].extend(corridor(&grid, field, pad, half, 0));
                    via_corridors[net].extend(corridor(
                        &grid,
                        field,
                        pad,
                        half + r.via_nm / 2,
                        r.via_nm / 2 + board.s(),
                    ));
                }
            }
        }
        // `AET-WO-1325`: a declared envelope's areas, on each layer they name:
        // no track where its copper would reach in, and no via, which is
        // drilled through every layer, near any of them.
        for e in envelope_areas(board.outline, &board.stack) {
            let layer = [Layer::F, Layer::B]
                .into_iter()
                .find(|l| l.name() == e.layer);
            for (k, r) in kinds.iter().enumerate() {
                if let Some(l) = layer {
                    for node in grid.nodes(e.rect.grow(r.width_nm / 2 + EPS_NM)) {
                        track[k][l.index()][node] = BLOCKED;
                    }
                }
                for node in grid.nodes(e.rect.grow(r.via_nm / 2 + EPS_NM)) {
                    via[k][node] = BLOCKED;
                }
            }
        }
        // `AET-WO-4411` (b), ruled 2026-11-25T21:17Z: a buck's junction
        // screen reads the F.Cu pour joined to its thermal pad, which tracks
        // crossing near it cut off, so within [`pour_half_nm`] of the pad's
        // centre a track costs [`EXIT_COST`] a node on F.Cu, at the rung's
        // pour step (none at step 0, today's routing), unless its net is
        // the block's own: every pad of it within [`LOCAL_NM`] of the buck's
        // courtyard (its divider, CVCC, CBOOT, inductor).
        let mut exit = vec![0u32; n];
        let mut exit_free = vec![false; count];
        if let Some(&g) = index.get(aethelgard_ir::GND) {
            exit_free[g] = true;
        }
        // step 0 prices nothing: today's routing
        if let Some(ratio) = pour_step
            .checked_sub(1)
            .and_then(|k| POUR_STEPS.get(k).copied())
        {
            for (reference, number, need_mm2) in &board.stack.exits {
                let Some(part) = board.parts.iter().find(|p| &p.reference == reference) else {
                    continue;
                };
                let (Some(e), Some(yard)) = (
                    part.pads
                        .iter()
                        .find(|p| &p.number == number)
                        .map(|p| p.rect),
                    part.courtyard
                        .iter()
                        .map(|&(a, b)| span(a, b))
                        .reduce(|a, b| a.union(b)),
                ) else {
                    continue;
                };
                let near = yard.grow(LOCAL_NM);
                for (i, name) in nets.iter().enumerate() {
                    let mut pads = board
                        .parts
                        .iter()
                        .flat_map(|q| &q.pads)
                        .filter(|p| p.net.as_deref() == Some(name.as_str()))
                        .peekable();
                    if pads.peek().is_some() && pads.all(|p| near.contains(p.rect)) {
                        exit_free[i] = true;
                    }
                }
                let c = e.centre();
                let half = pour_half_nm(*need_mm2, ratio);
                let pour = Rect {
                    x0: c.0 - half,
                    y0: c.1 - half,
                    x1: c.0 + half,
                    y1: c.1 + half,
                };
                for node in grid.nodes(pour) {
                    exit[node] = EXIT_COST;
                }
            }
        }
        let (escapes, exhausted) =
            lay_escapes(board, &grid, &nets, &kinds, &kind, &mut track, &mut via);
        let yard = nets
            .iter()
            .zip(&rules)
            .map(|(name, r)| {
                let neck = neck_of(&board.stack, name)?;
                let half = r.width_nm / 2;
                let mut near_yard = vec![false; n];
                for part in board
                    .parts
                    .iter()
                    .filter(|p| neck.parts.contains(&p.reference))
                {
                    let Some(b) = part
                        .courtyard
                        .iter()
                        .map(|&(a, b)| span(a, b))
                        .reduce(Rect::union)
                    else {
                        continue;
                    };
                    for node in grid.nodes(b.grow(half + PITCH_NM)) {
                        let p = grid.at(node);
                        near_yard[node] |= in_yard(&part.courtyard, p, p, half);
                    }
                }
                Some(near_yard)
            })
            .collect();
        let mut pending = vec![0; n];
        for list in &corridors {
            for &(node, cost) in list {
                pending[node] += cost;
            }
        }
        let mut pending_via = vec![0; n];
        for list in &via_corridors {
            for &(node, cost) in list {
                pending_via[node] += cost;
            }
        }
        let junction = nets
            .iter()
            .zip(&rules)
            .map(|(name, r)| {
                let rule = board.stack.junction.as_ref()?;
                rule.nets
                    .contains(name)
                    .then(|| Junction::new(board, &grid, arrays, rule, name, r.drill_nm))
            })
            .collect();
        Router {
            board,
            grid,
            kinds,
            kind,
            track: track.clone(),
            via: via.clone(),
            hard_track: track,
            hard_via: via,
            dirty: vec![false; n],
            dirty_nodes: Vec::new(),
            dirty_tiles: vec![false; grid.tiles()],
            edges: vec![Default::default(); count],
            nets,
            vias: BTreeMap::new(),
            pending,
            exit,
            exit_free,
            corridors,
            pending_via,
            via_corridors,
            released: vec![false; count],
            history: [vec![0; n], vec![0; n]],
            banned: BTreeSet::new(),
            no_vias: false,
            via_cost: vec![VIA_COST; count],
            via_free: vec![false; count],
            cuts,
            anchors,
            fixed: vec![false; count],
            held_e: BTreeSet::new(),
            held_v: BTreeSet::new(),
            escapes,
            exhausted,
            yard,
            senses: vec![Vec::new(); count],
            fence: None,
            junction,
            work: 0,
            limit: WORK,
            stamp: vec![0; 2 * n * 5],
            cost: vec![0; 2 * n * 5],
            prev: vec![0; 2 * n * 5],
            generation: 0,
        }
    }

    /// Withdraws (`true`: the net is being routed, so its own corridors cost
    /// it nothing) or restores (`false`: taken up) the net's corridors.
    pub(super) fn release(&mut self, net: usize, on: bool) {
        if std::mem::replace(&mut self.released[net], on) == on {
            return;
        }
        for (list, map) in [
            (&self.corridors[net], &mut self.pending),
            (&self.via_corridors[net], &mut self.pending_via),
        ] {
            for &(node, cost) in list {
                map[node] = if on {
                    map[node] - cost
                } else {
                    map[node] + cost
                };
            }
        }
    }

    /// The rule `net` is laid by.
    pub(super) fn rule(&self, net: usize) -> Rule {
        self.kinds[self.kind[net]]
    }

    /// Whether this routing has done more work than it may.
    pub(super) fn over(&self) -> bool {
        self.work > self.limit
    }

    /// Whether `net` may centre a track at `node` on `layer`: by every
    /// routed net's copper, or (`hard`) by pads, fields, the edge and a
    /// neck's yard alone. Open is hard-open too, so the yard is one fact.
    fn open(&self, layer: Layer, node: usize, net: usize) -> bool {
        opens(self.track[self.kind[net]][layer.index()][node], owner(net))
            && self.hard_open(layer, node, net)
    }

    pub(super) fn hard_open(&self, layer: Layer, node: usize, net: usize) -> bool {
        opens(
            self.hard_track[self.kind[net]][layer.index()][node],
            owner(net),
        ) && !self.yarded(net, node)
            && !self.fenced(net, |f| f.track[layer.index()][node])
    }

    fn fenced(&self, net: usize, at: impl Fn(&Fence) -> bool) -> bool {
        self.fence.as_ref().is_some_and(|f| f.net == net && at(f))
    }

    /// Whether `node` is too near a courtyard `net`'s neck lists.
    fn yarded(&self, net: usize, node: usize) -> bool {
        self.yard[net].as_ref().is_some_and(|y| y[node])
    }

    pub(super) fn via_open(&self, node: usize, net: usize) -> bool {
        ((opens(self.via[self.kind[net]][node], owner(net))
            && !self.junction[net].as_ref().is_some_and(|j| j.near[node]))
            || self.vias.get(&node) == Some(&net))
            && !self.fenced(net, |f| f.via[node])
    }

    pub(super) fn hard_via_open(&self, node: usize, net: usize) -> bool {
        opens(self.hard_via[self.kind[net]][node], owner(net)) && !self.fenced(net, |f| f.via[node])
    }

    /// The first pair of `path`'s own new vias closer than the hole gap,
    /// or, on a net the supply gate judges, whose junction regions meet
    /// (`AET-WO-1324`), as the indices of the first's lower state and the
    /// second's upper one. The map keeps vias apart from those already
    /// laid, not within a path.
    pub(super) fn close_vias(&self, net: usize, path: &[Node]) -> Option<(usize, usize)> {
        let reach = hole_reach(self.rule(net), self.rule(net));
        let meet = self.junction[net].as_ref().map(|j| &j.meet);
        let mut laid: Vec<(usize, (i64, i64))> = Vec::new();
        for (i, w) in path.windows(2).enumerate() {
            let ((la, a), (lb, _)) = (w[0], w[1]);
            if la == lb || self.vias.contains_key(&a) {
                continue;
            }
            let (x, y) = self.grid.at(a);
            if let Some(&(j, _)) = laid.iter().rev().find(|&&(_, (px, py))| {
                gap2(Rect::point(px, py), Rect::point(x, y)) < reach * reach
                    || meet.is_some_and(|m| m.contains(&((x - px) / PITCH_NM, (y - py) / PITCH_NM)))
            }) {
                return Some((j, i + 1));
            }
            laid.push((i, (x, y)));
        }
        None
    }

    /// Two vias of one path closer than the hole gap cannot straddle
    /// foreign copper, which would hold them 1.2 mm apart; so the hop
    /// between them goes on the layer it left, where that layer is open.
    /// A `soft` search's path is judged as that search judged it, on the
    /// hard maps (pads, fields and the edge alone: `1310` D3's U1,
    /// `AET-WO-1323` D2), since its foreign copper only names who is in the
    /// way. Otherwise the second via's node is banned and `None` returned.
    pub(super) fn unhop(&mut self, net: usize, path: &mut Vec<Node>, soft: bool) -> Option<()> {
        while let Some((i, j)) = self.close_vias(net, path) {
            let outer = path[i].0;
            // A via between the two: the second does not return to the
            // layer the first left, so the run between cannot be laid flat
            // (`AET-WO-1324` adversarial A1: flattened, it left a layer
            // change no search had judged, a via laid unchecked).
            if path[j].0 != outer {
                self.banned.insert(path[j].1);
                return None;
            }
            // path[i] and path[j] are the hop's ends on the outer layer;
            // path[i + 1..j] is the hop itself, its ends included.
            let flat: Vec<Node> = path[i + 2..j - 1]
                .iter()
                .map(|&(_, n)| (outer, n))
                .collect();
            let open = |l: Layer, n: usize| {
                if soft {
                    self.hard_open(l, n, net)
                } else {
                    self.open(l, n, net)
                }
            };
            if flat.iter().all(|&(l, n)| open(l, n)) {
                let tail = path.split_off(j);
                path.truncate(i + 1);
                path.extend(flat);
                path.extend(tail);
            } else {
                self.banned.insert(path[j].1);
                return None;
            }
        }
        Some(())
    }

    /// The nodes inside the pad's copper where `net` may end a track, by
    /// pads and the edge alone.
    fn terminals(&self, pad: &Pad, net: usize) -> Vec<usize> {
        // An escaped pad is reached only at its escape's end.
        if let Some(e) = self.escapes.get(&key(pad.rect)).filter(|e| e.net == net) {
            return vec![e.end];
        }
        self.grid
            .nodes(pad.reach())
            .filter(|&n| self.hard_open(Layer::F, n, net))
            .collect()
    }

    /// The same as states, on B.Cu as well for a through-hole pad.
    pub(super) fn ends(&self, pad: &Pad, net: usize) -> Vec<Node> {
        let mut out: Vec<Node> = self
            .terminals(pad, net)
            .into_iter()
            .map(|n| (Layer::F, n))
            .collect();
        if pad.drill_nm.is_some() {
            out.extend(
                self.grid
                    .nodes(pad.reach())
                    .filter(|&n| self.hard_open(Layer::B, n, net))
                    .map(|n| (Layer::B, n)),
            );
        }
        out
    }

    /// The cheapest path from any source to a node `goal` accepts, inside
    /// `window` (grid indices, inclusive), by A* with `h`. A `soft` search
    /// may cross other nets' copper, at a price, to learn which nets are in
    /// the way.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn search(
        &mut self,
        net: usize,
        sources: &[Node],
        goal: &dyn Fn(Layer, usize) -> bool,
        h: &dyn Fn(usize) -> u32,
        b_moves: bool,
        window: (usize, usize, usize, usize),
        soft: bool,
    ) -> Option<Vec<Node>> {
        if self.over() {
            return None;
        }
        // Each source is priced and seeded: a search from a whole tree is
        // work in the tree's size (`AET-WO-1324` (2)).
        self.work += sources.len() as u64;
        if self.over() {
            return None;
        }
        let n = self.grid.len();
        self.generation = self.generation.wrapping_add(1);
        if self.generation == 0 {
            self.stamp.iter_mut().for_each(|s| *s = 0);
            self.generation = 1;
        }
        let g = self.generation;
        // A state is (layer, node, the direction it was entered by; 4 for
        // none). `prev` keeps the predecessor's direction, and 8 if the
        // move was a via.
        let id = |l: Layer, node: usize, d: usize| (l.index() * n + node) * 5 + d;
        let layer_of = |s: usize| if s / 5 >= n { Layer::B } else { Layer::F };
        // The price of a node: free, or (soft) another net's.
        let price = |open: bool, hard: bool| match (open, soft && hard) {
            (true, _) => Some(0),
            (false, true) => Some(SOFT_COST),
            (false, false) => None,
        };
        let mut heap = BinaryHeap::new();
        // A source is priced as a move into it is (F2): a pad's terminal is
        // open by the pads alone, but a track's end there must also keep clear
        // of the copper already laid.
        for &(l, node) in sources {
            let Some(extra) = price(self.open(l, node, net), self.hard_open(l, node, net)) else {
                continue;
            };
            let s = id(l, node, 4);
            if self.stamp[s] != g || extra < self.cost[s] {
                self.stamp[s] = g;
                self.cost[s] = extra;
                self.prev[s] = SOURCE;
                heap.push(Reverse((extra + h(node), s)));
            }
        }
        let (wx0, wy0, wx1, wy1) = window;
        let mut moves: Vec<(usize, usize, u32, u8)> = Vec::with_capacity(5);
        while let Some(Reverse((f, s))) = heap.pop() {
            let (node, d, l) = ((s / 5) % n, s % 5, layer_of(s));
            let c = self.cost[s];
            if f != c + h(node) {
                continue;
            }
            self.work += 1;
            if self.over() {
                return None;
            }
            if goal(l, node) {
                let mut path = vec![(l, node)];
                let (mut at, mut al, mut ad) = (node, l, d);
                loop {
                    let p = self.prev[id(al, at, ad)];
                    if p == SOURCE {
                        break;
                    }
                    if p & 8 != 0 {
                        al = al.other();
                    } else {
                        at = self.grid.step(at, ad ^ 1)?;
                    }
                    ad = usize::from(p & 7);
                    path.push((al, at));
                }
                path.reverse();
                return Some(path);
            }
            moves.clear();
            let from = d as u8;
            if l == Layer::F || b_moves {
                for dir in 0..4 {
                    let Some(m) = self.grid.step(node, dir) else {
                        continue;
                    };
                    let (mx, my) = (m % self.grid.nx, m / self.grid.nx);
                    if mx < wx0 || mx > wx1 || my < wy0 || my > wy1 {
                        continue;
                    }
                    let Some(extra) = price(self.open(l, m, net), self.hard_open(l, m, net)) else {
                        continue;
                    };
                    let step = if l == Layer::F { STEP_F } else { STEP_B };
                    let bend = if d != 4 && d != dir { BEND } else { 0 };
                    // on F.Cu only: priced on both outer layers, F.Cu is the
                    // cheaper again and the pad's ends close (measured)
                    let corridor = if l == Layer::F {
                        self.pending[m] + if self.exit_free[net] { 0 } else { self.exit[m] }
                    } else {
                        0
                    };
                    let seen = self.history[l.index()][m];
                    let tc = c + step + bend + corridor + seen + extra;
                    moves.push((id(l, m, dir), m, tc, from));
                }
            }
            let other = l.other();
            let via_price = price(
                self.via_open(node, net) && self.open(other, node, net),
                self.hard_via_open(node, net),
            );
            if let Some(extra) = via_price
                .filter(|_| !self.no_vias && !self.via_free[net] && !self.banned.contains(&node))
            {
                let tc = c
                    + self.via_cost[net]
                    + self.pending_via[node]
                    + self.history[0][node]
                    + self.history[1][node]
                    + extra;
                moves.push((id(other, node, 4), node, tc, from | 8));
            }
            for &(t, tn, tc, p) in &moves {
                if self.stamp[t] != g || tc < self.cost[t] {
                    self.stamp[t] = g;
                    self.cost[t] = tc;
                    self.prev[t] = p;
                    heap.push(Reverse((tc + h(tn), t)));
                }
            }
        }
        None
    }

    /// The window around `ends`, `margin` pitches wide, or the whole board.
    pub(super) fn window(
        &self,
        ends: &[usize],
        margin: Option<usize>,
    ) -> (usize, usize, usize, usize) {
        let all = (0, 0, self.grid.nx - 1, self.grid.ny - 1);
        let Some(m) = margin else { return all };
        let Some((x0, x1, y0, y1)) = self.grid.span(ends) else {
            return all;
        };
        (
            x0.saturating_sub(m),
            y0.saturating_sub(m),
            (x1 + m).min(all.2),
            (y1 + m).min(all.3),
        )
    }

    /// One connection: searched in growing windows around `ends`; if none is
    /// free, the nets whose copper a soft search had to cross.
    #[allow(clippy::too_many_arguments)]
    fn connect(
        &mut self,
        net: usize,
        sources: &[Node],
        ends: &[usize],
        goal: &dyn Fn(Layer, usize) -> bool,
        h: &dyn Fn(usize) -> u32,
        b_moves: bool,
        what: &str,
    ) -> Result<Vec<Node>, Stuck> {
        // Free paths near the ends first, then who is in the way near them,
        // and only then the whole board.
        let tries = [
            (Some(WINDOWS[0]), false),
            (Some(WINDOWS[1]), false),
            (Some(WINDOWS[1]), true),
            (None, false),
            (None, true),
        ];
        // The fixed pairs whose copper alone stood in a soft path's way
        // (`1308` A4): named if nothing else is found.
        let mut pinned = BTreeSet::new();
        {
            self.banned.clear();
            for (margin, soft) in tries {
                let w = self.window(ends, margin);
                let mut found = self.search(net, sources, goal, h, b_moves, w, soft);
                if self.over() {
                    return Err(Stuck::Work);
                }
                for ban in 0..=BANS {
                    let Some(mut p) = found.take() else { break };
                    if self.unhop(net, &mut p, soft).is_some() {
                        found = Some(p);
                        break;
                    }
                    if ban < BANS {
                        found = self.search(net, sources, goal, h, b_moves, w, soft);
                        if self.over() {
                            return Err(Stuck::Work);
                        }
                    }
                }
                if let Some(p) = found {
                    if !soft {
                        return Ok(p);
                    }
                    let by = self.blockers(net, &p);
                    // Only a pair's fixed copper in the way: a wider free
                    // search may still go round it (or under, by a via).
                    if by.is_empty() && (self.fixed.contains(&true) || self.holds()) {
                        pinned.extend(self.pinned(net, &p));
                        continue;
                    }
                    if by.is_empty() {
                        return Err(Stuck::Unroutable(format!("{what}: no free path")));
                    }
                    return Err(Stuck::By(by));
                }
            }
        }
        if pinned.is_empty() {
            return Err(Stuck::Unroutable(what.to_owned()));
        }
        let pairs: Vec<String> = self
            .board
            .stack
            .pairs
            .iter()
            .filter(|p| {
                p.nets
                    .iter()
                    .any(|n| pinned.iter().any(|&i| &self.nets[i] == n))
            })
            .map(|p| format!("`{}` ({})", p.name, p.nets.join(", ")))
            .collect();
        // held fan-outs (`AET-WO-4415b`) pin as a pair's copper does: named
        // as what they are
        if pairs.is_empty() && self.holds() {
            let mut held: Vec<&str> = pinned.iter().map(|&i| self.nets[i].as_str()).collect();
            held.sort_unstable();
            held.dedup();
            return Err(Stuck::Unroutable(format!(
                "{what}: only held fan-outs of {} stand in the way (a declared fanout_max_um)",
                held.join(", ")
            )));
        }
        Err(Stuck::Unroutable(format!(
            "{what}: only the fixed copper of the pair {} stands in the way",
            pairs.join(" and the pair ")
        )))
    }

    /// The steps of a soft `path` that were not free: each one's node, the
    /// reach of `net`'s copper there, its layers, and its via's rule when
    /// the step changes layer.
    fn contested(&self, net: usize, path: &[Node]) -> Vec<(usize, i64, [bool; 2], Option<Rule>)> {
        let rule = self.rule(net);
        let mut out = Vec::new();
        // The source is a step too (F2): a path may start where it is not free.
        let first = path.first().map(|&(l, n)| ((l, n), (l, n)));
        let steps = first
            .into_iter()
            .chain(path.windows(2).map(|w| (w[0], w[1])));
        for ((la, a), (lb, b)) in steps {
            let (at, reach, layers) = if la == lb {
                if self.open(lb, b, net) {
                    continue;
                }
                (
                    b,
                    self.board.track_reach(rule),
                    [lb == Layer::F, lb == Layer::B],
                )
            } else {
                if self.via_open(a, net) && self.open(lb, a, net) {
                    continue;
                }
                (a, self.board.via_reach(rule), [true, true])
            };
            out.push((at, reach, layers, (la != lb).then_some(rule)));
        }
        out
    }

    /// The nets whose copper stands where a soft `path` went, each step of
    /// it that was not free marked as contested.
    fn blockers(&mut self, net: usize, path: &[Node]) -> BTreeSet<usize> {
        let mut out = BTreeSet::new();
        for (at, reach, layers, hole) in self.contested(net, path) {
            // Every node where a blocker's track would stand in the way
            // costs more from now on: the contested node's shadow.
            let (x, y) = self.grid.at(at);
            let shadow = reach + self.board.w() / 2;
            out.extend(self.contest(Rect::point(x, y), shadow, reach, layers, net, hole));
        }
        out
    }

    /// The fixed nets (a pair's) whose copper stands where a soft `path`
    /// went: read only, so naming them changes no search.
    fn pinned(&self, net: usize, path: &[Node]) -> BTreeSet<usize> {
        let mut out = BTreeSet::new();
        for (at, reach, layers, hole) in self.contested(net, path) {
            let (x, y) = self.grid.at(at);
            out.extend(self.near(Rect::point(x, y), reach, layers, net, hole, true));
        }
        out
    }

    /// Raises the history of every node within `shadow` of `here` on
    /// `layers`, and names the nets ([`Router::near`]) that are not fixed.
    fn contest(
        &mut self,
        here: Rect,
        shadow: i64,
        reach: i64,
        layers: [bool; 2],
        skip: usize,
        hole: Option<Rule>,
    ) -> BTreeSet<usize> {
        for m in self.grid.nodes(here.grow(shadow)) {
            let (mx, my) = self.grid.at(m);
            if gap2(here, Rect::point(mx, my)) < shadow * shadow {
                for l in (0..2).filter(|&l| layers[l]) {
                    self.history[l][m] += HISTORY_COST;
                }
            }
        }
        self.near(here, reach, layers, skip, hole, false)
    }

    /// The nets but `skip`, fixed or not as `fixed` says, whose copper on
    /// `layers` is within `reach` of `here`, or (`hole`) whose via hole is
    /// too near.
    pub(super) fn near(
        &self,
        here: Rect,
        reach: i64,
        layers: [bool; 2],
        skip: usize,
        hole: Option<Rule>,
        fixed: bool,
    ) -> BTreeSet<usize> {
        let mut out = BTreeSet::new();
        for (other, e) in self.edges.iter().enumerate() {
            let r = reach + self.rule(other).width_nm / 2;
            // Held copper (`AET-WO-4415b`) is never taken up: it pins, as a
            // pair's fixed copper does. With none held, today's test.
            let hit = if self.held_e.is_empty() {
                let near = (0..2).filter(|&l| layers[l]).any(|l| {
                    e[l].iter()
                        .any(|&(p, q)| gap2(span(self.grid.at(p), self.grid.at(q)), here) < r * r)
                });
                near && self.fixed[other] == fixed
            } else {
                let (mut free, mut held) = (false, false);
                for l in (0..2).filter(|&l| layers[l]) {
                    for &(p, q) in &e[l] {
                        if gap2(span(self.grid.at(p), self.grid.at(q)), here) < r * r {
                            if self.held_e.contains(&(l, p, q)) {
                                held = true;
                            } else {
                                free = true;
                            }
                        }
                    }
                }
                if fixed {
                    (self.fixed[other] && free) || held
                } else {
                    !self.fixed[other] && free
                }
            };
            if other != skip && hit {
                out.insert(other);
            }
        }
        for (&v, &other) in &self.vias {
            let (vx, vy) = self.grid.at(v);
            let d2 = gap2(Rect::point(vx, vy), here);
            let copper = reach + self.rule(other).via_nm / 2;
            let hole = hole.map_or(0, |h| hole_reach(h, self.rule(other)));
            let held = self.held_v.contains(&v);
            let hit = if fixed {
                self.fixed[other] || held
            } else {
                !self.fixed[other] && !held
            };
            if other != skip && hit && (d2 < copper * copper || d2 < hole * hole) {
                out.insert(other);
            }
        }
        out
    }

    /// Lays `path` down as `net`'s copper.
    pub(super) fn commit(&mut self, net: usize, path: &[Node]) {
        for w in path.windows(2) {
            let ((la, a), (lb, b)) = (w[0], w[1]);
            if a == b && la == lb {
                continue;
            }
            if la == lb {
                self.edges[net][la.index()].insert((a.min(b), a.max(b)));
                self.claim_edge(net, la, a, b, None);
            } else if let std::collections::btree_map::Entry::Vacant(e) = self.vias.entry(a) {
                e.insert(net);
                self.claim_via(net, a, None);
            }
        }
    }

    fn claim_edge(
        &mut self,
        net: usize,
        layer: Layer,
        a: usize,
        b: usize,
        within: Option<&[bool]>,
    ) {
        let shape = Shape {
            rect: span(self.grid.at(a), self.grid.at(b)),
            r: self.rule(net).width_nm / 2,
        };
        let who = owner(net);
        for (k, &r) in self.kinds.iter().enumerate() {
            let (track_reach, via_reach) = (self.board.track_reach(r), self.board.via_reach(r));
            claim_within(
                &mut self.track[k][layer.index()],
                &self.grid,
                shape,
                track_reach,
                who,
                within,
            );
            claim_within(&mut self.via[k], &self.grid, shape, via_reach, who, within);
        }
    }

    /// The box every claim of `net`'s edge `(a, b)` lies in.
    fn edge_box(&self, net: usize, a: usize, b: usize) -> Rect {
        let reach = self
            .kinds
            .iter()
            .map(|&r| self.board.track_reach(r).max(self.board.via_reach(r)));
        span(self.grid.at(a), self.grid.at(b))
            .grow(self.rule(net).width_nm / 2 + reach.max().unwrap_or(0))
    }

    fn claim_via(&mut self, net: usize, node: usize, within: Option<&[bool]>) {
        let (x, y) = self.grid.at(node);
        if let Some(j) = &mut self.junction[net] {
            for &(a, b) in &j.meet {
                if let Some(m) = grid_node(&self.grid, x + a * PITCH_NM, y + b * PITCH_NM) {
                    j.near[m] = true;
                }
            }
        }
        let own = self.rule(net);
        let shape = Shape {
            rect: Rect::point(x, y),
            r: own.via_nm / 2,
        };
        let who = owner(net);
        let centre = Shape {
            rect: Rect::point(x, y),
            r: 0,
        };
        for (k, &r) in self.kinds.iter().enumerate() {
            let (track_reach, via_reach) = (self.board.track_reach(r), self.board.via_reach(r));
            for l in 0..2 {
                claim_within(
                    &mut self.track[k][l],
                    &self.grid,
                    shape,
                    track_reach,
                    who,
                    within,
                );
            }
            claim_within(&mut self.via[k], &self.grid, shape, via_reach, who, within);
            claim_within(
                &mut self.via[k],
                &self.grid,
                centre,
                hole_reach(own, r),
                BLOCKED,
                within,
            );
        }
    }

    /// The box every claim of `net`'s via at `node` lies in.
    fn via_box(&self, net: usize, node: usize) -> Rect {
        let own = self.rule(net);
        let reach = self.kinds.iter().map(|&r| {
            (own.via_nm / 2 + self.board.track_reach(r).max(self.board.via_reach(r)))
                .max(hole_reach(own, r))
        });
        let (x, y) = self.grid.at(node);
        Rect::point(x, y).grow(reach.max().unwrap_or(0))
    }

    /// Takes `net`'s copper up and makes its corridors pending again.
    pub(super) fn rip(&mut self, net: usize) {
        self.unlay(net);
        self.refresh();
    }

    /// [`Router::rip`] without the maps: they are the caller's to rebuild
    /// ([`Router::refresh`]) before anything reads them (`AET-WO-4414`).
    /// Every node the copper claimed is marked dirty, and the net's
    /// junction holds only its fixed nodes again, as it has no via left.
    pub(super) fn unlay(&mut self, net: usize) {
        let edges = std::mem::take(&mut self.edges[net]);
        for set in &edges {
            for &(a, b) in set {
                self.mark(self.edge_box(net, a, b));
            }
        }
        // The held fan-outs stay (`AET-WO-4415b`); `refresh` re-claims them
        // (their boxes were marked above).
        for (l, set) in edges.into_iter().enumerate() {
            self.edges[net][l] = set
                .into_iter()
                .filter(|&(a, b)| self.held_e.contains(&(l, a, b)))
                .collect();
        }
        let vias: Vec<usize> = self
            .vias
            .iter()
            .filter(|&(_, &n)| n == net)
            .map(|(&v, _)| v)
            .collect();
        for v in vias {
            self.mark(self.via_box(net, v));
        }
        self.vias
            .retain(|v, n| *n != net || self.held_v.contains(v));
        if let Some(j) = &mut self.junction[net] {
            j.near.clone_from(&j.fixed);
        }
        self.release(net, false);
    }

    /// Marks every node of the box dirty.
    fn mark(&mut self, r: Rect) {
        let grid = self.grid;
        for n in grid.nodes(r) {
            if !std::mem::replace(&mut self.dirty[n], true) {
                self.dirty_nodes.push(n);
                self.dirty_tiles[grid.tile(n)] = true;
            }
        }
    }

    /// The routed maps again after [`Router::unlay`], rebuilt only at the
    /// dirty nodes, equal to [`Router::remap`]'s (`AET-WO-4414`). A node's
    /// value is its bare value joined with every claim on it, in any order
    /// (`claim` is commutative and idempotent). So a node no taken-up claim
    /// reached keeps its value, and a dirty one is its bare value joined with
    /// every remaining claim whose box meets a dirty tile, clipped to the
    /// dirty nodes.
    pub(super) fn refresh(&mut self) {
        let nodes = std::mem::take(&mut self.dirty_nodes);
        for &n in &nodes {
            for k in 0..self.kinds.len() {
                for l in 0..2 {
                    self.track[k][l][n] = self.hard_track[k][l][n];
                }
                self.via[k][n] = self.hard_via[k][n];
            }
        }
        let dirty = std::mem::take(&mut self.dirty);
        let tiles = std::mem::take(&mut self.dirty_tiles);
        let meets = |r: Rect| self.grid.box_tiles(r).any(|t| tiles[t]);
        let mut edges = Vec::new();
        for (other, layers) in self.edges.iter().enumerate() {
            for l in [Layer::F, Layer::B] {
                for &(a, b) in &layers[l.index()] {
                    if meets(self.edge_box(other, a, b)) {
                        edges.push((other, l, a, b));
                    }
                }
            }
        }
        let vias: Vec<(usize, usize)> = self
            .vias
            .iter()
            .map(|(&n, &v)| (n, v))
            .filter(|&(n, v)| meets(self.via_box(v, n)))
            .collect();
        for (other, l, a, b) in edges {
            self.claim_edge(other, l, a, b, Some(&dirty));
        }
        for (node, other) in vias {
            self.claim_via(other, node, Some(&dirty));
        }
        let (mut dirty, mut tiles) = (dirty, tiles);
        for &n in &nodes {
            dirty[n] = false;
            tiles[self.grid.tile(n)] = false;
        }
        self.dirty = dirty;
        self.dirty_tiles = tiles;
        self.dirty_nodes = nodes;
        self.dirty_nodes.clear();
    }

    /// The routed maps again, from the bare ones and every net's edges and
    /// vias.
    fn remap(&mut self) {
        self.track = self.hard_track.clone();
        self.via = self.hard_via.clone();
        for j in self.junction.iter_mut().flatten() {
            j.near.clone_from(&j.fixed);
        }
        for other in 0..self.edges.len() {
            for l in [Layer::F, Layer::B] {
                let edges: Vec<(usize, usize)> =
                    self.edges[other][l.index()].iter().copied().collect();
                for (a, b) in edges {
                    self.claim_edge(other, l, a, b, None);
                }
            }
        }
        let vias: Vec<(usize, usize)> = self.vias.iter().map(|(&n, &v)| (n, v)).collect();
        for (node, other) in vias {
            self.claim_via(other, node, None);
        }
    }

    /// Takes off every end of `net`'s copper that lies in none of its pads
    /// and is no escape's far end (a node met by one edge, with no via),
    /// until none is left; true if any was. The maps are the caller's to
    /// rebuild ([`Router::remap`]).
    fn prune(&mut self, net: usize) -> bool {
        let reach: Vec<Rect> = self
            .board
            .parts
            .iter()
            .flat_map(|p| &p.pads)
            .filter(|p| p.net.as_deref() == Some(self.nets[net].as_str()))
            .map(|p| p.reach())
            .collect();
        // An escaped pad is joined at its escape's end, off the pad.
        let escaped: BTreeSet<usize> = self
            .escapes
            .values()
            .filter(|e| e.net == net)
            .map(|e| e.end)
            .collect();
        let mut any = false;
        loop {
            let mut cut = false;
            for layer in &mut self.edges[net] {
                let mut degree: BTreeMap<usize, usize> = BTreeMap::new();
                for &(a, b) in layer.iter() {
                    *degree.entry(a).or_default() += 1;
                    *degree.entry(b).or_default() += 1;
                }
                let ends: BTreeSet<usize> = degree
                    .into_iter()
                    .filter(|&(n, d)| {
                        let (x, y) = self.grid.at(n);
                        d == 1
                            && !self.vias.contains_key(&n)
                            && !escaped.contains(&n)
                            && !reach.iter().any(|r| r.contains(Rect::point(x, y)))
                    })
                    .map(|(n, _)| n)
                    .collect();
                if !ends.is_empty() {
                    layer.retain(|(a, b)| !ends.contains(a) && !ends.contains(b));
                    cut = true;
                }
            }
            if !cut {
                return any;
            }
            any = true;
        }
    }

    fn pad(&self, (part, i): PadRef) -> &'a Pad {
        &self.board.parts[part].pads[i]
    }

    fn pad_name(&self, (part, i): PadRef) -> String {
        format!(
            "{} pad {}",
            self.board.parts[part].reference, self.board.parts[part].pads[i].number
        )
    }

    /// `AET-WO-4423` A4: the pads of `net` but its tap branches' own (each
    /// side's monitor pin and bypass pad, [`Sense`]), fenced off them while
    /// the rest of the net routes.
    pub(super) fn fence_off(&mut self, net: usize, pads: &[PadRef]) -> Vec<PadRef> {
        let own: Vec<PadRef> = self.senses[net]
            .iter()
            .flat_map(|b| [b.pin].into_iter().chain(b.with))
            .collect();
        if !own.is_empty() {
            let shapes = self.copper(net, |p| own.contains(&p), false);
            self.fence = Some(self.fence_of(net, &shapes));
        }
        pads.iter().copied().filter(|p| !own.contains(p)).collect()
    }

    /// Lays `net`'s tap branches after the rest of it: each a tree of its
    /// own pads ending in the part's, kept off the net's other copper, which
    /// it then meets only in that pad; with no via when `vias` is false (a
    /// via of a filled net meets its plane).
    pub(super) fn branches(&mut self, net: usize, vias: bool) -> Result<(), Stuck> {
        for b in self.senses[net].clone() {
            let mine: Vec<PadRef> = [b.pin].into_iter().chain(b.with).chain([b.at]).collect();
            let rest = self.copper(net, |p| !mine.contains(&p), true);
            self.fence = Some(self.fence_of(net, &rest));
            let no_vias = self.no_vias;
            self.no_vias |= !vias;
            let done = self.route_net(net, &mine);
            self.no_vias = no_vias;
            done?;
        }
        Ok(())
    }

    /// `net`'s copper as shapes, each on one layer or (`None`) both: the
    /// pads `pad` keeps with their escapes, and, when `laid`, its edges and
    /// vias.
    fn copper(
        &self,
        net: usize,
        pad: impl Fn(PadRef) -> bool,
        laid: bool,
    ) -> Vec<(Shape, Option<Layer>)> {
        let rule = self.rule(net);
        let mut out = Vec::new();
        for (k, part) in self.board.parts.iter().enumerate() {
            for (i, q) in part.pads.iter().enumerate() {
                if q.net.as_deref() != Some(self.nets[net].as_str()) || !pad((k, i)) {
                    continue;
                }
                out.push((
                    copper(q),
                    if q.drill_nm.is_some() {
                        None
                    } else {
                        Some(Layer::F)
                    },
                ));
                if let Some(e) = self.escapes.get(&key(q.rect)).filter(|e| e.net == net) {
                    out.extend(legs(e).map(|s| (s, Some(Layer::F))));
                }
            }
        }
        if !laid {
            return out;
        }
        for (l, layer) in [Layer::F, Layer::B].into_iter().enumerate() {
            for &(a, b) in &self.edges[net][l] {
                let rect = span(self.grid.at(a), self.grid.at(b));
                out.push((
                    Shape {
                        rect,
                        r: rule.width_nm / 2,
                    },
                    Some(layer),
                ));
            }
        }
        for (&v, _) in self.vias.iter().filter(|&(_, &n)| n == net) {
            let (x, y) = self.grid.at(v);
            out.push((
                Shape {
                    rect: Rect::point(x, y),
                    r: rule.via_nm / 2,
                },
                None,
            ));
        }
        out
    }

    /// The nodes where a track or via of `net` would come within the board's
    /// clearance of `shapes`.
    pub(super) fn fence_of(&self, net: usize, shapes: &[(Shape, Option<Layer>)]) -> Fence {
        let rule = self.rule(net);
        let n = self.grid.len();
        let mut f = Fence {
            net,
            track: [vec![false; n], vec![false; n]],
            via: vec![false; n],
        };
        let mark = |map: &mut Vec<bool>, s: Shape, reach: i64| {
            let r = s.r + reach;
            for m in self.grid.nodes(s.rect.grow(r)) {
                let (x, y) = self.grid.at(m);
                map[m] |= gap2(s.rect, Rect::point(x, y)) < r * r;
            }
        };
        // `AET-WO-4423` F33 (ruled 2026-12-17T02:05Z): the board's clearance
        // to its own net, as to another's, so no etch closes the gap and
        // joins the branch upstream of the part's pad.
        let c = self.board.stack.clearance_nm;
        for &(s, on) in shapes {
            for (l, map) in f.track.iter_mut().enumerate() {
                if on.is_none_or(|o| o.index() == l) {
                    mark(map, s, rule.width_nm / 2 + c);
                }
            }
            mark(&mut f.via, s, rule.via_nm / 2 + c);
        }
        f
    }

    /// A signal net: a tree grown from its first pad.
    pub(super) fn route_net(&mut self, net: usize, pads: &[PadRef]) -> Result<(), Stuck> {
        let first = pads[0];
        let start = self.ends(self.pad(first), net);
        if start.is_empty() {
            return Err(Stuck::Unroutable(format!(
                "{} has no node clear to start a track",
                self.pad_name(first)
            )));
        }
        let mut tree: BTreeSet<Node> = start.into_iter().collect();
        let mut remaining: Vec<PadRef> = pads[1..].to_vec();
        // Each remaining pad's nearest tree node, kept as the tree grows
        // ([`Nearest`]); its work counts (`AET-WO-1324` (2)).
        let mut nearest = Nearest::new(
            remaining
                .iter()
                .map(|&p| self.pad(p).rect.centre())
                .collect(),
        );
        let first: Vec<usize> = tree.iter().map(|&(_, n)| n).collect();
        self.work += nearest.add(&self.grid, &first);
        while !remaining.is_empty() {
            // The pad nearest the tree, then the first in order.
            let nx = self.grid.nx as i64;
            let (picked, work) = nearest.pick();
            self.work += work;
            if self.over() {
                return Err(Stuck::Work);
            }
            let (k, from) = picked.ok_or_else(|| Stuck::Unroutable("no pad left".into()))?;
            nearest.remove(k);
            let target = remaining.remove(k);
            let name = self.pad_name(target);
            let states = self.ends(self.pad(target), net);
            if states.is_empty() {
                return Err(Stuck::Unroutable(format!(
                    "{name} has no node clear to end a track"
                )));
            }
            let set: BTreeSet<Node> = states.iter().copied().collect();
            let ends: Vec<usize> = states.iter().map(|&(_, n)| n).collect();
            let bx = self.grid.span(&ends).unwrap_or_default();
            let bx = (bx.0 as i64, bx.1 as i64, bx.2 as i64, bx.3 as i64);
            let h = move |node: usize| {
                let (x, y) = ((node as i64) % nx, (node as i64) / nx);
                let dx = (bx.0 - x).max(x - bx.1).max(0);
                let dy = (bx.2 - y).max(y - bx.3).max(0);
                u32::try_from(dx + dy).unwrap_or(u32::MAX / 4) * STEP_F
            };
            let goal = |l: Layer, n: usize| set.contains(&(l, n));
            let sources: Vec<Node> = tree.iter().copied().collect();
            let mut window_ends = ends.clone();
            window_ends.push(from);
            let what = format!("cannot reach {name}");
            let path = self.connect(net, &sources, &window_ends, &goal, &h, true, &what)?;
            self.commit(net, &path);
            let mut grown = Vec::new();
            let mut grow = |node: Node| {
                if tree.insert(node) {
                    grown.push(node.1);
                }
            };
            for &node in &path {
                grow(node);
            }
            for &(_, n) in &path {
                if self.vias.get(&n) == Some(&net) {
                    grow((Layer::F, n));
                    grow((Layer::B, n));
                }
            }
            for node in states {
                grow(node);
            }
            self.work += nearest.add(&self.grid, &grown);
            if self.over() {
                return Err(Stuck::Work);
            }
        }
        Ok(())
    }

    /// `net`'s main zone on the copper laid so far: where its via joins
    /// its fill or plane.
    pub(super) fn main_zone(&mut self, net: usize) -> Vec<bool> {
        let core = self.zone_core(net);
        let all: Vec<usize> = (0..core.len()).collect();
        let labels = components(&self.grid, &core, &all, &mut self.work);
        let main = main_label(&labels);
        labels.iter().map(|l| l.is_some() && *l == main).collect()
    }

    /// `AET-WO-4415b`: one covered pad's fan-out, by F.Cu on the copper laid
    /// so far, to a via of its own net in `zone`, its main zone: the path
    /// and its F.Cu length, nm, or `None`. `deep` keeps the via at least
    /// [`SECOND_ROW_NM`] from the pad's centre.
    pub(super) fn fan_one(
        &mut self,
        net: usize,
        p: PadRef,
        deep: bool,
        zone: &[bool],
    ) -> Option<(Vec<Node>, i64)> {
        let ends = self.terminals(self.pad(p), net);
        if ends.is_empty() {
            return None;
        }
        let r = &self.pad(p).rect;
        let (cx, cy) = ((r.x0 + r.x1) / 2, (r.y0 + r.y1) / 2);
        let grid = self.grid;
        let goal = |l: Layer, n: usize| {
            l == Layer::B
                && zone[n]
                && (!deep || {
                    let (x, y) = grid.at(n);
                    ((x - cx) as f64).hypot((y - cy) as f64) >= SECOND_ROW_NM as f64
                })
        };
        let sources: Vec<Node> = ends.iter().map(|&n| (Layer::F, n)).collect();
        let path = self
            .connect(net, &sources, &ends, &goal, &|_| 0, false, "a held fan-out")
            .ok()?;
        let len = path
            .windows(2)
            .filter(|w| w[0].0 == w[1].0 && w[0].0 == Layer::F)
            .map(|w| {
                let (a, b) = (self.grid.at(w[0].1), self.grid.at(w[1].1));
                (((a.0 - b.0) as f64).hypot((a.1 - b.1) as f64)) as i64
            })
            .sum();
        Some((path, len))
    }

    /// Takes a committed path that is not held up again (the search's).
    pub(super) fn take_up(&mut self, net: usize, path: &[Node]) {
        for w in path.windows(2) {
            let ((la, a), (lb, b)) = (w[0], w[1]);
            if a == b && la == lb {
                continue;
            }
            let e = (a.min(b), a.max(b));
            if la == lb {
                if !self.held_e.contains(&(la.index(), e.0, e.1))
                    && self.edges[net][la.index()].remove(&e)
                {
                    self.mark(self.edge_box(net, a, b));
                }
            } else if self.vias.get(&a) == Some(&net) && !self.held_v.contains(&a) {
                self.mark(self.via_box(net, a));
                self.vias.remove(&a);
            }
        }
        if let Some(j) = &mut self.junction[net] {
            j.near.clone_from(&j.fixed);
        }
        self.refresh();
        let vias: Vec<usize> = self
            .vias
            .iter()
            .filter(|&(_, &n)| n == net)
            .map(|(&v, _)| v)
            .collect();
        for v in vias {
            self.claim_via(net, v, None);
        }
    }

    /// Holds a committed path: no other net takes it up, and `unlay` lays
    /// it again.
    pub(super) fn hold(&mut self, path: &[Node]) {
        for w in path.windows(2) {
            let ((la, a), (lb, b)) = (w[0], w[1]);
            if a == b && la == lb {
                continue;
            }
            if la == lb {
                self.held_e.insert((la.index(), a.min(b), a.max(b)));
            } else {
                self.held_v.insert(a);
            }
        }
    }

    /// Whether any copper is held: with none, every check is today's.
    pub(super) fn holds(&self) -> bool {
        !self.held_e.is_empty() || !self.held_v.is_empty()
    }

    /// Lays `order`'s fan-outs, each held: (net, pad, deep). A pad that
    /// finds no path is left to the net's own routing, and the emit's
    /// judge names it.
    pub(super) fn lay(&mut self, order: &[(usize, PadRef, bool)]) {
        for &(net, p, deep) in order {
            let zone = self.main_zone(net);
            if let Some((path, _)) = self.fan_one(net, p, deep, &zone) {
                self.commit(net, &path);
                self.hold(&path);
            }
        }
    }

    /// The via sites of `covered`'s fan-outs, assigned over each run of
    /// neighbouring covered pads ([`runs`]): of every laying order and every
    /// choice of each pad's row ([`SECOND_ROW_NM`]), the one whose longest
    /// fan-out is the shortest, then whose total is; each run is laid and
    /// held before the next is searched. Each trial reads its nets' zones as
    /// they stand before the run: a trial's own vias are holes too small to
    /// split a fill, and none of them is a site (`connect` keeps a via clear
    /// of them); the chosen run is laid on fresh ones. Each trial, and the
    /// laying of the chosen one, starts from the history the run began with
    /// (a blocked trial raises it, [`Router::blockers`]), so no trial biases
    /// another and the laying is the trial chosen. The laying order, (net,
    /// pad, deep).
    pub(super) fn assign(&mut self, covered: &[(usize, PadRef)]) -> Vec<(usize, PadRef, bool)> {
        let mut order = Vec::new();
        for run in runs(self.board, covered) {
            let n = run.len();
            let mut zones: BTreeMap<usize, Vec<bool>> = BTreeMap::new();
            for &(net, _) in &run {
                if let std::collections::btree_map::Entry::Vacant(e) = zones.entry(net) {
                    e.insert(self.main_zone(net));
                }
            }
            let mut best: Option<((i64, i64), Vec<usize>, u32)> = None;
            let history = self.history.clone();
            for perm in orders(n) {
                for mask in 0..(1u32 << n) {
                    self.history.clone_from(&history);
                    let mut laid = Vec::new();
                    let mut lens = Vec::new();
                    for (j, &ix) in perm.iter().enumerate() {
                        let (net, p) = run[ix];
                        match self.fan_one(net, p, mask >> j & 1 == 1, &zones[&net]) {
                            Some((path, len)) => {
                                self.commit(net, &path);
                                laid.push((net, path));
                                lens.push(len);
                            }
                            None => lens.push(i64::MAX / 4),
                        }
                    }
                    for (net, path) in laid.iter().rev() {
                        self.take_up(*net, path);
                    }
                    let score = (
                        lens.iter().copied().max().unwrap_or(0),
                        lens.iter().sum::<i64>(),
                    );
                    if best.as_ref().is_none_or(|b| score < b.0) {
                        best = Some((score, perm.clone(), mask));
                    }
                }
            }
            self.history = history;
            let (_, perm, mask) = best.unwrap_or_default();
            let chosen: Vec<(usize, PadRef, bool)> = perm
                .iter()
                .enumerate()
                .map(|(j, &ix)| (run[ix].0, run[ix].1, mask >> j & 1 == 1))
                .collect();
            self.lay(&chosen);
            order.extend(chosen);
        }
        order
    }

    /// Ground, and at 4 layers each plane net: each pad joined by F.Cu to a
    /// via, or to the net's copper that has one; the zone or plane joins the
    /// vias.
    pub(super) fn route_ground(&mut self, net: usize, pads: &[PadRef]) -> Result<(), Stuck> {
        // A via stands only in the largest piece of the zone as the B.Cu
        // copper already laid leaves it.
        let zone = self.main_zone(net);
        if self.over() {
            return Err(Stuck::Work);
        }
        let mut joined: BTreeSet<usize> = BTreeSet::new();
        // a net holding fan-outs (`AET-WO-4415b`) starts from its laid copper
        if self.held_v.iter().any(|v| self.vias.get(v) == Some(&net)) {
            for &(a, b) in &self.edges[net][Layer::F.index()] {
                joined.insert(a);
                joined.insert(b);
            }
            for (&v, &n) in &self.vias {
                if n == net {
                    joined.insert(v);
                }
            }
        }
        for &p in pads {
            let name = self.pad_name(p);
            // The fill reaches a through-hole pad itself, by its declared
            // join, and a pad over a thermal array through the array's vias
            // (`AET-WO-1309`): neither needs a track to a via.
            let part = &self.board.parts[p.0];
            join_of(self.board, part, self.pad(p)).map_err(Stuck::Unroutable)?;
            if self.pad(p).drill_nm.is_some()
                || self
                    .board
                    .stack
                    .thermal
                    .iter()
                    .any(|t| t.reference == part.reference && t.pad == self.pad(p).number)
            {
                continue;
            }
            let ends = self.terminals(self.pad(p), net);
            if ends.is_empty() {
                return Err(Stuck::Unroutable(format!(
                    "{name} has no node clear to start a track"
                )));
            }
            if ends.iter().any(|n| joined.contains(n)) {
                joined.extend(ends);
                continue;
            }
            let own: BTreeSet<usize> = ends.iter().copied().collect();
            let goal = |l: Layer, n: usize| {
                (l == Layer::B && zone[n]) || (joined.contains(&n) && !own.contains(&n))
            };
            let sources: Vec<Node> = ends.iter().map(|&n| (Layer::F, n)).collect();
            let what = format!("cannot take {name} to a via");
            let path = self.connect(net, &sources, &ends, &goal, &|_| 0, false, &what)?;
            self.commit(net, &path);
            joined.extend(path.iter().filter(|(l, _)| *l == Layer::F).map(|&(_, n)| n));
            joined.extend(ends);
        }
        Ok(())
    }

    /// `None` when the zone's (or plane's) fill is one piece holding every via
    /// of `ground`, the stitched net; otherwise the nets whose copper fences
    /// it apart. Every node on such a fence costs B.Cu searches more from now
    /// on.
    pub(super) fn zone_blockers(
        &mut self,
        ground: usize,
    ) -> Result<Option<BTreeSet<usize>>, String> {
        let core = self.zone_core(ground);
        let mut seeds: Vec<usize> = self
            .vias
            .iter()
            .filter(|&(_, &net)| net == ground)
            .map(|(&n, _)| n)
            .collect();
        seeds.extend(self.anchor_seeds(ground, &core)?);
        let labels = components(&self.grid, &core, &seeds, &mut self.work);
        // The piece holding the most ground vias, then the first, is the zone.
        let main = main_label(&labels);
        if labels.iter().all(|l| l.is_some() && *l == main) {
            return Ok(None);
        }
        let mut fence = BTreeSet::new();
        let mut seen = vec![false; self.grid.len()];
        for (k, &seed) in seeds.iter().enumerate() {
            if labels[k].is_some() && labels[k] == main {
                continue;
            }
            // Flood the island; its rim is the fence.
            let mut stack = vec![seed];
            while let Some(n) = stack.pop() {
                self.work += 1;
                if std::mem::replace(&mut seen[n], true) {
                    continue;
                }
                for d in 0..4 {
                    if let Some(m) = self.grid.step(n, d) {
                        if core[m] && core[n] {
                            stack.push(m);
                        } else {
                            fence.insert(m);
                        }
                    }
                }
            }
        }
        let reach = self.board.s() + MIN_THICKNESS_NM / 2 + EPS_NM + PITCH_NM;
        let shadow = self.board.s() + MIN_THICKNESS_NM / 2 + self.board.w() / 2;
        let mut out = BTreeSet::new();
        for &n in &fence {
            let (x, y) = self.grid.at(n);
            let here = Rect::point(x, y);
            out.extend(self.contest(here, shadow, reach, [false, true], ground, None));
        }
        Ok(Some(out))
    }

    /// The nodes the stitched net's fill is sure to cover: at least the
    /// clearance and half the zone's minimum width from foreign copper on its
    /// layer and from the edge clearance. At 2 layers that is the B.Cu zone,
    /// cut by foreign B.Cu tracks and vias; at 4 it is the net's plane, which
    /// carries no track, so only foreign through vias cut it.
    fn zone_core(&self, ground: usize) -> Vec<bool> {
        let (stack, net, o) = (&self.board.stack, &self.nets[ground], self.board.outline);
        let planes = stack.has_planes();
        // its fill's region on its plane (`AET-WO-4415` g1): a split ground's
        // vias land only inside its own
        let region = stack
            .plane_of(net)
            .map_or_else(|| vec![o], |l| stack.region(net, l, o));
        zone_core(
            &self.grid,
            &region,
            self.board.s(),
            self.edges
                .iter()
                .enumerate()
                .filter(|&(net, _)| net != ground && !planes)
                .flat_map(|(net, e)| {
                    e[1].iter().map(move |&(a, b)| Shape {
                        rect: span(self.grid.at(a), self.grid.at(b)),
                        r: self.rule(net).width_nm / 2,
                    })
                }),
            self.vias
                .iter()
                .filter(|&(_, &net)| net != ground)
                .map(|(&n, &net)| {
                    let (x, y) = self.grid.at(n);
                    Shape {
                        rect: Rect::point(x, y),
                        r: self.rule(net).via_nm / 2,
                    }
                })
                .chain(
                    self.cuts
                        .iter()
                        .filter(|(n, _)| *n != Some(ground))
                        .map(|&(_, s)| s),
                ),
        )
    }

    /// The nodes where `net`'s fixed copper meets its fill's sure copper
    /// `core`, or the first piece that meets it nowhere.
    fn anchor_seeds(&self, net: usize, core: &[bool]) -> Result<Vec<usize>, String> {
        self.anchors[net]
            .iter()
            .map(|a| match *a {
                Anchor::Via(at) => nearest(&self.grid, at)
                    .ok_or_else(|| format!("a thermal via at {at:?} is off the grid")),
                Anchor::Pad(p, join) => {
                    meets(&self.grid, core, self.pad(p), join).ok_or_else(|| {
                        format!(
                            "{} meets the {} nowhere it is sure to be filled ({join:?})",
                            self.pad_name(p),
                            zone_name(&self.board.stack, &self.nets[net])
                        )
                    })
                }
            })
            .collect()
    }

    /// The copper as segments: each net's unit edges merged into straight
    /// runs, broken at every junction, bend, via and own pad.
    pub(super) fn segments(&self) -> Vec<Segment> {
        let mut out = Vec::new();
        for (net, layers) in self.edges.iter().enumerate() {
            let pads: Vec<Rect> = self
                .board
                .parts
                .iter()
                .flat_map(|p| &p.pads)
                .filter(|p| p.net.as_deref() == Some(self.nets[net].as_str()))
                .map(|p| p.rect)
                .collect();
            for (li, edges) in layers.iter().enumerate() {
                let layer = if li == 0 { Layer::F } else { Layer::B };
                let mut degree: BTreeMap<usize, (u8, u8)> = BTreeMap::new();
                for &(a, b) in edges {
                    let horizontal = b == a + 1;
                    for n in [a, b] {
                        let e = degree.entry(n).or_default();
                        if horizontal {
                            e.0 += 1;
                        } else {
                            e.1 += 1;
                        }
                    }
                }
                let breaks = |n: usize| {
                    let (h, v) = degree.get(&n).copied().unwrap_or_default();
                    let (x, y) = self.grid.at(n);
                    h + v != 2
                        || (h > 0 && v > 0)
                        || self.vias.contains_key(&n)
                        || pads.iter().any(|r| r.contains(Rect::point(x, y)))
                };
                for &(a, b) in edges {
                    let stride = b - a;
                    // A run starts at `a` when no edge of the same direction
                    // ends there, or `a` breaks.
                    if a >= stride && edges.contains(&(a - stride, a)) && !breaks(a) {
                        continue;
                    }
                    let mut end = b;
                    while !breaks(end) && edges.contains(&(end, end + stride)) {
                        end += stride;
                    }
                    out.push(Segment {
                        net: self.nets[net].clone(),
                        layer,
                        start: self.grid.at(a),
                        end: self.grid.at(end),
                        width_nm: self.rule(net).width_nm,
                    });
                }
            }
        }
        // Each escape's own copper, off the grid (`AET-WO-1310`).
        for e in self.escapes.values() {
            for (w, &width_nm) in e.path.windows(2).zip(&e.widths) {
                out.push(Segment {
                    net: self.nets[e.net].clone(),
                    layer: Layer::F,
                    start: w[0],
                    end: w[1],
                    width_nm,
                });
            }
        }
        out.sort();
        out
    }
}

// ---- escapes for pads the grid cannot reach (`AET-WO-1310`) ----

/// A part's pad field: the box around its pads, which no F.Cu track of
/// another part crosses.
pub(super) fn field(part: &Part) -> Option<Rect> {
    part.pads.iter().map(|p| p.rect).reduce(Rect::union)
}

/// A pad's exact copper: its rounded rectangle, the inner box grown by the
/// rounding radius (a circle or an oval included). `check` judges pads by it:
/// by their boxes, the ICM-20948's corner pads read closer than they are.
pub(super) fn copper(pad: &Pad) -> Shape {
    let short = (pad.rect.x1 - pad.rect.x0).min(pad.rect.y1 - pad.rect.y0);
    let r = pad.corner_nm.clamp(0, short / 2);
    Shape {
        rect: pad.rect.grow(-r),
        r,
    }
}

/// A part's reference and the pads of a run with no escape.
type Exhausted = (String, Vec<String>);

/// A pad's box as a map key.
type BoxKey = (i64, i64, i64, i64);
fn key(r: Rect) -> BoxKey {
    (r.x0, r.y0, r.x1, r.y1)
}

/// An escape: its net, the grid node it ends at, and its copper as a
/// polyline from the pad's centre. Its corners are off the grid.
#[derive(Clone, Debug)]
struct Escape {
    net: usize,
    end: usize,
    path: Vec<(i64, i64)>,
    /// Each leg's width, nm: the class's, but a neck's first leg
    /// (`AET-WO-4415c` c2).
    widths: Vec<i64>,
}

/// An escape's legs as copper, each at its own width.
fn legs(e: &Escape) -> impl Iterator<Item = Shape> + '_ {
    e.path.windows(2).zip(&e.widths).map(|(w, &width)| Shape {
        rect: span(w[0], w[1]),
        r: width / 2,
    })
}

/// Two escapes' lanes are this far apart, centre to centre: the least
/// multiple of the pitch at which a track on one lane's node keeps the
/// grid's reach from the other's copper (`clearance + width + EPS_NM`).
const LANE_NM: i64 = 500_000;
const _: () = assert!(LANE_NM % PITCH_NM == 0 && LANE_NM >= FLOOR_NM + FLOOR_NM + EPS_NM);
/// How far past its field an escape may run before it reaches the grid.
pub(super) const ESCAPE_STEPS: i64 = 24;
/// How far a reserve or lane is kept clear of its own part's escapes: past
/// the deepest escape by 2 mm, so that none can run beyond its end and jog
/// back across it (adversarial pass, the 0.45 mm boxing). Another part's
/// escapes keep clear of its first [`NEAR_NM`] only: a longer one would sweep
/// across parts it never meets (measured: it refused the power fixture's U5).
const RESERVE_NM: i64 = ESCAPE_STEPS * PITCH_NM + 2_000_000;
const NEAR_NM: i64 = 2_000_000;
/// Pitches between the jogs of two pads of a run that jog the same way.
const JOG_STEP: i64 = 3;
/// How many grid states a pad's hard region may hold and still be sealed.
const SEALED_STATES: usize = 4_000;

/// Which side of `field` the pad meets: 0 left, 1 right, 2 top, 3 bottom;
/// `None` for a corner or inner pad.
fn side_of(field: Rect, pad: &Pad) -> Option<usize> {
    let r = pad.rect;
    let sides = [
        r.x0 == field.x0,
        r.x1 == field.x1,
        r.y0 == field.y0,
        r.y1 == field.y1,
    ];
    match sides {
        // An end pad of a row meets two sides: it leaves along its long axis
        // (adversarial pass: a dual-row part's end pads).
        [h0, h1, v0, v1] if (h0 ^ h1) && (v0 ^ v1) => {
            let (w, h) = (r.x1 - r.x0, r.y1 - r.y0);
            match w.cmp(&h) {
                std::cmp::Ordering::Greater => Some(usize::from(h1)),
                std::cmp::Ordering::Less => Some(2 + usize::from(v1)),
                std::cmp::Ordering::Equal => None,
            }
        }
        _ => (sides.iter().filter(|s| **s).count() == 1).then(|| sides.iter().position(|s| *s))?,
    }
}

/// The point `d` beyond `(x, y)` in `side`'s outward direction.
pub(super) fn outward(side: usize, (x, y): (i64, i64), d: i64) -> (i64, i64) {
    match side {
        0 => (x - d, y),
        1 => (x + d, y),
        2 => (x, y - d),
        _ => (x, y + d),
    }
}

/// The node at grid indices `(ix, iy)`, if on the grid.
pub(super) fn node_at(grid: &Grid, ix: i64, iy: i64) -> Option<usize> {
    let (nx, ny) = (i64::try_from(grid.nx).ok()?, i64::try_from(grid.ny).ok()?);
    ((0..nx).contains(&ix) && (0..ny).contains(&iy)).then(|| (iy * nx + ix) as usize)
}

/// Copper or a reserve another escape keeps clear of: its net, its shape,
/// and whether it stands for a grid track (an escape's lane on from its end
/// node, or a reached pad's straight exit), which keeps the grid's own
/// margin, [`EPS_NM`] more than the clearance, so that its nodes stay open.
type Avoid = (usize, Shape, bool);

/// What an escape's copper must keep clear of: every pad of another net (as
/// copper) and every escape or reserve of another net in `avoid`, exactly
/// (a grid track's with the grid's margin); the board edge; and a keepout
/// forbidding F.Cu tracks.
fn clear_of(
    board: &Board,
    net: Option<&str>,
    own: &Pad,
    avoid: &[Avoid],
    me: usize,
    shape: Shape,
) -> bool {
    let s = board.s();
    let edge = board.outline.grow(-EDGE_NM);
    board
        .parts
        .iter()
        .flat_map(|q| &q.pads)
        .all(|p| (p.net.is_some() && p.net.as_deref() == net) || copper(p).clear(shape, s))
        // No F.Cu track crosses another part's pad field (the module's rule).
        && board.parts.iter().all(|q| {
            q.pads.iter().any(|p| p.rect == own.rect)
                || field(q).is_none_or(|f| {
                    Shape { rect: f, r: 0 }.clear(shape, 0)
                })
        })
        && avoid
            .iter()
            .all(|&(n, o, grid)| n == me || o.clear(shape, if grid { s + EPS_NM } else { s }))
        && edge.contains(shape.rect.grow(shape.r))
        && board.parts.iter().flat_map(|q| &q.keepouts).all(|k| {
            !(k.tracks && k.layer == Layer::F) || Shape { rect: k.rect, r: 0 }.clear(shape, 0)
        })
        && envelope_areas(board.outline, &board.stack)
            .iter()
            .all(|e| e.layer != Layer::F.name() || Shape { rect: e.rect, r: 0 }.clear(shape, 0))
}

/// Lays every escape before any net is routed, claiming its copper in the
/// maps. Returns them, and the first run of pads with none.
///
/// - **A** (the work order's escape): a routed SMD pad on one side of its
///   part's pad field, with no grid terminal, leaves from its centre along
///   its own axis, across the field's edge, to a grid row (or column), then
///   jogs across to its **lane**. The adjacent such pads of one side form a
///   run, and a run's lanes are [`LANE_NM`] apart, its base chosen to keep
///   the largest jog least; pads jogging the same way jog outer first,
///   [`JOG_STEP`] pitches deeper each. A run is laid whole, or refused.
/// - **A′** (D1): a routed SMD pad whose hard region (pads, fields,
///   courtyards, the edge) is sealed, reaching no via site and no other
///   terminal of its net, leaves along its axis to the centreline of the
///   channel in front of it, down the channel to a grid line, and onto the
///   grid outside the seal.
///
/// Both apply only where today's grid has no way out, so a board that
/// routes without them is routed exactly as before. Parts, sides, runs and
/// pads go in the order of their geometry, never their names.
fn lay_escapes(
    board: &Board,
    grid: &Grid,
    nets: &[String],
    kinds: &[Rule],
    kind: &[usize],
    track: &mut [[Vec<u32>; 2]],
    via: &mut [Vec<u32>],
) -> (BTreeMap<BoxKey, Escape>, Option<Exhausted>) {
    let counts = net_pads(board);
    let index: BTreeMap<&str, usize> = nets
        .iter()
        .enumerate()
        .map(|(i, n)| (n.as_str(), i))
        .collect();
    let thermal = |part: &Part, pad: &Pad| {
        board
            .stack
            .thermal
            .iter()
            .any(|t| t.reference == part.reference && t.pad == pad.number)
    };
    // A pad the router must join by F.Cu: an SMD pad of a net it routes.
    let routed = |part: &Part, pad: &Pad| -> Option<usize> {
        let name = pad.net.as_deref()?;
        (pad.drill_nm.is_none()
            && !thermal(part, pad)
            && !name.starts_with(crate::parity::UNCONNECTED)
            && counts.get(name).map_or(0, Vec::len) >= 2)
            .then(|| index.get(name).copied())?
    };
    let open = |track: &[[Vec<u32>; 2]], net: usize, node: usize| {
        opens(track[kind[net]][0][node], owner(net))
    };
    let claim_path = |track: &mut [[Vec<u32>; 2]], via: &mut [Vec<u32>], e: &Escape| {
        for shape in legs(e) {
            for (k, &r) in kinds.iter().enumerate() {
                claim(
                    &mut track[k][0],
                    grid,
                    shape,
                    board.track_reach(r),
                    owner(e.net),
                );
                claim(&mut via[k], grid, shape, board.via_reach(r), owner(e.net));
            }
        }
    };
    let mut escapes = BTreeMap::new();
    let mut exhausted = None;
    // Copper and reserves an escape keeps clear of: the part they belong to,
    // and each as its own part's escapes see it and as another part's do.
    let mut laid: Vec<(&str, Avoid, Avoid)> = Vec::new();
    let line = |net: usize, at: (i64, i64), side: usize, len: i64| Shape {
        rect: span(at, outward(side, at, len)),
        r: kinds[kind[net]].width_nm / 2,
    };
    let seen_by = |laid: &[(&str, Avoid, Avoid)], me: &str| -> Vec<Avoid> {
        laid.iter()
            .map(|&(q, own, other)| if q == me { own } else { other })
            .collect()
    };
    let mut parts: Vec<&Part> = board.parts.iter().filter(|p| !p.pads.is_empty()).collect();
    let field_of = |p: &Part| field(p).unwrap_or(Rect::point(0, 0));
    parts.sort_by_key(|p| {
        let f = field_of(p);
        (f.y0, f.x0, f.y1, f.x1)
    });
    for part in &parts {
        let field = field_of(part);
        // Candidates: by side, along it. A pad the grid reaches keeps its
        // straight exit clear of every escape.
        let mut sides: [Vec<(i64, &Pad, usize)>; 4] = Default::default();
        for pad in &part.pads {
            let Some(net) = routed(part, pad) else {
                continue;
            };
            let reached: Vec<usize> = grid
                .nodes(pad.reach())
                .filter(|&n| open(track, net, n))
                .collect();
            // A necked pad always escapes, at its neck, by its shortest way
            // out of the courtyard (`AET-WO-4415c` c2).
            let neck = neck_at(board, part, &nets[net]);
            let side = match neck {
                Some((_, yard)) => neck_side(pad, yard, kinds[kind[net]].width_nm / 2),
                None => side_of(field, pad),
            };
            if !reached.is_empty() && neck.is_none() {
                // A pad the grid reaches leaves straight out along the grid
                // line of its terminal nearest its centre: that track is
                // kept clear, by the grid's margin, of every escape.
                if let Some(side) = side {
                    let (cx, cy) = pad.rect.centre();
                    let near = reached.iter().map(|&n| grid.at(n)).min_by_key(|&(x, y)| {
                        let d = if side < 2 {
                            (y - cy).abs()
                        } else {
                            (x - cx).abs()
                        };
                        (d, x, y)
                    });
                    if let Some(at) = near {
                        laid.push((
                            part.reference.as_str(),
                            (net, line(net, at, side, RESERVE_NM), true),
                            (net, line(net, at, side, NEAR_NM), true),
                        ));
                    }
                }
                continue;
            }
            let Some(side) = side else { continue };
            let (cx, cy) = pad.rect.centre();
            sides[side].push((if side < 2 { cy } else { cx }, pad, net));
        }
        // Every candidate's straight centreline is reserved until it is laid.
        let mut pending: Vec<(Rect, usize, Shape)> = Vec::new();
        for (side, list) in sides.iter().enumerate() {
            for &(_, pad, net) in list {
                let c = pad.rect.centre();
                pending.push((
                    pad.rect,
                    net,
                    Shape {
                        rect: span(
                            c,
                            outward(
                                side,
                                c,
                                RESERVE_NM
                                    + (pad.rect.x1 - pad.rect.x0).max(pad.rect.y1 - pad.rect.y0),
                            ),
                        ),
                        r: kinds[kind[net]].width_nm / 2,
                    },
                ));
            }
        }
        for (side, list) in sides.iter_mut().enumerate() {
            list.sort_by_key(|&(c, _, _)| c);
            let origin = if side < 2 { grid.y0 } else { grid.x0 };
            let mut start = 0;
            while start < list.len() {
                let mut end = start + 1;
                while end < list.len() && list[end].0 - list[end - 1].0 < LANE_NM {
                    end += 1;
                }
                let run = &list[start..end];
                start = end;
                let c0 = run[0].0;
                let g0 = origin + (c0 - origin).div_euclid(PITCH_NM) * PITCH_NM;
                let mut bases: Vec<i64> = (-6..=6).map(|j| g0 + j * PITCH_NM).collect();
                let worst = |l0: i64| {
                    run.iter()
                        .enumerate()
                        .map(|(i, &(c, _, _))| (l0 + i as i64 * LANE_NM - c).abs())
                        .max()
                        .unwrap_or(0)
                };
                bases.sort_by_key(|&l0| (worst(l0), (l0 - c0).abs(), l0));
                let mut done = None;
                'base: for l0 in bases {
                    // The longest jogs go first, shallowest; each shorter one
                    // JOG_STEP pitches deeper. A pad jogs away from the
                    // neighbours still running beside it, so its end node
                    // and lane stay a grid track's reach from them; the run's
                    // least jog, by its pivot, goes last and deepest.
                    let lanes: Vec<i64> = (0..run.len()).map(|i| l0 + i as i64 * LANE_NM).collect();
                    let mut by_jog: Vec<(i64, usize)> = (0..run.len())
                        .map(|i| (-(lanes[i] - run[i].0).abs(), i))
                        .collect();
                    by_jog.sort();
                    let mut order: Vec<(i64, usize)> = Vec::new();
                    let mut rank = 0;
                    for (k, &(jog, i)) in by_jog.iter().enumerate() {
                        if k > 0 && by_jog[k - 1].0 != jog {
                            rank += 1;
                        }
                        order.push((rank, i));
                    }
                    let mut trial = laid.clone();
                    let mut got = Vec::new();
                    for &(rank, i) in &order {
                        let (_, pad, net) = run[i];
                        let mut avoid = seen_by(&trial, &part.reference);
                        avoid.extend(
                            pending
                                .iter()
                                .filter(|(r, _, _)| {
                                    *r != pad.rect
                                        && !got.iter().any(|(q, _): &(Rect, Escape)| q == r)
                                })
                                .map(|&(_, n, sh)| (n, sh, false)),
                        );
                        let Some(e) = escape(
                            board,
                            grid,
                            &track[kind[net]][0],
                            pad,
                            side,
                            net,
                            kinds[kind[net]],
                            lanes[i],
                            JOG_STEP * rank,
                            &avoid,
                            neck_at(board, part, &nets[net]),
                        ) else {
                            continue 'base;
                        };
                        for shape in legs(&e) {
                            let copper = (net, shape, false);
                            trial.push((part.reference.as_str(), copper, copper));
                        }
                        let at = grid.at(e.end);
                        trial.push((
                            part.reference.as_str(),
                            (net, line(net, at, side, RESERVE_NM), true),
                            (net, line(net, at, side, NEAR_NM), true),
                        ));
                        got.push((pad.rect, e));
                    }
                    done = Some((trial, got));
                    break;
                }
                let Some((trial, got)) = done else {
                    // A run of two or more is refused by name; a lone pad with
                    // no way out is left to the router, which names it as it
                    // does today ("has no node clear").
                    if exhausted.is_none() && run.len() > 1 {
                        exhausted = Some((
                            part.reference.clone(),
                            run.iter().map(|(_, p, _)| p.number.clone()).collect(),
                        ));
                    }
                    continue;
                };
                laid = trial;
                for (rect, e) in got {
                    claim_path(track, via, &e);
                    pending.retain(|(r, _, _)| *r != rect);
                    escapes.insert(key(rect), e);
                }
            }
        }
    }
    // A′: sealed pads, in the order of their centres.
    let mut terminals_of: BTreeMap<usize, BTreeMap<usize, Rect>> = BTreeMap::new();
    // A′'s candidates: (centre, pad, net, side, its part's reference).
    type Candidate<'b> = ((i64, i64), &'b Pad, usize, usize, &'b str);
    let mut sealed_pads: Vec<Candidate<'_>> = Vec::new();
    for part in &board.parts {
        let field = field_of(part);
        for pad in &part.pads {
            // Every pad of a net counts as a way to it, a drilled or thermal
            // one included (adversarial pass: a through-hole pad in the pocket),
            // and an escaped pad by its escape's end.
            if let Some(net) = pad.net.as_deref().and_then(|n| index.get(n).copied()) {
                for n in grid.nodes(pad.reach()).filter(|&n| open(track, net, n)) {
                    terminals_of.entry(net).or_default().insert(n, pad.rect);
                }
                if let Some(e) = escapes.get(&key(pad.rect)) {
                    terminals_of.entry(net).or_default().insert(e.end, pad.rect);
                }
            }
            let Some(net) = routed(part, pad) else {
                continue;
            };
            if let (false, Some(side)) = (escapes.contains_key(&key(pad.rect)), side_of(field, pad))
            {
                sealed_pads.push((yx(pad), pad, net, side, part.reference.as_str()));
            }
        }
    }
    sealed_pads.sort_by_key(|&(at, pad, _, _, _)| (at, key(pad.rect)));
    for (_, pad, net, side, reference) in sealed_pads {
        let k = kind[net];
        let starts: Vec<usize> = grid
            .nodes(pad.reach())
            .filter(|&n| open(track, net, n))
            .collect();
        let others = |n: usize| {
            terminals_of
                .get(&net)
                .and_then(|m| m.get(&n))
                .is_some_and(|r| *r != pad.rect)
        };
        let is_sealed = |track: &[[Vec<u32>; 2]], via: &[Vec<u32>], from: &[usize]| {
            sealed(grid, &track[k][0], &via[k], owner(net), from, &others)
        };
        if starts.is_empty() || !is_sealed(track, via, &starts) {
            continue;
        }
        let out = |n: usize| !is_sealed(track, via, &[n]);
        if let Some(e) = channel(
            board,
            grid,
            &track[k][0],
            pad,
            side,
            net,
            kinds[k],
            &seen_by(&laid, reference),
            &out,
        ) {
            for shape in legs(&e) {
                let copper = (net, shape, false);
                laid.push((reference, copper, copper));
            }
            claim_path(track, via, &e);
            escapes.insert(key(pad.rect), e);
        }
    }
    (escapes, exhausted)
}

/// One pad's escape (A): from its centre along its side's outward axis to a
/// grid line at least `depth` pitches past the field, then across to `lane`.
/// The shortest that keeps exact clearance from `avoid` and every foreign
/// pad, whose end node is open, and whose lane on from there keeps the
/// grid's reach from `avoid`.
#[allow(clippy::too_many_arguments)]
fn escape(
    board: &Board,
    grid: &Grid,
    map: &[u32],
    pad: &Pad,
    side: usize,
    net: usize,
    rule: Rule,
    lane: i64,
    depth: i64,
    avoid: &[Avoid],
    neck: Option<(i64, &[Edge])>,
) -> Option<Escape> {
    let half = rule.width_nm / 2;
    let me = pad.net.as_deref();
    let (cx, cy) = pad.rect.centre();
    let horizontal = side < 2;
    let field_edge = match side {
        0 => pad.rect.x0,
        1 => pad.rect.x1,
        2 => pad.rect.y0,
        _ => pad.rect.y1,
    };
    let (o_along, o_cross) = if horizontal {
        (grid.x0, grid.y0)
    } else {
        (grid.y0, grid.x0)
    };
    let ic = (lane - o_cross).div_euclid(PITCH_NM);
    if o_cross + ic * PITCH_NM != lane {
        return None;
    }
    // The first grid line strictly past the field's edge, outward.
    let first = if side % 2 == 1 {
        (field_edge - o_along).div_euclid(PITCH_NM) + 1
    } else {
        (field_edge - 1 - o_along).div_euclid(PITCH_NM)
    };
    for step in depth..ESCAPE_STEPS {
        let ia = if side % 2 == 1 {
            first + step
        } else {
            first - step
        };
        let node = if horizontal {
            node_at(grid, ia, ic)?
        } else {
            node_at(grid, ic, ia)?
        };
        if !opens(map[node], owner(net)) {
            continue;
        }
        let at = grid.at(node);
        let bend = if horizontal { (at.0, cy) } else { (cx, at.1) };
        let mut path = vec![(cx, cy), bend];
        if bend != at {
            path.push(at);
        }
        let lane_on = Shape {
            rect: span(at, outward(side, at, RESERVE_NM)),
            r: half,
        };
        let mut widths = vec![rule.width_nm; path.len() - 1];
        // `AET-WO-4415c` c2: a neck runs straight out at its own width to the
        // bend, where the class's width takes over clear of the courtyard.
        if let Some((width, yard)) = neck {
            if in_yard(yard, bend, at, half) {
                continue;
            }
            widths[0] = width;
        }
        let e = Escape {
            net,
            end: node,
            path,
            widths,
        };
        if legs(&e).all(|leg| clear_of(board, me, pad, avoid, net, leg))
            && avoid
                .iter()
                .all(|&(n, o, _)| n == net || o.clear(lane_on, board.s() + EPS_NM))
        {
            return Some(e);
        }
    }
    None
}

/// Whether the hard region round `starts` on F.Cu is sealed: it reaches no
/// via site and no node `other` names within [`SEALED_STATES`] states.
fn sealed(
    grid: &Grid,
    track: &[u32],
    via: &[u32],
    who: u32,
    starts: &[usize],
    other: &dyn Fn(usize) -> bool,
) -> bool {
    let mut seen: BTreeSet<usize> = starts.iter().copied().collect();
    let mut queue: VecDeque<usize> = starts.iter().copied().collect();
    while let Some(n) = queue.pop_front() {
        if opens(via[n], who) || other(n) || seen.len() > SEALED_STATES {
            return false;
        }
        for d in 0..4 {
            if let Some(m) = grid.step(n, d)
                && opens(track[m], who)
                && seen.insert(m)
            {
                queue.push_back(m);
            }
        }
    }
    true
}

/// A sealed pad's escape (A′): from its centre outward along its side's axis
/// (never across its own part's field) to the centreline of the channel
/// between it and the nearest foreign copper ahead,
/// down the channel to a grid line, and across to a node `out` accepts. The
/// shortest that keeps exact clearance.
#[allow(clippy::too_many_arguments)]
fn channel(
    board: &Board,
    grid: &Grid,
    map: &[u32],
    pad: &Pad,
    side: usize,
    net: usize,
    rule: Rule,
    avoid: &[Avoid],
    out: &dyn Fn(usize) -> bool,
) -> Option<Escape> {
    let half = rule.width_nm / 2;
    let s = board.s();
    let me = pad.net.as_deref();
    let (cx, cy) = pad.rect.centre();
    let mut best: Option<(i64, Escape)> = None;
    {
        let horizontal = side < 2;
        let sign = if side % 2 == 1 { 1 } else { -1 };
        let edge = match side {
            0 => pad.rect.x0,
            1 => pad.rect.x1,
            2 => pad.rect.y0,
            _ => pad.rect.y1,
        };
        let along_c = if horizontal { cy } else { cx };
        // The nearest foreign copper straight ahead, within a track's reach
        // of the axis.
        let wall = board
            .parts
            .iter()
            .flat_map(|q| &q.pads)
            .filter(|p| !(p.net.is_some() && p.net.as_deref() == me))
            .filter_map(|p| {
                let c = copper(p);
                let (lo, hi, near) = if horizontal {
                    (
                        c.rect.y0 - c.r,
                        c.rect.y1 + c.r,
                        if sign > 0 {
                            c.rect.x0 - c.r
                        } else {
                            c.rect.x1 + c.r
                        },
                    )
                } else {
                    (
                        c.rect.x0 - c.r,
                        c.rect.x1 + c.r,
                        if sign > 0 {
                            c.rect.y0 - c.r
                        } else {
                            c.rect.y1 + c.r
                        },
                    )
                };
                (lo - half - s < along_c && along_c < hi + half + s && (near - edge) * sign > 0)
                    .then_some(near)
            })
            .min_by_key(|&near| (near - edge) * sign)?;
        let a = (edge + wall) / 2;
        let (o_along, o_cross, n_cross) = if horizontal {
            (grid.y0, grid.x0, grid.nx)
        } else {
            (grid.x0, grid.y0, grid.ny)
        };
        let base = (along_c - o_along).div_euclid(PITCH_NM);
        for way in [1i64, -1] {
            for step in 1..ESCAPE_STEPS {
                let it = if way > 0 {
                    base + step
                } else {
                    base + 1 - step
                };
                let t = o_along + it * PITCH_NM;
                let lo = (a - o_cross).div_euclid(PITCH_NM);
                for ic in [lo, lo + 1] {
                    if !(0..n_cross as i64).contains(&ic) {
                        continue;
                    }
                    let g = o_cross + ic * PITCH_NM;
                    let (bend, mid, at, node) = if horizontal {
                        ((a, cy), (a, t), (g, t), node_at(grid, ic, it))
                    } else {
                        ((cx, a), (t, a), (t, g), node_at(grid, it, ic))
                    };
                    let Some(node) = node else { continue };
                    if !opens(map[node], owner(net)) || !out(node) {
                        continue;
                    }
                    let mut path = vec![(cx, cy), bend, mid, at];
                    path.dedup();
                    if path.windows(2).all(|w| {
                        clear_of(
                            board,
                            me,
                            pad,
                            avoid,
                            net,
                            Shape {
                                rect: span(w[0], w[1]),
                                r: half,
                            },
                        )
                    }) {
                        let len: i64 = path
                            .windows(2)
                            .map(|w| (w[1].0 - w[0].0).abs() + (w[1].1 - w[0].1).abs())
                            .sum();
                        if best.as_ref().is_none_or(|(l, _)| len < *l) {
                            best = Some((
                                len,
                                Escape {
                                    net,
                                    end: node,
                                    widths: vec![rule.width_nm; path.len() - 1],
                                    path,
                                },
                            ));
                        }
                    }
                }
            }
        }
    }
    best.map(|(_, e)| e)
}

// ---- coupled pairs (`AET-WO-1308` §1.3) ----

/// How far, along its own copper, each conductor of a pair may run uncoupled
/// at each end, from its pad to the coupled run (FEEDBACK F5).
pub const PAIR_BREAKOUT_NM: i64 = 4_000_000;
/// The largest length difference between a pair's two conductors (F6): an
/// engine condition, not a USB figure. At full speed's 83 ns bit it is about
/// 13 ps of a 6.7 ps/mm line.
pub const PAIR_SKEW_NM: i64 = 2_000_000;

/// Grid directions, as [`Grid::step`] numbers them: +x, −x, +y, −y.
const RIGHT: [usize; 4] = [2, 3, 1, 0];
const LEFT: [usize; 4] = [3, 2, 0, 1];

/// One move of a pair's coupled run, as its positive conductor makes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Turn {
    Straight,
    Right,
    Left,
}

/// What one pair's two conductors measure, from the board's copper alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairReport {
    pub name: String,
    pub nets: [String; 2],
    pub gap_nm: i64,
    /// Per conductor: its length, its vias, and its uncoupled length at the
    /// end nearer its first pad and at the other end.
    pub length_nm: [i64; 2],
    pub vias: [usize; 2],
    pub uncoupled_nm: [[i64; 2]; 2],
    pub layers: Vec<&'static str>,
}

impl PairReport {
    pub fn length_difference_nm(&self) -> i64 {
        (self.length_nm[0] - self.length_nm[1]).abs()
    }
}

impl<'a> Router<'a> {
    /// `n` steps from `node` in direction `d`, or `None` off the grid.
    fn walk(&self, mut node: usize, d: usize, n: usize) -> Option<usize> {
        for _ in 0..n {
            node = self.grid.step(node, d)?;
        }
        Some(node)
    }

    /// Distance in pitches, Manhattan, from `node` to the point `p`.
    fn pitches(&self, node: usize, p: (i64, i64)) -> i64 {
        let (x, y) = self.grid.at(node);
        ((x - p.0).abs() + (y - p.1).abs()) / PITCH_NM
    }

    /// The cost of laying `net`'s copper on F.Cu at `node`, or `None` where
    /// it may not.
    fn pair_cell(&self, net: usize, node: Option<usize>) -> Option<u32> {
        let node = node?;
        self.open(Layer::F, node, net)
            .then(|| STEP_F + self.pending[node] + self.history[0][node])
    }

    /// The pair's coupled run: the positive conductor's start node and
    /// direction and its moves. Searched over states (node, direction, steps
    /// since the last turn) on F.Cu only, in a window around the four pads.
    /// The negative conductor stands `m` pitches to the positive's right; a
    /// turn is a macro of the turn and `m` steps, and two turns are at least
    /// `2m + 1` steps apart, so every leg of both conductors is at least a
    /// pitch long. `ends[e][c]` is end `e`'s pad centre for conductor `c`.
    fn pair_run(
        &self,
        (p, n): (usize, usize),
        m: usize,
        ends: [[(i64, i64); 2]; 2],
        margin: usize,
    ) -> Option<(usize, usize, Vec<Turn>)> {
        let reach = PAIR_BREAKOUT_NM / PITCH_NM / 2;
        let gate = 2 * m + 1;
        let corners: Vec<usize> = ends
            .iter()
            .flatten()
            .filter_map(|&(x, y)| self.grid.nodes(Rect::point(x, y).grow(PITCH_NM)).next())
            .collect();
        let (wx0, wy0, wx1, wy1) = self.window(&corners, Some(margin));
        let (wnx, wny) = (wx1 - wx0 + 1, wy1 - wy0 + 1);
        let states = wnx * wny * 4 * (gate + 1);
        if states > MAX_NODES * 4 {
            return None;
        }
        let local = |node: usize| {
            let (ix, iy) = (node % self.grid.nx, node / self.grid.nx);
            (ix >= wx0 && ix <= wx1 && iy >= wy0 && iy <= wy1)
                .then(|| (iy - wy0) * wnx + (ix - wx0))
        };
        let id = |l: usize, d: usize, s: usize| (l * 4 + d) * (gate + 1) + s;
        let mut cost = vec![u32::MAX; states];
        // Per state, its predecessor and the move into it.
        let mut prev: Vec<(u32, u8)> = vec![(u32::MAX, 0); states];
        let mut heap = BinaryHeap::new();
        let h = |node: usize| {
            u32::try_from((self.pitches(node, ends[1][0]) - reach).max(0)).unwrap_or(u32::MAX / 4)
                * STEP_F
        };
        let negative = |node: usize, d: usize| self.walk(node, RIGHT[d], m);
        // A breakout is priced by its two pads' distance. The run leaves end
        // A heading away from its pads and reaches end B heading towards
        // them (`d`, the run's direction there), and the negative pad stands
        // strictly on the run's right, so the two breakouts need not cross.
        let unit = |d: usize| [(1, 0), (-1, 0), (0, 1), (0, -1)][d];
        let breakout = |node: usize, d: usize, e: usize| -> Option<u32> {
            let neg = negative(node, d)?;
            let (a, b) = (
                self.pitches(node, ends[e][0]),
                self.pitches(neg, ends[e][1]),
            );
            let ((rx, ry), (ux, uy)) = (unit(RIGHT[d]), unit(d));
            let [pp, pn] = ends[e];
            let right = (pn.0 - pp.0) * rx + (pn.1 - pp.1) * ry > 0;
            let (x0, y0) = self.grid.at(node);
            let (x1, y1) = self.grid.at(neg);
            // Twice the run's midpoint less twice the pads'.
            let (mx, my) = (x0 + x1 - pp.0 - pn.0, y0 + y1 - pp.1 - pn.1);
            let ahead = mx * ux + my * uy;
            let heading = if e == 0 { ahead > 0 } else { ahead < 0 };
            (a <= reach && b <= reach && right && heading)
                .then(|| u32::try_from(a + b).unwrap_or(0) * STEP_F)
        };
        for node in self
            .grid
            .nodes(Rect::point(ends[0][0].0, ends[0][0].1).grow(reach * PITCH_NM))
        {
            let Some(l) = local(node) else { continue };
            for d in 0..4 {
                let Some(start) = breakout(node, d, 0) else {
                    continue;
                };
                let (Some(a), Some(b)) = (
                    self.pair_cell(p, Some(node)),
                    self.pair_cell(n, negative(node, d)),
                ) else {
                    continue;
                };
                let s = id(l, d, m);
                let c = start + a + b;
                if c < cost[s] {
                    cost[s] = c;
                    prev[s] = (u32::MAX, 0);
                    heap.push(Reverse((c + h(node), false, s, node)));
                }
            }
        }
        while let Some(Reverse((f, done, s, node))) = heap.pop() {
            let (d, steps) = ((s / (gate + 1)) % 4, s % (gate + 1));
            if done {
                // The cheapest run with both breakouts priced: walk it back.
                let mut turns = Vec::new();
                let mut at = s;
                while prev[at].0 != u32::MAX {
                    turns.push(match prev[at].1 {
                        1 => Turn::Right,
                        2 => Turn::Left,
                        _ => Turn::Straight,
                    });
                    at = prev[at].0 as usize;
                }
                turns.reverse();
                let l = at / (4 * (gate + 1));
                let start = (wy0 + l / wnx) * self.grid.nx + wx0 + l % wnx;
                return Some((start, (at / (gate + 1)) % 4, turns));
            }
            let c = cost[s];
            if f != c + h(node) {
                continue;
            }
            if steps >= m
                && let Some(end) = breakout(node, d, 1)
            {
                heap.push(Reverse((c + end, true, s, node)));
            }
            let mut moves: Vec<(usize, usize, usize, u32, u8)> = Vec::new();
            // Straight: both conductors one step on.
            let next = self.grid.step(node, d);
            if let (Some(to), Some(a), Some(b)) = (
                next,
                self.pair_cell(p, next),
                self.pair_cell(n, next.and_then(|t| negative(t, d))),
            ) {
                moves.push((to, d, (steps + 1).min(gate), a + b, 0));
            }
            if steps >= gate {
                for (kind, d2) in [(1u8, RIGHT[d]), (2u8, LEFT[d])] {
                    let mut extra = BEND * 2;
                    let mut ok = true;
                    for j in 1..=m {
                        match self.pair_cell(p, self.walk(node, d2, j)) {
                            Some(c) => extra += c,
                            None => ok = false,
                        }
                    }
                    if kind == 2 {
                        // The outer conductor runs `m` on, turns, and runs `2m`.
                        let corner = negative(node, d).and_then(|x| self.walk(x, d, m));
                        for j in 1..=m {
                            let cell = negative(node, d).and_then(|x| self.walk(x, d, j));
                            match self.pair_cell(n, cell) {
                                Some(c) => extra += c,
                                None => ok = false,
                            }
                        }
                        for j in 1..=2 * m {
                            match self.pair_cell(n, corner.and_then(|x| self.walk(x, d2, j))) {
                                Some(c) => extra += c,
                                None => ok = false,
                            }
                        }
                    }
                    if let (true, Some(to)) = (ok, self.walk(node, d2, m)) {
                        moves.push((to, d2, m, extra, kind));
                    }
                }
            }
            for (to, d2, s2, step, kind) in moves {
                let Some(l) = local(to) else { continue };
                let t = id(l, d2, s2);
                let tc = c.saturating_add(step);
                if tc < cost[t] {
                    cost[t] = tc;
                    prev[t] = (u32::try_from(s).unwrap_or(u32::MAX), kind);
                    heap.push(Reverse((tc + h(to), false, t, to)));
                }
            }
        }
        None
    }

    /// The two conductors' F.Cu paths for a coupled run.
    fn pair_paths(
        &self,
        m: usize,
        start: usize,
        d0: usize,
        turns: &[Turn],
    ) -> Option<[Vec<Node>; 2]> {
        let mut d = d0;
        let mut pos = vec![start];
        let mut neg = vec![self.walk(start, RIGHT[d], m)?];
        for turn in turns {
            let (p_last, n_last) = (*pos.last()?, *neg.last()?);
            match turn {
                Turn::Straight => {
                    pos.push(self.grid.step(p_last, d)?);
                    neg.push(self.grid.step(n_last, d)?);
                }
                Turn::Right => {
                    let d2 = RIGHT[d];
                    for j in 1..=m {
                        pos.push(self.walk(p_last, d2, j)?);
                    }
                    // The inner conductor turns `m` before where it stood.
                    neg.truncate(neg.len().checked_sub(m)?);
                    d = d2;
                }
                Turn::Left => {
                    let d2 = LEFT[d];
                    for j in 1..=m {
                        pos.push(self.walk(p_last, d2, j)?);
                    }
                    for j in 1..=m {
                        neg.push(self.walk(n_last, d, j)?);
                    }
                    let corner = *neg.last()?;
                    for j in 1..=2 * m {
                        neg.push(self.walk(corner, d2, j)?);
                    }
                    d = d2;
                }
            }
        }
        let f = |v: Vec<usize>| v.into_iter().map(|n| (Layer::F, n)).collect();
        Some([f(pos), f(neg)])
    }

    /// Routes a declared pair whole: its coupled run, then each conductor's
    /// breakout at each end, on F.Cu with no via. A pair that cannot be laid
    /// so is refused by name, never routed apart (§1.3).
    pub(super) fn route_pair(
        &mut self,
        pair: &crate::stack::Pair,
        (p, n): (usize, usize),
        pads: [&[PadRef]; 2],
    ) -> Result<(), String> {
        let name = &pair.name;
        if pads.iter().any(|list| list.len() != 2) {
            return Err(format!(
                "pair `{name}`: each conductor joins exactly two pads; `{}` has {} and `{}` has {}",
                pair.nets[0],
                pads[0].len(),
                pair.nets[1],
                pads[1].len()
            ));
        }
        let spacing = pair.gap_nm + pair.width_nm;
        if spacing % PITCH_NM != 0 {
            return Err(format!(
                "pair `{name}`: gap plus width, {spacing} nm, is not a whole number of the router's {PITCH_NM} nm pitch"
            ));
        }
        let m = usize::try_from(spacing / PITCH_NM).map_err(|e| e.to_string())?;
        // End A is the positive conductor's first pad, with the negative pad
        // on the same part.
        let (a, b) = (pads[0][0], pads[0][1]);
        let (na, nb) = if pads[1][0].0 == a.0 {
            (pads[1][0], pads[1][1])
        } else {
            (pads[1][1], pads[1][0])
        };
        if na.0 != a.0 || nb.0 != b.0 {
            return Err(format!(
                "pair `{name}`: its conductors do not run between the same two parts"
            ));
        }
        let centre = |r: PadRef| self.pad(r).rect.centre();
        let ends = [[centre(a), centre(na)], [centre(b), centre(nb)]];
        self.no_vias = true;
        let run = WINDOWS
            .iter()
            .find_map(|&margin| self.pair_run((p, n), m, ends, margin));
        let result = (|| {
            let (start, d0, turns) = run.ok_or_else(|| {
                format!(
                    "pair `{name}` cannot be coupled: no run on F.Cu holds both conductors {} nm apart",
                    pair.gap_nm
                )
            })?;
            let [pos, neg] = self
                .pair_paths(m, start, d0, &turns)
                .ok_or_else(|| format!("pair `{name}`: its run leaves the grid"))?;
            self.commit(p, &pos);
            self.commit(n, &neg);
            for (net, pad, target) in [
                (p, a, pos[0].1),
                (n, na, neg[0].1),
                (p, b, pos[pos.len() - 1].1),
                (n, nb, neg[neg.len() - 1].1),
            ] {
                let what = format!("pair `{name}` cannot break out to {}", self.pad_name(pad));
                let ends = self.terminals(self.pad(pad), net);
                let sources: Vec<Node> = ends.iter().map(|&t| (Layer::F, t)).collect();
                let goal = |l: Layer, x: usize| l == Layer::F && x == target;
                let mut window = ends.clone();
                window.push(target);
                let nx = self.grid.nx as i64;
                let (tx, ty) = ((target as i64) % nx, (target as i64) / nx);
                let h = move |x: usize| {
                    let (ix, iy) = ((x as i64) % nx, (x as i64) / nx);
                    u32::try_from((ix - tx).abs() + (iy - ty).abs()).unwrap_or(u32::MAX / 4)
                        * STEP_F
                };
                let path = self
                    .connect(net, &sources, &window, &goal, &h, false, &what)
                    .map_err(|_| what.clone())?;
                self.commit(net, &path);
            }
            // A breakout may meet its own run past the run's first node and
            // walk back along it to reach it (`1311` F2): the run's head is
            // then a stub. Each conductor's copper loses every such end.
            let cut_p = self.prune(p);
            let cut_n = self.prune(n);
            if cut_p || cut_n {
                self.remap();
            }
            Ok(())
        })();
        self.no_vias = false;
        result
    }
}
