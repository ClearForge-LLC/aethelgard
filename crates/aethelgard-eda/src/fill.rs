//! KiCad's fill of an emitted board, measured exactly and judged
//! (`AET-WO-4423` A3b, ruled 2026-12-17T15:30Z and 17:31Z (a)).
//!
//! `check fill` has KiCad fill the copy `check drc` prepares, under the
//! board's own rules, twice: once as emitted (every fill zone removing its
//! islands, `island_removal_mode 0`) and once with each top-level fill zone
//! keeping them ([`never`]). [`crate::saved`] reads the two re-saves' filled
//! polygons; the pads come from the emitted board through the strict reader
//! ([`crate::route::part`]). Every test here is exact, in integer nm and i128,
//! with no tolerance:
//!
//! - **An island** is a piece of the keeping fill that no piece of the
//!   removing fill, same net and layer, holds an interior point of
//!   ([`islands`]). A piece that grew when a neighbour of another net was
//!   removed is not one (FEEDBACK §A3b, F35's correction).
//! - **A pad touches the fill** when a piece's edge enters the pad's open
//!   copper or the pad's centre is strictly inside the piece ([`touches`]).
//!   Pads are axis-aligned rect, roundrect or circle, the corners exact
//!   quarter circles; an oval is refused by name, never approximated.
//!
//! [`judge`] holds the measured facts to the ones `ci/expect/s03-bound-fill.tsv`
//! states, by the rules ruled 2026-12-17T05:55Z: every fill zone removes
//! islands, the islands match per net and layer, and fill contact is lost at
//! exactly the sense pins the engine derives ([`crate::route::sense`]).

use std::collections::{BTreeMap, BTreeSet};

use crate::pcb::Rect;
use crate::route::{Board, Pad, Routed};
use crate::{saved, sexpr, strict};

type P = (i64, i64);

/// A top-level zone of the emitted board: its net (none for a rule area),
/// layer and island removal as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zone {
    pub net: Option<String>,
    pub layer: String,
    pub mode: Option<String>,
}

fn refused(e: strict::Refusal) -> String {
    e.to_string()
}

/// The emitted board's top-level zones, in file order.
pub fn zones(tree: &strict::Tree) -> Result<Vec<Zone>, String> {
    tree.root()
        .all("zone")
        .map(|z| {
            let layer = z
                .one("layer")
                .map_err(refused)?
                .and_then(|l| l.arg(1))
                .ok_or("a zone names no layer")?;
            let fill = z.one("fill").map_err(refused)?;
            let mode = match fill {
                Some(f) => f.one("island_removal_mode").map_err(refused)?,
                None => None,
            };
            Ok(Zone {
                net: z
                    .one("net")
                    .map_err(refused)?
                    .and_then(|n| n.arg(1))
                    .map(str::to_owned),
                layer: layer.to_owned(),
                mode: mode.and_then(|m| m.arg(1)).map(str::to_owned),
            })
        })
        .collect()
}

/// Each top-level zone's byte span in the board's text, in file order.
fn top_zones(text: &str) -> Result<Vec<(usize, usize)>, String> {
    let (spans, _) = sexpr::top_level_spans(text).map_err(|e| e.to_string())?;
    Ok(spans
        .into_iter()
        .filter(|&(a, _)| {
            text[a..].starts_with("(zone") && text[a + 5..].starts_with(char::is_whitespace)
        })
        .collect())
}

/// The prepared board's text with each top-level fill zone keeping its
/// islands (`island_removal_mode 1`): the copy KiCad fills to show what the
/// emitted fill removes. A footprint's own rule areas carry the same setting
/// and are left as they are. Refused unless every fill zone of `zones` (the
/// same board's, in order) holds exactly one `(island_removal_mode 0)` and
/// no rule area holds one, so the count changed is the count read.
pub fn never(prepared: &str, zones: &[Zone]) -> Result<String, String> {
    const KEEP: &str = "(island_removal_mode 0)";
    let mut tops = top_zones(prepared)?.into_iter();
    let (mut out, mut from) = (String::with_capacity(prepared.len()), 0);
    for (n, z) in zones.iter().enumerate() {
        let (a, b) = tops
            .next()
            .ok_or("the board has fewer zones than were read")?;
        let at: Vec<usize> = prepared[a..b]
            .match_indices(KEEP)
            .map(|(i, _)| a + i)
            .collect();
        match (&z.net, at.as_slice()) {
            (Some(_), [i]) => {
                out.push_str(&prepared[from..*i]);
                out.push_str("(island_removal_mode 1)");
                from = i + KEEP.len();
            }
            (None, []) => {}
            _ => {
                return Err(format!(
                    "zone {} ({} on {}) holds {} `{KEEP}`",
                    n + 1,
                    z.net.as_deref().unwrap_or("a rule area"),
                    z.layer,
                    at.len()
                ));
            }
        }
    }
    if tops.next().is_some() {
        return Err("the board has more zones than were read".to_owned());
    }
    out.push_str(&prepared[from..]);
    // the edit, read back as KiCad reads it: each fill zone, removing
    // islands before, keeps them now, and nothing else moved
    let read = self::zones(&strict::board(&out).map_err(refused)?)?;
    let want: Vec<Zone> = zones
        .iter()
        .map(|z| match (&z.net, z.mode.as_deref()) {
            (Some(_), Some("0")) => Ok(Zone {
                mode: Some("1".to_owned()),
                ..z.clone()
            }),
            (Some(_), m) => Err(format!(
                "a {} fill zone on {} has island removal mode {m:?}, not 0",
                z.net.as_deref().unwrap_or(""),
                z.layer
            )),
            (None, _) => Ok(z.clone()),
        })
        .collect::<Result<_, _>>()?;
    if read != want {
        return Err(format!("the never copy reads {read:?}, not {want:?}"));
    }
    Ok(out)
}

