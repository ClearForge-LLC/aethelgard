//! A zone's region as drawn and as read (`AET-WO-4415` f2, g1; DESIGN §3):
//! one canonical form, the union of horizontal strips, shared by the reader
//! (a polygon read to its strips) and the emitter (strips walked to their
//! polygon), so a region written is the region read.

use crate::pcb::Rect;

/// A rectilinear polygon's region as canonical horizontal strips, the points
/// already held axis-aligned (`read.rs`'s `zone_region`): `None` unless every
/// cell is wound once, all one way, or not at all (a walk that crosses
/// itself, since KiCad's fill of it is not established), or when it
/// encloses nothing. A walk that doubles back or touches itself at a point
/// encloses what it reads. The strips are canonical: each
/// band's runs, a run merged downward while the next band repeats it, so the
/// outline, walked from any corner, either way and with a point on an edge,
/// is exactly `[outline]`.
pub fn strips(p: &[(i64, i64)]) -> Option<Vec<Rect>> {
    let n = p.len();
    let mut xs: Vec<i64> = p.iter().map(|q| q.0).collect();
    let mut ys: Vec<i64> = p.iter().map(|q| q.1).collect();
    xs.sort_unstable();
    xs.dedup();
    ys.sort_unstable();
    ys.dedup();
    // a cell's winding about its centre (doubled): each vertical edge to
    // its right that spans it, +1 upward and -1 downward
    let winding = |cx2: i64, cy2: i64| -> i64 {
        (0..n)
            .map(|i| (p[i], p[(i + 1) % n]))
            .filter(|(a, b)| {
                a.0 == b.0 && 2 * a.0 > cx2 && 2 * a.1.min(b.1) < cy2 && cy2 < 2 * a.1.max(b.1)
            })
            .map(|(a, b)| if b.1 > a.1 { 1 } else { -1 })
            .sum()
    };
    let mut sense = 0i64;
    let mut strips: Vec<Rect> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    let mut cells: i128 = 0;
    for w in ys.windows(2) {
        let (y0, y1) = (w[0], w[1]);
        let mut runs: Vec<(i64, i64)> = Vec::new();
        for v in xs.windows(2) {
            let w = winding(v[0] + v[1], y0 + y1);
            if w != 0 && (w.abs() != 1 || (sense != 0 && w != sense)) {
                return None;
            }
            if w != 0 {
                sense = w;
                cells += i128::from(v[1] - v[0]) * i128::from(y1 - y0);
                match runs.last_mut() {
                    Some(r) if r.1 == v[0] => r.1 = v[1],
                    _ => runs.push((v[0], v[1])),
                }
            }
        }
        let mut next = Vec::new();
        for (x0, x1) in runs {
            let same = open.iter().copied().find(|&k| {
                let r = strips[k];
                r.x0 == x0 && r.x1 == x1 && r.y1 == y0
            });
            match same {
                Some(k) => {
                    strips[k].y1 = y1;
                    next.push(k);
                }
                None => {
                    strips.push(Rect { x0, y0, x1, y1 });
                    next.push(strips.len() - 1);
                }
            }
        }
        open = next;
    }
    (cells > 0).then_some(strips)
}