/// The prepared board's text with each pour keep-out its sense branches
/// derive removed and nothing else (`AET-WO-4427`): the `base` copy, the same
/// copper filled without them. A keep-out is named `sense REF.PAD`. Refused
/// unless each of `senses` names exactly one top-level rule area, and the
/// copy reads back as `zones` less those. Returns the copy and its zones.
pub fn strip(
    prepared: &str,
    zones: &[Zone],
    senses: &BTreeSet<Key>,
) -> Result<(String, Vec<Zone>), String> {
    let tree = strict::board(prepared).map_err(refused)?;
    let names: Vec<Option<String>> = tree
        .root()
        .all("zone")
        .map(|z| {
            Ok(z.one("name")
                .map_err(refused)?
                .and_then(|n| n.arg(1))
                .map(str::to_owned))
        })
        .collect::<Result<_, String>>()?;
    let tops = top_zones(prepared)?;
    if names.len() != zones.len() || tops.len() != zones.len() {
        return Err(format!(
            "the board has {} zone(s), not the {} read",
            tops.len(),
            zones.len()
        ));
    }
    let mut cut = BTreeSet::new();
    for (pin, _, _) in senses {
        let name = format!("sense {pin}");
        let at: Vec<usize> = (0..zones.len())
            .filter(|&i| zones[i].net.is_none() && names[i].as_deref() == Some(name.as_str()))
            .collect();
        match at.as_slice() {
            [i] => cut.insert(*i),
            _ => {
                return Err(format!(
                    "{} rule area(s) are named `{name}`, not 1",
                    at.len()
                ));
            }
        };
    }
    let (mut out, mut from) = (String::with_capacity(prepared.len()), 0);
    for &i in &cut {
        // the zone's whole lines: from its line's start to past its newline,
        // refused unless nothing but whitespace stands before it on its line
        // (another item there would go with it, and the read-back below
        // witnesses zones only)
        let (z, b) = tops[i];
        let a = prepared[..z].rfind('\n').map_or(0, |n| n + 1);
        if !prepared[a..z].trim().is_empty() {
            return Err(format!(
                "the rule area `{}` shares its line with other text",
                names[i].as_deref().unwrap_or_default()
            ));
        }
        let b = b + usize::from(prepared[b..].starts_with('\n'));
        out.push_str(&prepared[from..a]);
        from = b;
    }
    out.push_str(&prepared[from..]);
    let want: Vec<Zone> = (0..zones.len())
        .filter(|i| !cut.contains(i))
        .map(|i| zones[i].clone())
        .collect();
    // belt-and-suspenders: backs up the span arithmetic above, which the
    // line check already confines to whole top-level zones
    let read = self::zones(&strict::board(&out).map_err(refused)?)?;
    if read != want {
        return Err(format!("the base copy reads {read:?}, not {want:?}"));
    }
    Ok((out, want))
}

/// `AET-WO-4427` (a), ruled (C) 2026-12-26T19:00Z: each stitch's `F.Cu`
/// join, credited only from KiCad's fill as measured. A stitch is joined
/// when its centre lies strictly inside a filled polygon of its net on
/// `F.Cu`, not one KiCad marks an island, in the re-save of `check drc`'s own copy (`saved`); each that is
/// not is named, in the stitches' order.
pub fn unjoined(saved: &[saved::Zone], stitches: &[crate::route::Via]) -> Vec<String> {
    stitches
        .iter()
        .filter(|v| {
            let q = (i128::from(v.at.0), i128::from(v.at.1));
            !saved.iter().any(|z| {
                z.layer == "F.Cu"
                    && z.net.as_deref() == Some(v.net.as_str())
                    && z.fills
                        .iter()
                        .any(|f| !f.island && side(&f.points, q, 1) == Side::In)
            })
        })
        .map(|v| {
            format!(
                "stitch via ({:.3}, {:.3}) mm on `{}` is not joined on F.Cu in KiCad's fill",
                mm_of(v.at.0),
                mm_of(v.at.1),
                v.net
            )
        })
        .collect()
}

#[allow(clippy::cast_precision_loss)]
fn mm_of(nm: i64) -> f64 {
    nm as f64 / 1e6
}

/// Refuses a re-save whose zones are not the emitted board's: the same
/// count, and the same nets and layers.
pub fn matched(emitted: &[Zone], saved: &[saved::Zone], which: &str) -> Result<(), String> {
    let key = |net: &Option<String>, layer: &str| (net.clone(), layer.to_owned());
    let mut a: Vec<_> = emitted.iter().map(|z| key(&z.net, &z.layer)).collect();
    let mut b: Vec<_> = saved.iter().map(|z| key(&z.net, &z.layer)).collect();
    a.sort();
    b.sort();
    if a != b {
        return Err(format!(
            "the {which} re-save's {} zone(s) are not the emitted board's {}: {b:?} against {a:?}",
            b.len(),
            a.len()
        ));
    }
    Ok(())
}

/// Each fill's pieces by net and layer.
fn pieces(saved: &[saved::Zone]) -> BTreeMap<(String, String), Vec<&saved::Fill>> {
    let mut out: BTreeMap<_, Vec<&saved::Fill>> = BTreeMap::new();
    for z in saved {
        if let Some(net) = &z.net {
            out.entry((net.clone(), z.layer.clone()))
                .or_default()
                .extend(&z.fills);
        }
    }
    out
}

fn edges(p: &[P]) -> impl Iterator<Item = (P, P)> + '_ {
    (0..p.len()).map(move |i| (p[i], p[(i + 1) % p.len()]))
}

/// Twice the polygon's area, nm².
fn area2(p: &[P]) -> i128 {
    edges(p)
        .map(|(a, b)| i128::from(a.0) * i128::from(b.1) - i128::from(b.0) * i128::from(a.1))
        .sum::<i128>()
        .abs()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    In,
    On,
    Out,
}

/// Where `q`, in coordinates `s` times the polygon's, lies against it:
/// strictly inside (even-odd, so a fracture slit's two edges cancel), on an
/// edge, or outside.
fn side(p: &[P], q: (i128, i128), s: i128) -> Side {
    let mut inside = false;
    for (a, b) in edges(p) {
        let (ax, ay, bx, by) = (
            s * i128::from(a.0),
            s * i128::from(a.1),
            s * i128::from(b.0),
            s * i128::from(b.1),
        );
        let cross = (bx - ax) * (q.1 - ay) - (by - ay) * (q.0 - ax);
        if cross == 0
            && ax.min(bx) <= q.0
            && q.0 <= ax.max(bx)
            && ay.min(by) <= q.1
            && q.1 <= ay.max(by)
        {
            return Side::On;
        }
        if (ay > q.1) != (by > q.1) {
            // q is left of the edge's crossing of its row
            let left = (q.0 - ax) * (by - ay) < (q.1 - ay) * (bx - ax);
            if left == (by > ay) {
                inside = !inside;
            }
        }
    }
    if inside { Side::In } else { Side::Out }
}

/// The probes' scale: a probe is in coordinates `PROBE` times the polygon's.
const PROBE: i128 = 16;

/// Points strictly inside the polygon, in [`PROBE`] coordinates, lazily: on
/// rows across its widest gap between vertex rows (halfway first, then the
/// quarters, then the eighths), the middle of each inside span, widest
/// first. None for a sliver with no such point. More than one, so a probe
/// that lands on another polygon's edge (a fracture slit) can be passed by.
fn interior(p: &[P]) -> impl Iterator<Item = (i128, i128)> + '_ {
    let mut rows: Vec<i64> = p.iter().map(|q| q.1).collect();
    rows.sort_unstable();
    rows.dedup();
    let gap = rows
        .windows(2)
        .map(|w| (w[0], w[1]))
        .max_by_key(|&(a, b)| b - a);
    [8, 4, 12, 2, 6, 10, 14]
        .into_iter()
        .filter_map(move |j| {
            let (y0, y1) = gap?;
            Some(PROBE * i128::from(y0) + j * (i128::from(y1) - i128::from(y0)))
        })
        .flat_map(move |y| probes(p, y))
}

/// The middle of each inside span of row `y` ([`PROBE`] coordinates) that
/// holds a point strictly inside `p`, widest first.
fn probes(p: &[P], y: i128) -> Vec<(i128, i128)> {
    // Each crossing of the row as a fraction n / d, d > 0.
    let mut xs: Vec<(i128, i128)> = edges(p)
        .filter(|&(a, b)| (PROBE * i128::from(a.1) > y) != (PROBE * i128::from(b.1) > y))
        .map(|(a, b)| {
            let (ax, ay) = (PROBE * i128::from(a.0), PROBE * i128::from(a.1));
            let (bx, by) = (PROBE * i128::from(b.0), PROBE * i128::from(b.1));
            let (n, d) = (ax * (by - ay) + (y - ay) * (bx - ax), by - ay);
            if d < 0 { (-n, -d) } else { (n, d) }
        })
        .collect();
    xs.sort_by(|a, b| (a.0 * b.1).cmp(&(b.0 * a.1)));
    let mut spans: Vec<((i128, i128), (i128, i128))> =
        xs.as_chunks::<2>().0.iter().map(|c| (c[0], c[1])).collect();
    // Widest first: the order only picks the candidate, the test below is exact.
    let width =
        |(a, b): &((i128, i128), (i128, i128))| b.0 as f64 / b.1 as f64 - a.0 as f64 / a.1 as f64;
    spans.sort_by(|s, t| width(t).total_cmp(&width(s)));
    spans
        .into_iter()
        .filter_map(|((n1, d1), (n2, d2))| {
            let x = (n1 * d2 + n2 * d1).div_euclid(2 * d1 * d2);
            (n1 < x * d1 && x * d2 < n2 && side(p, (x, y), PROBE) == Side::In).then_some((x, y))
        })
        .collect()
}

/// A fraction n / d with d > 0.
type Frac = (i128, i128);

fn less(a: Frac, b: Frac) -> bool {
    a.0 * b.1 < b.0 * a.1
}

/// Whether the segment `a`-`b` meets the open box `r`: Liang-Barsky with
/// exact fractions, `t` in [0, 1] and every bound strict.
fn meets_box(a: P, b: P, r: Rect) -> bool {
    if r.x0 >= r.x1 || r.y0 >= r.y1 {
        return false;
    }
    let (mut lo, mut hi): (Option<Frac>, Option<Frac>) = (None, None);
    for (p, d, l, h) in [(a.0, b.0 - a.0, r.x0, r.x1), (a.1, b.1 - a.1, r.y0, r.y1)] {
        let (p, d, l, h) = (i128::from(p), i128::from(d), i128::from(l), i128::from(h));
        let (enter, leave) = match d.signum() {
            0 if l < p && p < h => continue,
            0 => return false,
            1 => ((l - p, d), (h - p, d)),
            _ => ((p - h, -d), (p - l, -d)),
        };
        lo = Some(lo.map_or(enter, |x| if less(x, enter) { enter } else { x }));
        hi = Some(hi.map_or(leave, |x| if less(leave, x) { leave } else { x }));
    }
    lo.is_none_or(|l| less(l, (1, 1)) && hi.is_none_or(|h| less(l, h)))
        && hi.is_none_or(|h| less((0, 1), h))
}

/// Whether the segment `a`-`b` meets the open disk of centre `c`, radius `r`.
fn meets_disk(a: P, b: P, c: P, r: i64) -> bool {
    let w = |p: i64, q: i64| i128::from(p) - i128::from(q);
    let (wx, wy) = (w(a.0, c.0), w(a.1, c.1));
    let (dx, dy) = (w(b.0, a.0), w(b.1, a.1));
    let (r2, dd, wd) = (
        i128::from(r) * i128::from(r),
        dx * dx + dy * dy,
        wx * dx + wy * dy,
    );
    if r <= 0 {
        return false;
    }
    if dd == 0 || wd >= 0 {
        return wx * wx + wy * wy < r2;
    }
    if -wd >= dd {
        let (ex, ey) = (w(b.0, c.0), w(b.1, c.1));
        return ex * ex + ey * ey < r2;
    }
    let cross = wx * dy - wy * dx;
    cross * cross < r2 * dd
}

/// A pad's open copper as boxes and quarter-circle corners: its box less
/// the corner radius each way, and a disk at each corner.
fn shape(pad: &Pad) -> (Vec<Rect>, Vec<(P, i64)>) {
    let r = pad.rect;
    let c = pad.corner_nm.clamp(0, (r.x1 - r.x0).min(r.y1 - r.y0) / 2);
    if c == 0 {
        return (vec![r], Vec::new());
    }
    let boxes = vec![
        Rect {
            x0: r.x0,
            y0: r.y0 + c,
            x1: r.x1,
            y1: r.y1 - c,
        },
        Rect {
            x0: r.x0 + c,
            y0: r.y0,
            x1: r.x1 - c,
            y1: r.y1,
        },
    ];
    let disks = [
        (r.x0 + c, r.y0 + c),
        (r.x1 - c, r.y0 + c),
        (r.x0 + c, r.y1 - c),
        (r.x1 - c, r.y1 - c),
    ]
    .map(|q| (q, c))
    .to_vec();
    (boxes, disks)
}

/// Whether the piece `f` overlaps the pad's copper: an edge of `f` enters it
/// (which a vertex strictly inside implies), or its centre is strictly
/// inside `f` (the pad wholly within the fill).
pub(crate) fn touches(pad: &Pad, f: &[P]) -> bool {
    let r = pad.rect;
    let (boxes, disks) = shape(pad);
    let near = |(a, b): &(P, P)| {
        a.0.max(b.0) >= r.x0 && a.0.min(b.0) <= r.x1 && a.1.max(b.1) >= r.y0 && a.1.min(b.1) <= r.y1
    };
    edges(f).filter(near).any(|(a, b)| {
        boxes.iter().any(|&q| meets_box(a, b, q))
            || disks.iter().any(|&(c, k)| meets_disk(a, b, c, k))
    }) || side(
        f,
        (
            i128::from(r.x0) + i128::from(r.x1),
            i128::from(r.y0) + i128::from(r.y1),
        ),
        2,
    ) == Side::In
}

/// One island: a piece the removing fill drops, by net and layer, its twice
/// area in nm² and the centre of its box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Island {
    pub net: String,
    pub layer: String,
    pub area2: i128,
    pub at: P,
}

/// The pieces of `never` (each zone keeping its islands) that no piece of
/// `always`, same net and layer, holds an interior point of. KiCad marks the
/// same pieces `(island yes)`: a piece the two disagree on is refused by
/// name, so each island has two witnesses.
pub fn islands(never: &[saved::Zone], always: &[saved::Zone]) -> Result<Vec<Island>, String> {
    let kept = pieces(always);
    // the removing fill removed its islands: KiCad marks none there
    if let Some(((net, layer), f)) = kept
        .iter()
        .find_map(|(k, ps)| ps.iter().find(|f| f.island).map(|f| (k, f)))
    {
        return Err(format!(
            "the removing fill keeps a {net} piece on {layer} at {:?} that KiCad marks an island",
            f.points[0]
        ));
    }
    let mut out = Vec::new();
    for ((net, layer), ps) in pieces(never) {
        let removing = kept
            .get(&(net.clone(), layer.clone()))
            .map_or(&[][..], Vec::as_slice);
        for f in ps {
            let p = f.points.as_slice();
            // a probe on a removing piece's edge (a slit) decides nothing
            let q = interior(p)
                .find(|&q| removing.iter().all(|a| side(&a.points, q, PROBE) != Side::On))
                .ok_or_else(|| {
                    format!(
                        "a {net} fill piece on {layer} at {:?} has no interior point off the removing fill's edges",
                        p[0]
                    )
                })?;
            let held = removing
                .iter()
                .any(|a| side(&a.points, q, PROBE) == Side::In);
            if held == f.island {
                return Err(format!(
                    "a {net} fill piece on {layer} at {:?}: KiCad {} it an island, and the removing fill {} it",
                    p[0],
                    if f.island { "marks" } else { "does not mark" },
                    if held { "holds" } else { "does not hold" },
                ));
            }
            if !held {
                let (xs, ys) = (p.iter().map(|q| q.0), p.iter().map(|q| q.1));
                let (x0, x1) = (xs.clone().min().unwrap_or(0), xs.max().unwrap_or(0));
                let (y0, y1) = (ys.clone().min().unwrap_or(0), ys.max().unwrap_or(0));
                out.push(Island {
                    net: net.clone(),
                    layer: layer.clone(),
                    area2: area2(p),
                    at: ((x0 + x1).div_euclid(2), (y0 + y1).div_euclid(2)),
                });
            }
        }
    }
    Ok(out)
}