/// The one rectilinear polygon bounding `region`, corners only: `None` when
/// the union is not one polygon (a hole, two pieces, or two corners meeting
/// at a point), which the reader could not read back as one zone. Each cell
/// between the rectangles' edges is in or out; the walk follows the edges
/// between an in cell and an out one.
pub fn boundary(region: &[Rect]) -> Option<Vec<(i64, i64)>> {
    let axis = |f: fn(&Rect) -> [i64; 2]| {
        let mut v: Vec<i64> = region.iter().flat_map(f).collect();
        v.sort_unstable();
        v.dedup();
        v
    };
    let xs = axis(|r| [r.x0, r.x1]);
    let ys = axis(|r| [r.y0, r.y1]);
    let (w, h) = (xs.len().checked_sub(1)?, ys.len().checked_sub(1)?);
    let inside = |i: usize, j: usize| {
        i < w
            && j < h
            && region
                .iter()
                .any(|r| r.x0 <= xs[i] && xs[i + 1] <= r.x1 && r.y0 <= ys[j] && ys[j + 1] <= r.y1)
    };
    let at = |i: usize, j: usize| i.checked_sub(1).is_some_and(|i| inside(i, j));
    let up = |i: usize, j: usize| j.checked_sub(1).is_some_and(|j| inside(i, j));
    // each in cell's edges facing an out cell, directed with the in side on
    // the right, as grid corners
    let mut next = std::collections::BTreeMap::new();
    // a corner two edges leave (a pinch) keeps one of them, so the walk
    // misses an edge and is refused as not one cycle
    for j in 0..=h {
        for i in 0..=w {
            let (here, left, above) = (inside(i, j), at(i, j), up(i, j));
            let mut edge = |e: ((usize, usize), (usize, usize))| {
                let (a, b) = if here { e } else { (e.1, e.0) };
                next.insert(a, b);
            };
            if here != above && i < w {
                edge(((i, j), (i + 1, j)));
            }
            if here != left && j < h {
                edge(((i, j + 1), (i, j)));
            }
        }
    }
    let (&start, _) = next.iter().next()?;
    let mut walk = vec![start];
    let mut c = next[&start];
    // bounded: a walk that has not come back by every edge is not one cycle
    while c != start && walk.len() <= next.len() {
        walk.push(c);
        c = *next.get(&c)?;
    }
    if walk.len() != next.len() {
        return None;
    }
    // corners only: a point between two steps in one direction is dropped
    let k = walk.len();
    let corners = (0..k)
        .filter(|&m| {
            let (a, b, c) = (walk[(m + k - 1) % k], walk[m], walk[(m + 1) % k]);
            (a.0 == b.0) != (b.0 == c.0)
        })
        .map(|m| (xs[walk[m].0], ys[walk[m].1]))
        .collect();
    Some(corners)
}