/// Whether one pad on a filled net and layer touches the removing fill.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Touch {
    /// `REF.PAD`, `#2` on for a name the footprint repeats, in file order.
    pub pad: String,
    pub net: String,
    pub layer: String,
    pub yes: bool,
}

/// Each pad of each fill zone's net on its layer (a drilled pad is on every
/// layer, any other on F.Cu, the two the reader models), and whether
/// `always`'s fill touches it; by zone in net and layer order, then board
/// order. An oval pad on a filled net is refused by name.
pub fn contacts(
    tree: &strict::Tree,
    zones: &[Zone],
    always: &[saved::Zone],
) -> Result<Vec<Touch>, String> {
    let filled: BTreeSet<(String, String)> = zones
        .iter()
        .filter_map(|z| z.net.clone().map(|n| (n, z.layer.clone())))
        .collect();
    let nets: BTreeSet<&str> = filled.iter().map(|(n, _)| n.as_str()).collect();
    let mut parts = Vec::new();
    for fp in tree.root().all("footprint") {
        let part = crate::route::part(&fp)?;
        for pad in fp.all("pad") {
            let net = pad.one("net").map_err(refused)?.and_then(|n| n.arg(1));
            if pad.arg(3) == Some("oval") && net.is_some_and(|n| nets.contains(n)) {
                return Err(format!(
                    "{}.{} is an oval pad on {}, which the contact test does not model",
                    strict::shown(&part.reference),
                    strict::shown(pad.arg(1).unwrap_or("")),
                    net.unwrap_or("")
                ));
            }
        }
        // the contact test's arithmetic is exact within the saved fill's
        // bound, which a pad must keep too
        if let Some(pad) = part.pads.iter().find(|p| {
            [p.rect.x0, p.rect.y0, p.rect.x1, p.rect.y1]
                .iter()
                .any(|v| v.abs() > saved::MAX_NM)
        }) {
            return Err(format!(
                "{}.{} lies beyond {} nm, which the contact test does not model",
                strict::shown(&part.reference),
                strict::shown(&pad.number),
                saved::MAX_NM
            ));
        }
        parts.push(part);
    }
    let kept = pieces(always);
    let mut out = Vec::new();
    for (net, layer) in &filled {
        let fill = kept
            .get(&(net.clone(), layer.clone()))
            .map_or(&[][..], Vec::as_slice);
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for part in &parts {
            for pad in &part.pads {
                if pad.net.as_deref() != Some(net) || (pad.drill_nm.is_none() && layer != "F.Cu") {
                    continue;
                }
                let mut name = format!("{}.{}", part.reference, pad.number);
                let n = seen.entry(name.clone()).or_default();
                *n += 1;
                if *n > 1 {
                    name = format!("{name}#{n}");
                }
                out.push(Touch {
                    pad: name,
                    net: net.clone(),
                    layer: layer.clone(),
                    yes: fill.iter().any(|f| touches(pad, &f.points)),
                });
            }
        }
    }
    Ok(out)
}

/// The sense pins the engine derives (`route::sense::areas`), each with its
/// pad's net and its keep-out's layer: `REF.PAD`, net, layer.
pub fn senses(board: &Board, routed: &Routed) -> Result<BTreeSet<Key>, String> {
    crate::route::sense::areas(board, routed)?
        .into_iter()
        .map(|a| {
            let nets: Vec<&str> = crate::tap::pads_of(board, &a.monitor)
                .filter(|p| p.number == a.pin)
                .filter_map(|p| p.net.as_deref())
                .collect();
            match nets.as_slice() {
                [net] => Ok((
                    format!("{}.{}", a.monitor, a.pin),
                    (*net).to_owned(),
                    a.layer.name().to_owned(),
                )),
                _ => Err(format!(
                    "the sense pin {}.{} is not one pad on a net",
                    a.monitor, a.pin
                )),
            }
        })
        .collect()
}

/// nm² doubled to mm², three decimals, half up.
pub fn mm2(area2: i128) -> String {
    let t = (area2 + 1_000_000_000).div_euclid(2_000_000_000);
    format!("{}.{:03}", t.div_euclid(1000), t.rem_euclid(1000))
}

/// nm to mm, one decimal, half up.
fn mm1(nm: i64) -> String {
    let t = (nm + 50_000).div_euclid(100_000);
    let sign = if t < 0 { "-" } else { "" };
    format!("{sign}{}.{}", t.abs() / 10, t.abs() % 10)
}

/// The measured rows, as the expect file holds them after its board:
/// `mode NET LAYER MODE`, `sense REF.PAD NET LAYER`, `island NET LAYER MM2 X
/// Y`, `touch REF.PAD NET LAYER yes|no`.
pub fn rows(
    zones: &[Zone],
    senses: &BTreeSet<Key>,
    islands: &[Island],
    touches: &[Touch],
) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    for z in zones {
        if let Some(net) = &z.net {
            let mode = match z.mode.as_deref() {
                Some("0") => "always",
                Some(m) => m,
                None => "unset",
            };
            out.push(vec![
                "mode".into(),
                net.clone(),
                z.layer.clone(),
                mode.into(),
            ]);
        }
    }
    for (pad, net, layer) in senses {
        out.push(vec![
            "sense".into(),
            pad.clone(),
            net.clone(),
            layer.clone(),
        ]);
    }
    for i in islands {
        out.push(vec![
            "island".into(),
            i.net.clone(),
            i.layer.clone(),
            mm2(i.area2),
            mm1(i.at.0),
            mm1(i.at.1),
        ]);
    }
    for t in touches {
        let yes = if t.yes { "yes" } else { "no" };
        out.push(vec![
            "touch".into(),
            t.pad.clone(),
            t.net.clone(),
            t.layer.clone(),
            yes.into(),
        ]);
    }
    out
}

/// A pad or zone fact: name (or net), net (or layer), layer (or mode).
pub type Key = (String, String, String);

/// Rows as the judge compares them: modes, senses and touches as sets,
/// islands counted per net and layer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    pub modes: BTreeSet<Key>,
    pub senses: BTreeSet<Key>,
    pub touches: BTreeMap<Key, bool>,
    pub islands: BTreeMap<(String, String), usize>,
}

impl Facts {
    /// Refused by name: an unknown kind, a row of the wrong width, a touch
    /// neither `yes` nor `no`, and a pad stated twice.
    pub fn of(rows: &[Vec<String>]) -> Result<Facts, String> {
        let mut f = Facts::default();
        for r in rows {
            let key = |i: usize| (r[i].clone(), r[i + 1].clone(), r[i + 2].clone());
            match (r.first().map(String::as_str), r.len()) {
                (Some(kind @ ("mode" | "sense")), 4) => {
                    let set = if kind == "mode" {
                        &mut f.modes
                    } else {
                        &mut f.senses
                    };
                    if !set.insert(key(1)) {
                        return Err(format!("{kind} {:?} is stated twice", key(1)));
                    }
                }
                (Some("island"), 6) => {
                    *f.islands.entry((r[1].clone(), r[2].clone())).or_default() += 1
                }
                (Some("touch"), 5) => {
                    let yes = match r[4].as_str() {
                        "yes" => true,
                        "no" => false,
                        v => return Err(format!("a touch row says {v:?}, not yes or no: {r:?}")),
                    };
                    if f.touches.insert(key(1), yes).is_some() {
                        return Err(format!("pad {:?} is stated twice", key(1)));
                    }
                }
                _ => return Err(format!("an unknown row {r:?}")),
            }
        }
        Ok(f)
    }
}

/// The expect file's rows by board (`base`, `margin`, `a3`): tab-separated,
/// each prefixed by its board; blank lines and `#` comments skipped.
pub fn expect(text: &str) -> Result<BTreeMap<String, Facts>, String> {
    let mut by: BTreeMap<String, Vec<Vec<String>>> = BTreeMap::new();
    for line in text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let mut f = line.split('\t').map(str::to_owned);
        let board = f.next().unwrap_or_default();
        by.entry(board).or_default().push(f.collect());
    }
    by.into_iter()
        .map(|(b, rows)| {
            Facts::of(&rows)
                .map(|f| (b.clone(), f))
                .map_err(|e| format!("{b}: {e}"))
        })
        .collect()
}

/// What the judge found on a board it passed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Judged {
    /// The pads whose fill contact is gone: the sense pins the board derives.
    pub lost: Vec<Key>,
    /// Sense pins the base's fill never touched (a keep-out on a layer its
    /// pin is not on): nothing to lose.
    pub untouched: Vec<Key>,
    pub gained: Vec<Key>,
}

/// A map's entries as a set, so [`diff`] can name what differs.
fn pairs<K: Ord + Clone, V: Ord + Clone>(m: &BTreeMap<K, V>) -> BTreeSet<(K, V)> {
    m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
}

fn diff<T: Ord + Clone + std::fmt::Debug>(run: &BTreeSet<T>, file: &BTreeSet<T>) -> String {
    let only = |a: &BTreeSet<T>, b: &BTreeSet<T>| a.difference(b).cloned().collect::<Vec<_>>();
    format!(
        "run only {:?}, file only {:?}",
        only(run, file),
        only(file, run)
    )
}