/// A split ground's two regions (`AET-WO-4415` g1, DESIGN §3): the power
/// ground's `region`, a union of rectangles (h2: the placer's strip and its
/// port row), clipped to `outline` (F29), and `GND`'s, the outline less that
/// region grown by `clearance`, each as [`strips`] reads its polygon back. A
/// strip of `GND` narrower than a stitched fill (below) beside the edge goes
/// to the grown region. `None` when a clipped rectangle, or a strip of the
/// union as read back, is narrower than that (a neck), the union is not one
/// polygon, or `GND`'s is not: a region in the board's interior leaves `GND`
/// a hole, and one whose grown region spans the board leaves it two pieces.
pub fn split(region: &[Rect], outline: Rect, clearance: i64) -> Option<(Vec<Rect>, Vec<Rect>)> {
    // a fill the router can stitch: `zone_core` keeps a via `EDGE_NM` and half
    // a fill's thickness inside its region on each side, so anything
    // narrower would be copper with no via, and a neck that narrow would cut
    // either net in two for the router while it reads as one polygon
    let fill = 2 * (super::EDGE_NM + super::MIN_THICKNESS_NM);
    let o = outline;
    let narrow = |r: &Rect| r.x1 - r.x0 < fill || r.y1 - r.y0 < fill;
    let clipped: Vec<Rect> = region
        .iter()
        .map(|r| Rect {
            x0: r.x0.max(o.x0),
            y0: r.y0.max(o.y0),
            x1: r.x1.min(o.x1),
            y1: r.y1.min(o.y1),
        })
        .collect();
    // a rectangle clipped narrow, or to nothing, is refused, never dropped
    // from the union
    if clipped.is_empty() || clipped.iter().any(narrow) {
        return None;
    }
    // the union as read back: the reader takes it in this form from the zone,
    // so a strip narrower than a fill is refused the same way on both sides
    let own = strips(&boundary(&clipped)?)?;
    if own.iter().any(narrow) {
        return None;
    }
    // each strip grown, to the edge from within a fill of it: their union is
    // the union grown
    let low = |at: i64, edge: i64| if at < edge + fill { edge } else { at };
    let high = |at: i64, edge: i64| if at > edge - fill { edge } else { at };
    let grown: Vec<Rect> = own
        .iter()
        .map(|r| {
            let g = r.grow(clearance);
            Rect {
                x0: low(g.x0, o.x0).clamp(o.x0, o.x1),
                y0: low(g.y0, o.y0).clamp(o.y0, o.y1),
                x1: high(g.x1, o.x1).clamp(o.x0, o.x1),
                y1: high(g.y1, o.y1).clamp(o.y0, o.y1),
            }
        })
        .collect();
    // `GND`: the cells of the grid every edge draws that no grown strip covers
    let mut xs: Vec<i64> = grown
        .iter()
        .flat_map(|g| [g.x0, g.x1])
        .chain([o.x0, o.x1])
        .collect();
    let mut ys: Vec<i64> = grown
        .iter()
        .flat_map(|g| [g.y0, g.y1])
        .chain([o.y0, o.y1])
        .collect();
    for v in [&mut xs, &mut ys] {
        v.sort_unstable();
        v.dedup();
    }
    let rest: Vec<Rect> = xs
        .windows(2)
        .flat_map(|x| {
            ys.windows(2).map(move |y| Rect {
                x0: x[0],
                y0: y[0],
                x1: x[1],
                y1: y[1],
            })
        })
        .filter(|c| !grown.iter().any(|g| g.contains(*c)))
        .collect();
    Some((own, strips(&boundary(&rest)?)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const O: Rect = Rect {
        x0: 100_000_000,
        y0: 100_000_000,
        x1: 140_000_000,
        y1: 130_000_000,
    };
    const C: i64 = 200_000;

    fn mm(x0: i64, y0: i64, x1: i64, y1: i64) -> Rect {
        Rect {
            x0: x0 * 1_000_000,
            y0: y0 * 1_000_000,
            x1: x1 * 1_000_000,
            y1: y1 * 1_000_000,
        }
    }

    /// Each region a split draws is one polygon whose strips read back as
    /// the region itself, both nets; `GND`'s corners: 8 for a region on one
    /// edge, 6 on a corner; the two regions apart by the clearance.
    #[test]
    fn a_split_draws_two_regions_that_read_back_as_themselves() {
        for (region, gnd_corners) in [
            (mm(110, 100, 120, 110), 8),
            (mm(100, 100, 110, 110), 6),
            (mm(130, 115, 140, 130), 6),
            (mm(100, 110, 108, 120), 8),
        ] {
            let (own, rest) = split(&[region], O, C).unwrap();
            assert_eq!(own, vec![region]);
            for r in [&own, &rest] {
                let b = boundary(r).unwrap();
                assert_eq!(strips(&b).as_ref(), Some(r), "{region:?}");
            }
            assert_eq!(boundary(&rest).unwrap().len(), gnd_corners, "{region:?}");
            let g = region.grow(C);
            for r in &rest {
                let apart = r.x1 <= g.x0 || g.x1 <= r.x0 || r.y1 <= g.y0 || g.y1 <= r.y0;
                assert!(apart, "{r:?} within the clearance of {region:?}");
            }
            let area = |v: &[Rect]| -> i128 {
                v.iter()
                    .map(|r| i128::from(r.x1 - r.x0) * i128::from(r.y1 - r.y0))
                    .sum()
            };
            let clipped = Rect {
                x0: g.x0.max(O.x0),
                y0: g.y0.max(O.y0),
                x1: g.x1.min(O.x1),
                y1: g.y1.min(O.y1),
            };
            assert_eq!(area(&rest) + area(&[clipped]), area(&[O]), "{region:?}");
        }
        // a region 0.3 mm from the top edge: `GND`'s strip there goes to the
        // grown region, so the region is read as on that edge
        let (own, rest) = split(
            &[Rect {
                y0: 100_300_000,
                ..mm(110, 100, 120, 110)
            }],
            O,
            C,
        )
        .unwrap();
        assert_eq!(
            own,
            vec![Rect {
                y0: 100_300_000,
                ..mm(110, 100, 120, 110)
            }]
        );
        assert_eq!(boundary(&rest).unwrap().len(), 8);
        assert!(rest.iter().all(|r| r.y1 <= 100_000_000
            || r.y0 >= 110_000_000 + C
            || r.x1 <= 110_000_000 - C
            || r.x0 >= 120_000_000 + C));
        // a region past the outline is clipped to it (F29)
        let (own, _) = split(&[mm(130, 120, 150, 140)], O, C).unwrap();
        assert_eq!(own, vec![mm(130, 120, 140, 130)]);
        let (own, _) = split(&[mm(90, 95, 110, 110)], O, C).unwrap();
        assert_eq!(own, vec![mm(100, 100, 110, 110)]);
    }

    /// Refused: a region in the interior (`GND` a hole), one spanning the
    /// board (two pieces), one whose grown region spans it, one with no area
    /// inside the outline, one narrower than a stitched fill, and one that
    /// leaves `GND` only a neck beside the edge.
    #[test]
    fn a_split_that_leaves_gnd_not_one_polygon_is_refused() {
        for region in [
            mm(110, 110, 120, 120),
            mm(100, 110, 140, 120),
            mm(115, 100, 125, 130),
            Rect {
                y1: 130_000_000 - C / 2,
                ..mm(115, 100, 125, 130)
            },
            mm(150, 100, 160, 110),
            mm(110, 100, 110, 110),
            // narrower than a stitched fill (1.5 mm)
            Rect {
                x1: 111_400_000,
                ..mm(110, 100, 120, 110)
            },
            // a neck of `GND` 0.2 mm wide beside the bottom edge
            Rect {
                y1: 129_600_000,
                ..mm(115, 100, 125, 130)
            },
        ] {
            assert_eq!(split(&[region], O, C), None, "{region:?}");
        }
    }

    /// `AET-WO-4415` h2: a union, the placer's strip on the west edge and its
    /// row along the bottom, an L at the corner: read back as its strips
    /// whichever rectangles draw it, `GND` one polygon apart by the
    /// clearance. Refused: two rectangles apart (not one polygon), and two
    /// whose union meets in a neck narrower than a stitched fill.
    #[test]
    fn a_union_splits_as_one_region_and_a_neck_or_two_pieces_is_refused() {
        let (west, row) = (mm(100, 100, 110, 130), mm(100, 124, 125, 130));
        let (own, rest) = split(&[west, row], O, C).unwrap();
        assert_eq!(own, vec![mm(100, 100, 110, 124), mm(100, 124, 125, 130)]);
        assert_eq!(split(&own, O, C), Some((own.clone(), rest.clone())));
        assert_eq!(boundary(&rest).unwrap().len(), 6);
        for r in &rest {
            assert!(own.iter().all(|g| {
                let g = g.grow(C);
                r.x1 <= g.x0 || g.x1 <= r.x0 || r.y1 <= g.y0 || g.y1 <= r.y0
            }));
        }
        // they overlap in 1 x 0.5 mm: one polygon, its band there 0.5 mm tall
        let neck = Rect {
            x0: 109_000_000,
            y0: 124_500_000,
            ..mm(0, 0, 125, 130)
        };
        for region in [
            vec![west, mm(115, 124, 125, 130)],
            vec![mm(100, 100, 110, 125), neck],
        ] {
            assert_eq!(split(&region, O, C), None, "{region:?}");
        }
    }

    /// `AET-WO-4415` h2b: each width check refuses what the other passes. A
    /// rectangle the outline clips to nothing is refused, not dropped from
    /// the union; two wide rectangles whose union reads back with a strip
    /// 0.5 mm tall (a step clear of the outline's edges, `GND` one polygon
    /// around it) are refused as the reader would read them.
    #[test]
    fn a_rectangle_clipped_away_or_a_strip_narrower_than_a_fill_is_refused() {
        let west = mm(100, 100, 110, 130);
        assert!(split(&[west], O, C).is_some());
        assert_eq!(split(&[west, mm(150, 100, 160, 110)], O, C), None);
        let step = Rect {
            y0: 119_500_000,
            ..mm(105, 0, 125, 124)
        };
        let own = strips(&boundary(&[mm(100, 100, 110, 120), step]).unwrap()).unwrap();
        assert!(own.iter().any(|r| r.y1 - r.y0 == 500_000), "{own:?}");
        assert_eq!(split(&[mm(100, 100, 110, 120), step], O, C), None);
    }

    /// The boundary is refused for two pieces, a hole and two corners that
    /// meet at a point; the outline walks to its four corners.
    #[test]
    fn a_boundary_is_one_polygon_or_none() {
        assert_eq!(
            boundary(&[O]),
            Some(vec![(O.x0, O.y0), (O.x1, O.y0), (O.x1, O.y1), (O.x0, O.y1)])
        );
        for r in [
            vec![mm(100, 100, 110, 110), mm(120, 100, 130, 110)],
            vec![
                mm(100, 100, 140, 110),
                mm(100, 120, 140, 130),
                mm(100, 110, 110, 120),
                mm(130, 110, 140, 120),
            ],
            vec![mm(100, 100, 110, 110), mm(110, 110, 120, 120)],
            vec![],
        ] {
            assert_eq!(boundary(&r), None, "{r:?}");
        }
    }
}