/// `now` against the board the file states (`a3`) and the base, by the
/// rules ruled 2026-12-17T05:55Z. Every failure is named.
pub fn judge(now: &Facts, a3: &Facts, base: &Facts) -> Result<Judged, Vec<String>> {
    let mut fail = Vec::new();
    if now.modes.is_empty() {
        fail.push("the board has no fill zone".to_owned());
    }
    let off: Vec<_> = now.modes.iter().filter(|m| m.2 != "always").collect();
    if !off.is_empty() {
        fail.push(format!("fill zone(s) keeping islands: {off:?}"));
    }
    if now.senses.is_empty() {
        fail.push("the board's sense branches derive no keep-out".to_owned());
    }
    for (what, same, d) in [
        ("modes", now.modes == a3.modes, diff(&now.modes, &a3.modes)),
        (
            "senses",
            now.senses == a3.senses,
            diff(&now.senses, &a3.senses),
        ),
        (
            "touches",
            now.touches == a3.touches,
            diff(&pairs(&now.touches), &pairs(&a3.touches)),
        ),
        (
            "islands",
            now.islands == a3.islands,
            diff(&pairs(&now.islands), &pairs(&a3.islands)),
        ),
    ] {
        if !same {
            fail.push(format!(
                "{what}: the board is not the one the file states: {d}"
            ));
        }
    }
    let keys = |m: &BTreeMap<Key, bool>| m.keys().cloned().collect::<BTreeSet<_>>();
    if keys(&now.touches) != keys(&base.touches) {
        fail.push(format!(
            "the board's filled pads are not the base's: {}",
            diff(&keys(&now.touches), &keys(&base.touches))
        ));
    }
    let touched = |m: &BTreeMap<Key, bool>, k: &Key| m.get(k) == Some(&true);
    let lost: BTreeSet<Key> = base
        .touches
        .keys()
        .filter(|k| touched(&base.touches, k) && !touched(&now.touches, k))
        .cloned()
        .collect();
    // Each sense pin the board derives, on each layer its keep-out stands on
    // where the base's fill touched it.
    let named: BTreeSet<Key> = now
        .senses
        .iter()
        .filter(|k| touched(&base.touches, k))
        .cloned()
        .collect();
    if lost != named {
        fail.push(format!(
            "pads whose fill contact is gone {lost:?} are not the sense pins the board derives where the base's fill touched them {named:?}"
        ));
    }
    if !fail.is_empty() {
        return Err(fail);
    }
    Ok(Judged {
        lost: lost.into_iter().collect(),
        untouched: now.senses.difference(&named).cloned().collect(),
        gained: now
            .touches
            .keys()
            .filter(|k| touched(&now.touches, k) && !touched(&base.touches, k))
            .cloned()
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MM: i64 = 1_000_000;

    fn pad(x0: i64, y0: i64, x1: i64, y1: i64, corner_nm: i64) -> Pad {
        Pad {
            number: "1".to_owned(),
            net: Some("GND".to_owned()),
            rect: Rect { x0, y0, x1, y1 },
            corner_nm,
            drill_nm: None,
            join: None,
        }
    }

    fn square(x0: i64, y0: i64, x1: i64, y1: i64) -> Vec<P> {
        vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    }

    /// `AET-WO-4423` A3b, ruled 17:31Z: the near-misses are synthetic. On the
    /// default fill (no `.kicad_dru`) U7.9 and U5.6 stood 0.499 µm from the
    /// fill, U7.7 3.9 µm and U7.3 26.7 µm, all rect pads; under the board's
    /// rules, the fill this gate measures, all four touch it, so none is a
    /// near-miss on the board any more. The test is exact: no gap is contact,
    /// and touching the copper's edge is not contact (KiCad's overlap has area).
    #[test]
    fn a_fill_short_of_a_rect_pad_by_any_gap_does_not_touch_it_and_one_nanometre_in_does() {
        let p = pad(0, 0, MM, MM, 0);
        for gap in [499, 3_900, 26_700, 0] {
            assert!(
                !touches(&p, &square(MM + gap, -MM, 3 * MM, 2 * MM)),
                "{gap} nm"
            );
            assert!(
                !touches(&p, &square(-MM, MM + gap, 2 * MM, 3 * MM)),
                "{gap} nm below"
            );
        }
        assert!(touches(&p, &square(MM - 1, -MM, 3 * MM, 2 * MM)));
        assert!(touches(&p, &square(-MM, MM - 1, 2 * MM, 3 * MM)));
        // a pad wholly inside the fill: no edge enters it, its centre does
        assert!(touches(&p, &square(-MM, -MM, 2 * MM, 2 * MM)));
        // a fill wholly inside the pad
        assert!(touches(&p, &square(MM / 4, MM / 4, MM / 2, MM / 2)));
    }

    /// A wedge of fill whose tip is at `tip`, opening away from the pad's
    /// lower-left corner.
    fn wedge(tip: P) -> Vec<P> {
        vec![
            tip,
            (tip.0 - 3 * MM, tip.1 - MM),
            (tip.0 - MM, tip.1 - 3 * MM),
        ]
    }

    /// The corner is an exact quarter circle: fill inside the pad's box but
    /// outside the arc does not touch it, and one nanometre nearer does.
    #[test]
    fn a_rounded_corner_is_an_exact_arc() {
        // roundrect, corner 0.25 mm, centred (0.25, 0.25) mm: (0.15, 0.2) mm
        // from the centre is exactly on the arc
        let p = pad(0, 0, MM, MM, 250_000);
        let on = (250_000 - 150_000, 250_000 - 200_000);
        assert!(!touches(&p, &wedge(on)));
        assert!(touches(&p, &wedge((on.0 + 1, on.1 + 1))));
        // an edge exactly tangent to the arc at `on`, on 3x + 4y = 0.5 mm, its
        // foot inside the edge: the copper is open, so no contact; the same
        // edge 7/5 nm nearer meets it
        let tangent = |k: i64| {
            vec![
                (-300_000 + k, 350_000 + k),
                (-MM, -MM),
                (500_000 + k, -250_000 + k),
            ]
        };
        assert!(!touches(&p, &tangent(0)));
        assert!(touches(&p, &tangent(1)));
        // a square pad would be touched there
        assert!(touches(&pad(0, 0, MM, MM, 0), &wedge(on)));
        // a circle of 1 mm: (0.06, 0.06) mm is in its box, 0.622 mm from its
        // centre; (0.2, 0.2) mm is 0.424 mm from it
        let c = pad(0, 0, MM, MM, MM / 2);
        assert!(!touches(&c, &wedge((60_000, 60_000))));
        assert!(touches(&c, &wedge((200_000, 200_000))));
        // a long edge passing the circle 1 nm outside its radius, then 1 nm in
        assert!(!touches(
            &c,
            &[(-5 * MM, MM + 1), (5 * MM, MM + 1), (0, 3 * MM)]
        ));
        assert!(touches(
            &c,
            &[(-5 * MM, MM - 1), (5 * MM, MM - 1), (0, 3 * MM)]
        ));
    }

    /// A fracture slit: KiCad joins a hole to the outline by two edges on one
    /// line. Fill lies on both sides of the slit, none in the hole.
    fn slit() -> Vec<P> {
        vec![
            (0, 0),
            (5 * MM, 0),
            (5 * MM, 4 * MM),
            (4 * MM, 4 * MM),
            (4 * MM, 6 * MM),
            (6 * MM, 6 * MM),
            (6 * MM, 4 * MM),
            (5 * MM, 4 * MM),
            (5 * MM, 0),
            (10 * MM, 0),
            (10 * MM, 10 * MM),
            (0, 10 * MM),
        ]
    }

    #[test]
    fn a_fracture_slit_neither_fills_the_hole_nor_cuts_the_fill() {
        let f = slit();
        // a pad in the hole: not touched
        assert!(!touches(
            &pad(4_500_000, 4_500_000, 5_500_000, 5_500_000, 0),
            &f
        ));
        // a pad across the slit: touched
        assert!(touches(&pad(4_500_000, MM, 5_500_000, 2 * MM, 0), &f));
        // a pad beside the slit, in the fill: touched by its centre
        assert!(touches(&pad(2 * MM, MM, 3 * MM, 2 * MM, 0), &f));
        let at = |x: i64, y: i64| (i128::from(x), i128::from(y));
        assert_eq!(side(&f, at(5 * MM, 5 * MM), 1), Side::Out);
        assert_eq!(side(&f, at(5 * MM, MM), 1), Side::On);
        assert_eq!(side(&f, at(7 * MM, MM), 1), Side::In);
        assert_eq!(area2(&f), 2 * (100 - 4) * MM as i128 * MM as i128);
    }

    fn zone(net: &str, layer: &str, fills: &[(Vec<P>, bool)]) -> saved::Zone {
        saved::Zone {
            net: Some(net.to_owned()),
            layer: layer.to_owned(),
            fills: fills
                .iter()
                .map(|(points, island)| saved::Fill {
                    points: points.clone(),
                    island: *island,
                })
                .collect(),
        }
    }

    /// An island is a kept piece no removing piece holds an interior point
    /// of: a piece that grew when another net's island beside it was removed
    /// is not one (F35's 11.354 mm² row), and KiCad's own mark must agree.
    #[test]
    fn islands_are_matched_by_overlap_and_a_grown_piece_is_not_one() {
        let never = [
            zone(
                "GND",
                "F.Cu",
                &[
                    (square(0, 0, 10 * MM, 10 * MM), false),
                    (square(20 * MM, 0, 22 * MM, 2 * MM), true),
                    (slit(), false),
                ],
            ),
            zone(
                "GND_PWR",
                "F.Cu",
                &[(square(10 * MM, 0, 12 * MM, 10 * MM), true)],
            ),
        ];
        let always = [
            zone(
                "GND",
                "F.Cu",
                &[(square(0, 0, 12 * MM, 10 * MM), false), (slit(), false)],
            ),
            zone("GND_PWR", "F.Cu", &[]),
        ];
        let got = islands(&never, &always).unwrap();
        let rows: Vec<_> = got
            .iter()
            .map(|i| (i.net.as_str(), mm2(i.area2), i.at))
            .collect();
        assert_eq!(
            rows,
            [
                ("GND", "4.000".to_owned(), (21 * MM, MM)),
                ("GND_PWR", "20.000".to_owned(), (11 * MM, 5 * MM))
            ]
        );
        // KiCad and the overlap disagreeing, either way, is refused by name
        let mut marked = never.clone();
        marked[0].fills[0].island = true;
        let e = islands(&marked, &always).unwrap_err();
        assert!(
            e.contains("KiCad marks it an island, and the removing fill holds it"),
            "{e}"
        );
        let mut unmarked = never.clone();
        unmarked[0].fills[1].island = false;
        let e = islands(&unmarked, &always).unwrap_err();
        assert!(
            e.contains("does not mark it an island, and the removing fill does not hold it"),
            "{e}"
        );
        // a piece of no area has no interior point
        let flat = [zone(
            "GND",
            "F.Cu",
            &[(vec![(0, 0), (MM, 0), (2 * MM, 0)], true)],
        )];
        assert!(
            islands(&flat, &always)
                .unwrap_err()
                .contains("no interior point")
        );
    }

    /// A probe that lands on a removing piece's fracture slit decides
    /// nothing: the piece is held by copper on both sides of the slit
    /// (adversarial pass D1). A removing fill KiCad marks an island is refused.
    #[test]
    fn a_probe_on_a_slit_is_passed_by_and_a_removing_fill_keeps_no_marked_island() {
        let never = [zone(
            "GND",
            "F.Cu",
            &[(square(0, 0, 10 * MM, 10 * MM), false)],
        )];
        // the square with a hole joined to its outline along y = 5 mm, the
        // row the first probe is on
        let slit = [
            (0, 0),
            (10 * MM, 0),
            (10 * MM, 10 * MM),
            (0, 10 * MM),
            (0, 5 * MM),
            (6 * MM, 5 * MM),
            (6 * MM, 6 * MM),
            (8 * MM, 6 * MM),
            (8 * MM, 4 * MM),
            (6 * MM, 4 * MM),
            (6 * MM, 5 * MM),
            (0, 5 * MM),
        ]
        .to_vec();
        let always = [zone("GND", "F.Cu", &[(slit, false)])];
        assert_eq!(islands(&never, &always), Ok(Vec::new()));
        let marked = [zone(
            "GND",
            "F.Cu",
            &[(square(0, 0, 10 * MM, 10 * MM), true)],
        )];
        let e = islands(&never, &marked).unwrap_err();
        assert!(
            e.contains("the removing fill keeps a GND piece on F.Cu"),
            "{e}"
        );
    }

    #[test]
    fn areas_and_centres_round_half_up() {
        assert_eq!(mm2(2_000_000_000), "0.001");
        assert_eq!(mm2(999_999_999), "0.000");
        assert_eq!(mm2(1_000_000_000), "0.001");
        assert_eq!(mm2(2 * 475_431 * 1_000_000_000), "475.431");
        assert_eq!(mm1(73_349_999), "73.3");
        assert_eq!(mm1(73_350_000), "73.4");
        assert_eq!(mm1(-50_000), "0.0");
        assert_eq!(mm1(-50_001), "-0.1");
    }

    const PREPARED: &str = "(kicad_pcb\n\t(footprint \"X\"\n\t\t(zone (fill (island_removal_mode 0)))\n\t)\n\t(zone (net \"GND\") (layer \"F.Cu\") (fill (thermal_gap 0.5) (island_removal_mode 0)))\n\t(zone (layer \"F.Cu\") (name \"sense U32.1\") (keepout (copperpour not_allowed)))\n\t(zone (net \"GND\") (layer \"B.Cu\") (fill (island_removal_mode 0)))\n)\n";

    fn emitted_zones() -> Vec<Zone> {
        let z = |net: Option<&str>, layer: &str| Zone {
            net: net.map(str::to_owned),
            layer: layer.to_owned(),
            mode: net.map(|_| "0".to_owned()),
        };
        vec![
            z(Some("GND"), "F.Cu"),
            z(None, "F.Cu"),
            z(Some("GND"), "B.Cu"),
        ]
    }

    /// A footprint at (`x`, 10) mm with one front SMD pad of `shape`.
    fn board_with(shape: &str, net: &str, x: &str) -> strict::Tree {
        strict::board(&format!(
            "(kicad_pcb (footprint \"R\" (layer \"F.Cu\") (at {x} 10) \
             (property \"Reference\" \"R1\") \
             (fp_rect (start -1 -1) (end 1 1) (layer \"F.CrtYd\")) \
             (pad \"1\" smd {shape} (at 0 0) (size 1 1) (layers \"F.Cu\") (net \"{net}\"))))"
        ))
        .unwrap()
    }

    /// Contact is judged only on the pads it models: an oval pad on a filled
    /// net, and a pad beyond the saved fill's bound, are refused by name.
    #[test]
    fn contacts_refuse_by_name_a_pad_the_contact_test_does_not_model() {
        let zones = emitted_zones();
        let fill = zone(
            "GND",
            "F.Cu",
            &[(square(9 * MM, 9 * MM, 11 * MM, 11 * MM), false)],
        );
        let at = |t: &strict::Tree| contacts(t, &zones, std::slice::from_ref(&fill));
        let yes = at(&board_with("rect", "GND", "10")).unwrap();
        assert_eq!(yes.len(), 1);
        assert!(yes[0].yes && yes[0].pad == "R1.1", "{yes:?}");
        assert!(at(&board_with("oval", "VBAT", "10")).unwrap().is_empty());
        let oval = at(&board_with("oval", "GND", "10")).unwrap_err();
        assert!(oval.contains("R1.1 is an oval pad on GND"), "{oval}");
        let far = at(&board_with("rect", "GND", "1000.5")).unwrap_err();
        assert!(far.contains("R1.1 lies beyond 1000000000 nm"), "{far}");
        assert!(at(&board_with("rect", "GND", "999.4")).is_ok());
    }

    /// `AET-WO-4427`: the base copy loses exactly the keep-out each derived
    /// sense pin names, whole lines and nothing else; a pin naming none, a
    /// name held twice, or a fill zone of that name is refused by name.
    #[test]
    fn the_base_copy_strips_exactly_the_derived_sense_keep_outs() {
        let zones = emitted_zones();
        let pin = |p: &str| BTreeSet::from([(p.to_owned(), "GND".to_owned(), "F.Cu".to_owned())]);
        let (out, left) = strip(PREPARED, &zones, &pin("U32.1")).unwrap();
        assert_eq!(
            out,
            PREPARED.replace(
                "\t(zone (layer \"F.Cu\") (name \"sense U32.1\") (keepout (copperpour not_allowed)))\n",
                ""
            )
        );
        assert_eq!(left, [zones[0].clone(), zones[2].clone()]);
        // no sense pin: the copy is the board
        assert_eq!(
            strip(PREPARED, &zones, &BTreeSet::new()).unwrap().0,
            PREPARED
        );
        let none = strip(PREPARED, &zones, &pin("U33.1")).unwrap_err();
        assert!(
            none.contains("0 rule area(s) are named `sense U33.1`"),
            "{none}"
        );
        let twice = PREPARED.replace(
            "(zone (net \"GND\") (layer \"B.Cu\")",
            "(zone (layer \"B.Cu\") (name \"sense U32.1\") (keepout (copperpour not_allowed)))\n\t(zone (net \"GND\") (layer \"B.Cu\")",
        );
        let mut more = zones.clone();
        more.insert(
            2,
            Zone {
                net: None,
                layer: "B.Cu".to_owned(),
                mode: None,
            },
        );
        let e = strip(&twice, &more, &pin("U32.1")).unwrap_err();
        assert!(e.contains("2 rule area(s) are named `sense U32.1`"), "{e}");
        // a fill zone of that name is copper, not the keep-out: it stays
        let filled = PREPARED.replace(
            "(zone (net \"GND\") (layer \"F.Cu\")",
            "(zone (net \"GND\") (layer \"F.Cu\") (name \"sense U32.1\")",
        );
        let (out, left) = strip(&filled, &zones, &pin("U32.1")).unwrap();
        assert_eq!(out.matches("(name \"sense U32.1\")").count(), 1, "{out}");
        assert_eq!(left.len(), 2);
        let e = strip(PREPARED, &zones[..2], &pin("U32.1")).unwrap_err();
        assert!(e.contains("not the 2 read"), "{e}");
        // anything written before the keep-out on its line would go with
        // it: a fill zone, or an item the zones-only read-back cannot see
        for before in [
            "(island_removal_mode 0))) (zone (layer \"F.Cu\") (name",
            "(island_removal_mode 0)))\n\t(gr_line (start 0 0) (end 1 1)) (zone (layer \"F.Cu\") (name",
        ] {
            let shared = PREPARED.replace(
                "(island_removal_mode 0)))\n\t(zone (layer \"F.Cu\") (name",
                before,
            );
            assert_ne!(shared, PREPARED);
            let e = strip(&shared, &zones, &pin("U32.1")).unwrap_err();
            assert!(
                e.contains("the rule area `sense U32.1` shares its line with other text"),
                "{e}"
            );
        }
        // two derived keep-outs on one line: the second is refused, no panic
        let pair = PREPARED.replace(
            "(name \"sense U32.1\") (keepout (copperpour not_allowed)))",
            "(name \"sense U32.1\") (keepout (copperpour not_allowed))) (zone (layer \"F.Cu\") (name \"sense U33.1\") (keepout (copperpour not_allowed)))",
        );
        let mut two = zones.clone();
        two.insert(2, zones[1].clone());
        let mut pins = pin("U32.1");
        pins.extend(pin("U33.1"));
        let e = strip(&pair, &two, &pins).unwrap_err();
        assert!(e.contains("`sense U33.1` shares its line"), "{e}");
    }

    /// `AET-WO-4427` (a), ruled (C): a stitch is joined only strictly inside
    /// a fill of its net on `F.Cu` as KiCad saved it; outside it, on its
    /// edge, in a fill KiCad marks an island, or in a fill of another net
    /// or layer, it is named.
    #[test]
    fn a_stitch_is_joined_only_inside_its_nets_f_cu_fill_as_saved() {
        let square = |net: &str, layer: &str| saved::Zone {
            net: Some(net.to_owned()),
            layer: layer.to_owned(),
            fills: vec![saved::Fill {
                points: vec![
                    (0, 0),
                    (10_000_000, 0),
                    (10_000_000, 10_000_000),
                    (0, 10_000_000),
                ],
                island: false,
            }],
        };
        let via = |x: i64, y: i64| crate::route::Via {
            net: "GND".to_owned(),
            at: (x, y),
        };
        let fill = [square("GND", "F.Cu")];
        assert!(unjoined(&fill, &[via(5_000_000, 5_000_000)]).is_empty());
        assert_eq!(
            unjoined(
                &fill,
                &[via(5_000_000, 5_000_000), via(12_000_000, 5_000_000)]
            ),
            ["stitch via (12.000, 5.000) mm on `GND` is not joined on F.Cu in KiCad's fill"]
        );
        assert_eq!(unjoined(&fill, &[via(10_000_000, 5_000_000)]).len(), 1);
        let mut island = square("GND", "F.Cu");
        island.fills[0].island = true;
        assert_eq!(unjoined(&[island], &[via(5_000_000, 5_000_000)]).len(), 1);
        for other in [square("VDD_3V3", "F.Cu"), square("GND", "B.Cu")] {
            assert_eq!(unjoined(&[other], &[via(5_000_000, 5_000_000)]).len(), 1);
        }
    }

    /// The never copy changes exactly the top-level fill zones' setting: a
    /// footprint's rule area keeps its own, and a count that differs from the
    /// zones read is refused.
    #[test]
    fn the_never_copy_keeps_islands_in_the_top_level_fill_zones_alone() {
        let zones = emitted_zones();
        let out = never(PREPARED, &zones).unwrap();
        assert_eq!(
            out,
            PREPARED
                .replace(
                    "(thermal_gap 0.5) (island_removal_mode 0)",
                    "(thermal_gap 0.5) (island_removal_mode 1)"
                )
                .replace(
                    "\"B.Cu\") (fill (island_removal_mode 0)",
                    "\"B.Cu\") (fill (island_removal_mode 1)"
                )
        );
        assert_eq!(
            out.matches("(island_removal_mode 0)").count(),
            1,
            "the footprint's"
        );
        let fewer = never(PREPARED, &zones[..2]).unwrap_err();
        assert!(fewer.contains("more zones than were read"), "{fewer}");
        let mut more = zones.clone();
        more.push(zones[0].clone());
        assert!(never(PREPARED, &more).unwrap_err().contains("fewer zones"));
        let unset = PREPARED.replace("(fill (island_removal_mode 0)))\n)", "(fill))\n)");
        assert!(
            never(&unset, &zones)
                .unwrap_err()
                .contains("zone 3 (GND on B.Cu) holds 0")
        );
        let ruled = PREPARED.replace(
            "(copperpour not_allowed)",
            "(copperpour not_allowed) (island_removal_mode 0)",
        );
        assert!(
            never(&ruled, &zones)
                .unwrap_err()
                .contains("zone 2 (a rule area on F.Cu) holds 1")
        );
        // the text edit is witnessed by the board read back: a decoy the text
        // matches beside a setting written otherwise is refused, as is a fill
        // zone the emitted board did not write removing islands
        let decoy = PREPARED.replace(
            "(fill (thermal_gap 0.5) (island_removal_mode 0))",
            "(name \"(island_removal_mode 0)\") (fill (thermal_gap 0.5) (island_removal_mode  0))",
        );
        let e = never(&decoy, &zones).unwrap_err();
        assert!(e.contains("the never copy reads"), "{e}");
        let mut kept = zones.clone();
        kept[2].mode = Some("1".to_owned());
        let e = never(PREPARED, &kept).unwrap_err();
        assert!(
            e.contains("GND fill zone on B.Cu has island removal mode Some(\"1\")"),
            "{e}"
        );
    }

    #[test]
    fn a_re_save_whose_zones_are_not_the_emitted_board_s_is_refused() {
        let zones = emitted_zones();
        let saved = |nets: &[(Option<&str>, &str)]| -> Vec<saved::Zone> {
            nets.iter()
                .map(|(n, l)| saved::Zone {
                    net: n.map(str::to_owned),
                    layer: (*l).to_owned(),
                    fills: Vec::new(),
                })
                .collect()
        };
        let same = saved(&[(Some("GND"), "B.Cu"), (Some("GND"), "F.Cu"), (None, "F.Cu")]);
        matched(&zones, &same, "always").unwrap();
        for wrong in [
            saved(&[(Some("GND"), "B.Cu"), (Some("GND"), "F.Cu")]),
            saved(&[
                (Some("GND"), "B.Cu"),
                (Some("GND"), "In1.Cu"),
                (None, "F.Cu"),
            ]),
            saved(&[
                (Some("GND"), "B.Cu"),
                (Some("GND_PWR"), "F.Cu"),
                (None, "F.Cu"),
            ]),
            saved(&[
                (Some("GND"), "B.Cu"),
                (Some("GND"), "F.Cu"),
                (None, "F.Cu"),
                (None, "F.Cu"),
            ]),
        ] {
            assert!(
                matched(&zones, &wrong, "never")
                    .unwrap_err()
                    .contains("the never re-save's")
            );
        }
    }
}
