//! The fabrication judges (`AET-WO-4434`, audit V6; ruled
//! 2026-12-30T00:30Z): the bytes `fab` exports after the gates, read back
//! and compared with the board the gates judged, before any package is
//! written.
//!
//! - **Paste and mask** (each side): every pad whose `layers` carry the
//!   layer has exactly one opening, a flash at the pad's centre, of the
//!   pad's extent and corner radius, inside the pad's footprint's
//!   `%TO.C`; no other flash, and no draw, arc or region.
//! - **Silkscreen** (each side): every stroke, arc and region is clear of
//!   every opening on that side's mask, which the mask judge has matched to
//!   a pad. **It is one-way:** it is not a comparison with the board's
//!   silkscreen, so an empty silk file, or one missing a pin-1 mark,
//!   passes. Comparing the silk with the board would need KiCad's text
//!   rendering, a second derivation (ruled: clear of openings only).
//! - **Position file**: one row per footprint not excluded from position
//!   files, its reference, value, package, position (KiCad prints Y
//!   negated), rotation and side the footprint's.
//! - **JLCPCB placement file**: one row per such footprint not marked
//!   `dnp`, its position, layer and rotation the footprint's, in the
//!   board's own frame. It catches a moved, turned or missing part; it does
//!   not catch a polarised part whose library frame differs from JLCPCB's,
//!   which stays with the library-frame offset (`roadmap.md` §7.1).
//!
//! **Fail closed, never modelled** (ruled R2): a nonzero mask or paste
//! margin or ratio, at the pad, the footprint or the board's setup, a pad or
//! footprint angle that is not a right angle, a pad shape other than a
//! rectangle, a rounded rectangle or a circle, a chamfer, a padstack, a
//! footprint on the bottom, and an aperture other than C, R or `RoundRect`
//! ([`crate::gerber`]) are refused by name.
//!
//! The board is read from the strict tree `fab` already holds (ruled R3): a
//! footprint's origin, angle, value, `attr` and each pad's layers.

use std::collections::BTreeMap;

use crate::gerber::{Flash, Gerber, Point, Shape};
use crate::strict::{self, Tree};

/// What the manifest says each judge judged (`MANIFEST.json`'s `judged`).
pub const OPENINGS: &str = "one opening per pad whose layers carry this layer, at the pad's centre, of its extent and corner radius, in its footprint; no other mark";
/// The silk judge's text, as ruled: never "silk equals the board".
pub const SILK: &str = "silk clear of every pad opening";
pub const POSITION: &str = "one row per footprint not excluded from position files: reference, value, package, position, rotation and side the footprint's";
pub const PLACEMENT: &str = "one row per footprint the position file places and the board fits (not dnp): position, layer and rotation the footprint's, in the board's frame (no library-frame offset)";

/// The margins KiCad adds to an opening, by where they are set: any that is
/// not 0 is refused, never modelled (R2). The setup's `solder_mask_min_width`
/// merges openings closer than it, so it is refused with them.
const SETUP: [&str; 4] = [
    "pad_to_mask_clearance",
    "pad_to_paste_clearance",
    "pad_to_paste_clearance_ratio",
    "solder_mask_min_width",
];
const MARGINS: [&str; 4] = [
    "solder_mask_margin",
    "solder_paste_margin",
    "solder_paste_margin_ratio",
    "solder_paste_ratio",
];

/// One pad that has an opening on some mask or paste layer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pad {
    pub number: String,
    pub at: Point,
    pub shape: Shape,
    pub layers: Vec<String>,
}

/// A placed footprint, as the judges compare it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Footprint {
    pub reference: String,
    pub value: String,
    /// The footprint's name without its library.
    pub package: String,
    pub origin: Point,
    /// 0, 90, 180 or 270 degrees ([`crate::route::angle`]).
    pub angle: u16,
    pub attrs: Vec<String>,
    pub pads: Vec<Pad>,
}

impl Footprint {
    fn placed(&self) -> bool {
        !self.attrs.iter().any(|a| a == "exclude_from_pos_files")
    }
    fn fitted(&self) -> bool {
        self.placed() && !self.attrs.iter().any(|a| a == "dnp")
    }
}

use crate::route::{one, xy_of as xy};

/// Refuses any of `keys` set to other than 0 on `node`.
fn zero(node: &strict::Node<'_>, keys: &[&str], what: &str) -> Result<(), String> {
    for key in keys {
        if let Some(n) = one(node, key)?
            && strict::number(&n, 1) != Some(0)
        {
            return Err(format!(
                "not judged: {what} sets `{key}` {}, and no margin is modelled",
                strict::echo(n.arg(1).unwrap_or(""))
            ));
        }
    }
    Ok(())
}

/// Whether a pad's `layers` carry `layer` (`F.Mask`), by name or by KiCad's
/// `*.Mask` for both sides.
fn carries(layers: &[String], layer: &str) -> bool {
    let kind = layer.split_once('.').map_or("", |(_, k)| k);
    layers
        .iter()
        .any(|l| l == layer || *l == format!("*.{kind}"))
}

const OPENING_LAYERS: [&str; 6] = [
    "F.Mask", "B.Mask", "*.Mask", "F.Paste", "B.Paste", "*.Paste",
];

/// Every footprint of the board, as the judges compare it.
pub fn footprints(tree: &Tree) -> Result<Vec<Footprint>, String> {
    let board = tree.root();
    if let Some(setup) = one(&board, "setup")? {
        zero(&setup, &SETUP, "the board's setup")?;
    }
    board.all("footprint").map(|fp| footprint(&fp)).collect()
}

fn footprint(fp: &strict::Node<'_>) -> Result<Footprint, String> {
    let reference = fp
        .field("Reference")
        .map_err(|e| e.to_string())?
        .ok_or("a footprint has no reference")?
        .to_owned();
    if reference.is_empty() {
        return Err("a footprint's reference is empty".to_owned());
    }
    let named = strict::shown(&reference).into_owned();
    let value = fp
        .field("Value")
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("{named} has no value"))?
        .to_owned();
    let package = fp
        .arg(1)
        .map(|id| id.split_once(':').map_or(id, |(_, n)| n).to_owned())
        .ok_or_else(|| format!("{named} names no footprint"))?;
    if one(fp, "layer")?.and_then(|l| l.arg(1)) != Some("F.Cu") {
        return Err(format!("not judged: {named} is not on the front"));
    }
    let at = one(fp, "at")?;
    let angle = crate::route::angle(at.as_ref().and_then(|a| a.arg(3))).ok_or_else(|| {
        format!(
            "not judged: {named} is at angle {}",
            strict::echo(at.as_ref().and_then(|a| a.arg(3)).unwrap_or(""))
        )
    })?;
    let origin = xy(at, &named)?;
    zero(fp, &MARGINS, &named)?;
    let attrs = one(fp, "attr")?
        .map(|a| a.texts().map(str::to_owned).collect())
        .unwrap_or_default();
    let mut pads = Vec::new();
    for pad in fp.all("pad") {
        let number = pad.arg(1).unwrap_or("").to_owned();
        let what = format!("{named} pad {}", strict::shown(&number));
        let layers: Vec<String> = one(&pad, "layers")?
            .map(|l| l.texts().map(str::to_owned).collect())
            .ok_or_else(|| format!("{what} names no layers"))?;
        if layers.iter().any(|l| l.contains("SilkS")) {
            return Err(format!("not judged: {what} is on a silkscreen"));
        }
        if !layers.iter().any(|l| OPENING_LAYERS.contains(&l.as_str())) {
            continue;
        }
        zero(&pad, &MARGINS, &what)?;
        for unmodelled in ["padstack", "chamfer", "chamfer_ratio"] {
            if one(&pad, unmodelled)?.is_some() {
                return Err(format!("not judged: {what} has `{unmodelled}`"));
            }
        }
        let pat = one(&pad, "at")?;
        let turn = pat.as_ref().and_then(|a| a.arg(3));
        let (mut w, mut h) = xy(one(&pad, "size")?, &what)?;
        match crate::route::angle(turn) {
            Some(0 | 180) => {}
            Some(_) => std::mem::swap(&mut w, &mut h),
            None => {
                return Err(format!(
                    "not judged: {what} is at angle {}, not a multiple of 90 degrees",
                    strict::echo(turn.unwrap_or(""))
                ));
            }
        }
        let corner = match pad.arg(3) {
            Some("rect") => 0,
            Some("roundrect") => {
                let ratio = one(&pad, "roundrect_rratio")?
                    .and_then(|r| strict::number(&r, 1))
                    .ok_or_else(|| format!("{what}: no `roundrect_rratio`"))?;
                // KiCad rounds the radius to the nearest nanometre
                // (`KiROUND`), as its Gerber states it: J2's mounting pad,
                // 1.2 mm at ratio 0.208333, plots 0.25 mm, not 0.249999.
                (w.min(h) * ratio.clamp(0, 500_000) + 500_000) / 1_000_000
            }
            Some("circle") if w == h => w / 2,
            other => {
                return Err(format!(
                    "not judged: {what} has shape {}",
                    strict::echo(other.unwrap_or(""))
                ));
            }
        };
        let (px, py) = crate::route::rotate(angle, xy(pat, &what)?);
        pads.push(Pad {
            number,
            at: (origin.0 + px, origin.1 + py),
            shape: Shape { w, h, corner },
            layers,
        });
    }
    Ok(Footprint {
        reference,
        value,
        package,
        origin,
        angle,
        attrs,
        pads,
    })
}

fn mm(nm: i64) -> String {
    crate::sexpr::mm(nm)
}

fn shown(at: Point, s: Shape) -> String {
    format!(
        "at ({}, {}) mm, {} × {} mm, corner {} mm",
        mm(at.0),
        mm(at.1),
        mm(s.w),
        mm(s.h),
        mm(s.corner)
    )
}

/// What each side's files are, by `%TF.FileFunction` (measured).
/// The polarity KiCad 10.0.7 states for `layer`'s file (measured): the
/// mask's openings are plotted negative, paste and silk positive.
fn polarity(layer: &str) -> &'static str {
    if layer.ends_with(".Mask") {
        "Negative"
    } else {
        "Positive"
    }
}

fn function(layer: &str) -> Result<&'static str, String> {
    match layer {
        "F.Mask" => Ok("Soldermask,Top"),
        "B.Mask" => Ok("Soldermask,Bot"),
        "F.Paste" => Ok("Paste,Top"),
        "B.Paste" => Ok("Paste,Bot"),
        "F.SilkS" => Ok("Legend,Top"),
        "B.SilkS" => Ok("Legend,Bot"),
        _ => Err(format!("no judge reads the {layer} Gerber")),
    }
}

/// The paste or mask judge for `layer` (`F.Mask`, `B.Paste`, …): every pad
/// that carries it has its one opening and no other mark is on the file.
pub fn openings(fps: &[Footprint], layer: &str, file: &Gerber) -> Result<(), String> {
    let want = function(layer)?;
    if file.function != want {
        return Err(format!(
            "the {layer} Gerber is `{}`, not `{want}`",
            file.function
        ));
    }
    if file.polarity != polarity(layer) {
        return Err(format!(
            "the {layer} Gerber's polarity is `{}`, not `{}`",
            file.polarity,
            polarity(layer)
        ));
    }
    if !(file.strokes.is_empty() && file.arcs.is_empty() && file.regions.is_empty()) {
        return Err(format!(
            "the {layer} Gerber draws {} strokes, {} arcs and {} regions, where only pads' openings belong",
            file.strokes.len(),
            file.arcs.len(),
            file.regions.len()
        ));
    }
    type Key<'a> = (&'a str, Point, Shape);
    let mut want: BTreeMap<Key<'_>, Vec<&str>> = BTreeMap::new();
    for fp in fps {
        for p in fp.pads.iter().filter(|p| carries(&p.layers, layer)) {
            want.entry((fp.reference.as_str(), p.at, p.shape))
                .or_default()
                .push(&p.number);
        }
    }
    let mut got: BTreeMap<Key<'_>, usize> = BTreeMap::new();
    for f in &file.flashes {
        *got.entry((f.component.as_deref().unwrap_or(""), f.at, f.shape))
            .or_default() += 1;
    }
    for (key, pads) in &want {
        let n = got.get(key).copied().unwrap_or(0);
        if n < pads.len() {
            return Err(format!(
                "the {layer} Gerber has no opening for {} pad {} {}",
                strict::shown(key.0),
                strict::shown(pads[n]),
                shown(key.1, key.2)
            ));
        }
    }
    for (key, n) in &got {
        if *n > want.get(key).map_or(0, Vec::len) {
            return Err(format!(
                "the {layer} Gerber has an opening {} in footprint {} that matches no pad",
                shown(key.1, key.2),
                strict::shown(if key.0.is_empty() { "(none)" } else { key.0 })
            ));
        }
    }
    Ok(())
}

/// A silk mark, as the silk judge measures it: a segment and the half
/// width it is drawn with.
type Mark = (Point, Point, i64);

/// An arc as chords, each widened by its sagitta so that the chord's
/// stroke holds the arc's (ruled: a chord plus a sagitta bound, erring
/// toward refusing). Each chord spans at most 22.5 degrees; its sagitta
/// `r (1 − cos(φ/2))` is taken in floating point, then 2 nm are added for
/// the rounding of every chord's ends to whole nanometres and the
/// difference of the arc's two radii.
fn chords(a: &crate::gerber::Arc) -> Vec<Mark> {
    let (cx, cy) = (a.centre.0 as f64, a.centre.1 as f64);
    let radius = |p: Point| ((p.0 as f64 - cx).powi(2) + (p.1 as f64 - cy).powi(2)).sqrt();
    let (ra, rb) = (radius(a.a), radius(a.b));
    let r = ra.max(rb);
    let ta = (a.a.1 as f64 - cy).atan2(a.a.0 as f64 - cx);
    let tb = (a.b.1 as f64 - cy).atan2(a.b.0 as f64 - cx);
    let turn = std::f64::consts::TAU;
    let mut sweep = if a.ccw { tb - ta } else { ta - tb }.rem_euclid(turn);
    if a.a == a.b {
        sweep = turn;
    }
    let sweep = if a.ccw { sweep } else { -sweep };
    let pieces = (sweep.abs() / (turn / 16.0)).ceil().max(1.0) as usize;
    let phi = sweep.abs() / pieces as f64;
    let sagitta = (r * (1.0 - (phi / 2.0).cos()) + (ra - rb).abs()).ceil() as i64 + 2;
    let half = (a.width + 1) / 2 + sagitta;
    let point = |k: usize| -> Point {
        match k {
            0 => a.a,
            k if k == pieces => a.b,
            k => {
                let t = ta + sweep * k as f64 / pieces as f64;
                (
                    (cx + r * t.cos()).round() as i64,
                    (cy + r * t.sin()).round() as i64,
                )
            }
        }
    };
    (0..pieces)
        .map(|k| (point(k), point(k + 1), half))
        .collect()
}

fn cross(o: Point, a: Point, b: Point) -> i128 {
    (a.0 - o.0) as i128 * (b.1 - o.1) as i128 - (a.1 - o.1) as i128 * (b.0 - o.0) as i128
}

/// Whether segments `ab` and `cd` meet (exact, endpoints included).
fn crosses(a: Point, b: Point, c: Point, d: Point) -> bool {
    let (d1, d2, d3, d4) = (
        cross(c, d, a),
        cross(c, d, b),
        cross(a, b, c),
        cross(a, b, d),
    );
    let on = |p: Point, q: Point, r: Point| {
        p.0.min(q.0) <= r.0 && r.0 <= p.0.max(q.0) && p.1.min(q.1) <= r.1 && r.1 <= p.1.max(q.1)
    };
    ((d1 > 0) != (d2 > 0) && (d3 > 0) != (d4 > 0) && d1 != 0 && d2 != 0 && d3 != 0 && d4 != 0)
        || (d1 == 0 && on(c, d, a))
        || (d2 == 0 && on(c, d, b))
        || (d3 == 0 && on(a, b, c))
        || (d4 == 0 && on(a, b, d))
}

/// The square of the distance from `p` to the box `[x0, x1] × [y0, y1]`.
fn to_box(p: Point, (x0, y0, x1, y1): (i64, i64, i64, i64)) -> i128 {
    let dx = (x0 - p.0).max(p.0 - x1).max(0) as i128;
    let dy = (y0 - p.1).max(p.1 - y1).max(0) as i128;
    dx * dx + dy * dy
}

/// Whether the distance from `p` to segment `ab` is below `reach` (exact).
fn near_segment(p: Point, a: Point, b: Point, reach: i64) -> bool {
    let r2 = reach as i128 * reach as i128;
    let d = ((b.0 - a.0) as i128, (b.1 - a.1) as i128);
    let v = ((p.0 - a.0) as i128, (p.1 - a.1) as i128);
    let dot = v.0 * d.0 + v.1 * d.1;
    let len2 = d.0 * d.0 + d.1 * d.1;
    if dot <= 0 || len2 == 0 {
        v.0 * v.0 + v.1 * v.1 < r2
    } else if dot >= len2 {
        let w = ((p.0 - b.0) as i128, (p.1 - b.1) as i128);
        w.0 * w.0 + w.1 * w.1 < r2
    } else {
        let c = v.0 * d.1 - v.1 * d.0;
        c * c < r2 * len2
    }
}

/// Whether a segment drawn `half` wide comes within `corner` of the box
/// (the opening's rounded rectangle, less its corner), so the two overlap:
/// exact, in integers.
fn meets((a, b, half): Mark, inner: (i64, i64, i64, i64), corner: i64) -> bool {
    let reach = half + corner;
    let (x0, y0, x1, y1) = inner;
    if a.0.max(b.0) + reach < x0 || a.0.min(b.0) - reach > x1 {
        return false;
    }
    if a.1.max(b.1) + reach < y0 || a.1.min(b.1) - reach > y1 {
        return false;
    }
    let r2 = reach as i128 * reach as i128;
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let inside = |p: Point| x0 <= p.0 && p.0 <= x1 && y0 <= p.1 && p.1 <= y1;
    // An end inside the box (a region's edge, drawn 0 wide, has no reach
    // to meet it by): each edge's start is the end of the one before.
    inside(b)
        || (0..4).any(|i| crosses(a, b, corners[i], corners[(i + 1) % 4]))
        || to_box(a, inner) < r2
        || to_box(b, inner) < r2
        || corners.iter().any(|c| near_segment(*c, a, b, reach))
}

/// Whether `p` is inside the closed contour `poly` by its winding number,
/// exact: nonzero is inside. That holds every point even-odd fills, and on
/// a contour that overlaps itself, also those a nonzero viewer fills
/// (adversarial pass), so the judge errs toward refusing.
fn within(p: Point, poly: &[Point]) -> bool {
    let mut winding = 0i64;
    for w in poly.windows(2) {
        let (a, b) = (w[0], w[1]);
        // Which side of a→b `p` is on: positive to the left.
        let side =
            (b.0 - a.0) as i128 * (p.1 - a.1) as i128 - (p.0 - a.0) as i128 * (b.1 - a.1) as i128;
        if a.1 <= p.1 {
            if b.1 > p.1 && side > 0 {
                winding += 1;
            }
        } else if b.1 <= p.1 && side < 0 {
            winding -= 1;
        }
    }
    winding != 0
}

/// The silk judge for `layer` (`F.SilkS`, `B.SilkS`): every stroke, arc and
/// region clear of every opening `mask` holds (that side's mask file, which
/// [`openings`] has matched to pads). One-way; see [the module](self).
pub fn silk(layer: &str, file: &Gerber, mask: &[Flash]) -> Result<(), String> {
    let want = function(layer)?;
    if file.function != want {
        return Err(format!(
            "the {layer} Gerber is `{}`, not `{want}`",
            file.function
        ));
    }
    if file.polarity != polarity(layer) {
        return Err(format!(
            "the {layer} Gerber's polarity is `{}`, not `{}`",
            file.polarity,
            polarity(layer)
        ));
    }
    if !file.flashes.is_empty() {
        return Err(format!(
            "not judged: the {layer} Gerber flashes {} apertures",
            file.flashes.len()
        ));
    }
    let mut marks: Vec<(Mark, &str)> = file
        .strokes
        .iter()
        .map(|s| ((s.a, s.b, (s.width + 1) / 2), "a stroke"))
        .collect();
    for a in &file.arcs {
        marks.extend(chords(a).into_iter().map(|m| (m, "an arc's chord")));
    }
    for r in &file.regions {
        marks.extend(r.windows(2).map(|w| ((w[0], w[1], 0), "a region's edge")));
    }
    for f in mask {
        // The opening as a box less its corner, each half size rounded up
        // so the box errs toward refusing.
        let (hw, hh) = ((f.shape.w + 1) / 2, (f.shape.h + 1) / 2);
        let inner = (
            f.at.0 - (hw - f.shape.corner),
            f.at.1 - (hh - f.shape.corner),
            f.at.0 + (hw - f.shape.corner),
            f.at.1 + (hh - f.shape.corner),
        );
        let named = || {
            format!(
                "{} {}",
                strict::shown(f.component.as_deref().unwrap_or("(none)")),
                shown(f.at, f.shape)
            )
        };
        if let Some(((a, b, _), what)) =
            marks.iter().find(|(m, _)| meets(*m, inner, f.shape.corner))
        {
            return Err(format!(
                "the {layer} Gerber's {what} from ({}, {}) to ({}, {}) mm meets the pad opening of {}",
                mm(a.0),
                mm(a.1),
                mm(b.0),
                mm(b.1),
                named()
            ));
        }
        if file.regions.iter().any(|r| within(f.at, r)) {
            return Err(format!(
                "the {layer} Gerber has a region over the pad opening of {}",
                named()
            ));
        }
    }
    Ok(())
}

/// A rotation as KiCad or the JLCPCB file prints it, normalised to whole
/// degrees 0 to 359 ([`crate::fab::rotation`]), against a footprint's.
fn turned(printed: &str, angle: u16) -> bool {
    crate::fab::rotation(printed).as_deref() == Some(angle.to_string().as_str())
}

/// The position file's judge: one row per footprint not excluded from
/// position files, each field the footprint's.
pub fn position(fps: &[Footprint], pos: &[u8]) -> Result<(), String> {
    let rows = crate::fab::placement(pos).map_err(|e| format!("the position file: {e}"))?;
    let mut by: BTreeMap<&str, &crate::fab::Placed<'_>> = BTreeMap::new();
    for r in &rows {
        if by.insert(r.reference, r).is_some() {
            return Err(format!(
                "the position file names {} twice",
                strict::shown(r.reference)
            ));
        }
    }
    for fp in fps.iter().filter(|f| f.placed()) {
        let named = strict::shown(&fp.reference);
        let r = by
            .remove(fp.reference.as_str())
            .ok_or_else(|| format!("the position file has no row for {named}"))?;
        let differs = |what: &str, row: &str, board: String| {
            Err(format!(
                "the position file's {named} has {what} {}, the board's {}",
                strict::shown(row),
                strict::shown(&board)
            ))
        };
        if r.value != fp.value {
            return differs("value", r.value, fp.value.clone());
        }
        if r.package != fp.package {
            return differs("package", r.package, fp.package.clone());
        }
        if crate::sexpr::nm(r.x) != Some(fp.origin.0) {
            return differs("x", r.x, mm(fp.origin.0));
        }
        if crate::sexpr::nm(r.y) != Some(-fp.origin.1) {
            return differs("y", r.y, mm(-fp.origin.1));
        }
        if !turned(r.rotation, fp.angle) {
            return differs("rotation", r.rotation, fp.angle.to_string());
        }
        if r.side != "top" {
            return differs("side", r.side, "top".to_owned());
        }
    }
    if let Some(extra) = by.keys().next() {
        return Err(format!(
            "the position file's row {} is no footprint the board places",
            strict::shown(extra)
        ));
    }
    Ok(())
}

/// The JLCPCB placement file's judge: one row per fitted, placed footprint
/// (`dnp` ones are in neither JLCPCB file, `AET-WO-4300j` D7), its
/// position, layer `T` and rotation the footprint's.
pub fn placement(fps: &[Footprint], cpl: &[u8]) -> Result<(), String> {
    let text = std::str::from_utf8(cpl).map_err(|_| "the JLCPCB placement file is not UTF-8")?;
    let body = text
        .strip_prefix(crate::fab::JLCPCB_CPL_HEADER)
        .and_then(|b| b.strip_prefix("\r\n"))
        .ok_or("the JLCPCB placement file's header is not the one `fab` writes")?;
    let mut want: BTreeMap<&str, &Footprint> = fps
        .iter()
        .filter(|f| f.fitted())
        .map(|f| (f.reference.as_str(), f))
        .collect();
    let rows = body
        .strip_suffix("\r\n")
        .map_or(Vec::new(), |b| b.split("\r\n").collect());
    if !body.is_empty() && !body.ends_with("\r\n") {
        return Err("the JLCPCB placement file's last row has no CRLF".to_owned());
    }
    for row in rows {
        let bad = || {
            format!(
                "the JLCPCB placement file's row `{}` is not `fab`'s",
                strict::shown(row)
            )
        };
        let rest = row.strip_prefix('"').ok_or_else(bad)?;
        let (reference, rest) = rest.split_once("\",").ok_or_else(bad)?;
        let f: Vec<&str> = rest.split(',').collect();
        let [x, y, layer, rotation] = f.as_slice() else {
            return Err(bad());
        };
        if reference.contains('"') {
            return Err(bad());
        }
        let named = strict::shown(reference);
        let fp = want
            .remove(reference)
            .ok_or_else(|| format!("the JLCPCB placement file's {named} is no fitted footprint the board places, or is there twice"))?;
        let at = |s: &str| s.strip_suffix("mm").and_then(crate::sexpr::nm);
        if at(x) != Some(fp.origin.0) || at(y) != Some(-fp.origin.1) {
            return Err(format!(
                "the JLCPCB placement file puts {named} at ({x}, {y}), the board at ({} mm, {} mm)",
                mm(fp.origin.0),
                mm(-fp.origin.1)
            ));
        }
        if *layer != "T" {
            return Err(format!(
                "the JLCPCB placement file puts {named} on layer {}",
                strict::shown(layer)
            ));
        }
        if *rotation != fp.angle.to_string() {
            return Err(format!(
                "the JLCPCB placement file turns {named} {}, the board {}",
                strict::shown(rotation),
                fp.angle
            ));
        }
    }
    if let Some(missing) = want.keys().next() {
        return Err(format!(
            "the JLCPCB placement file has no row for {}",
            strict::shown(missing)
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gerber::{Flash, Shape};

    /// A front silkscreen as KiCad 10.0.7 writes one, its pen 0.1 mm
    /// (half 50 µm), around `body`.
    fn legend(body: &str) -> crate::gerber::Gerber {
        let text = format!(
            "%TF.GenerationSoftware,KiCad,Pcbnew,10.0.7*%\n%TF.FileFunction,Legend,Top*%\n%TF.FilePolarity,Positive*%\n%FSLAX46Y46*%\n%MOMM*%\n%LPD*%\nG01*\n%ADD10C,0.100000*%\nD10*\n{body}M02*\n"
        );
        crate::gerber::read(text.as_bytes()).unwrap()
    }

    /// One opening of U1, at the origin, `w` square, its corner `corner`.
    fn opening(w: i64, corner: i64) -> [Flash; 1] {
        [Flash {
            at: (0, 0),
            shape: Shape { w, h: w, corner },
            component: Some("U1".to_owned()),
        }]
    }

    /// `AET-WO-4434` R3: each way a silk mark meets an opening is found, in
    /// exact integers, the arc's chord grown by its sagitta; in the board's
    /// frame (each Gerber Y below is the board's negated).
    #[test]
    fn silk_meets_an_opening_by_every_side_corner_and_bulge() {
        let mm1 = opening(1_000_000, 0);
        let refused = |body: &str, mask: &[Flash]| {
            let e = silk("F.SilkS", &legend(body), mask).unwrap_err();
            assert!(
                e.contains("meets the pad opening of U1") || e.contains("a region over"),
                "{body}: {e}"
            );
        };
        let passes = |body: &str, mask: &[Flash]| silk("F.SilkS", &legend(body), mask).unwrap();
        // Across the box, both ends far from it.
        refused("X-2000000Y0D02*\nX2000000Y0D01*\n", &mm1);
        // Ending 40 µm above its top edge (y = -0.5 mm), either way round,
        // and running along it 40 µm above.
        refused("X0Y700000D02*\nX0Y540000D01*\n", &mm1);
        refused("X0Y540000D02*\nX0Y700000D01*\n", &mm1);
        refused("X-100000Y540000D02*\nX100000Y540000D01*\n", &mm1);
        // 60 µm above: clear.
        passes("X-100000Y560000D02*\nX100000Y560000D01*\n", &mm1);
        // Passing 30 µm from a corner, on the diagonal x + y = 1.042426 mm.
        refused("X-1000000Y-2042426D02*\nX2042426Y1000000D01*\n", &mm1);
        // Over a rounded corner's flat side: within its corner of the box
        // less the corner (0.3 mm), 0.22 mm off.
        refused(
            "X-100000Y520000D02*\nX100000Y520000D01*\n",
            &opening(1_000_000, 200_000),
        );
        // An odd width's half rounds up: the box is ±500.001 µm, and a pen
        // 50 µm off it at 550 µm overlaps the opening's true edge.
        refused(
            "X550000Y-2000000D02*\nX550000Y2000000D01*\n",
            &opening(1_000_001, 0),
        );
        // An arc of 10 mm radius over 21.9° (one chord): its chord, 0.15 mm
        // above the box, is clear; its bulge, 0.182 mm, is not.
        passes("X-1900000Y650000D02*\nX1900000Y650000D01*\n", &mm1);
        refused(
            "G75*\nG03*\nX-1900000Y650000D02*\nX1900000Y650000I1900000J9817841D01*\nG01*\n",
            &mm1,
        );
        // A whole circle (its ends one point, 2 mm off) through the box.
        refused(
            "G75*\nG03*\nX0Y-2000000D02*\nX0Y-2000000I0J1000000D01*\nG01*\n",
            &mm1,
        );
        // A layer no judge reads is refused, never taken for another
        // (the review of #583, N2).
        for layer in ["F.Cu", "B.Silkscreen", "Edge.Cuts"] {
            let e = silk(layer, &legend(""), &mm1).unwrap_err();
            assert_eq!(e, format!("no judge reads the {layer} Gerber"));
            let e = openings(&[], layer, &legend("")).unwrap_err();
            assert_eq!(e, format!("no judge reads the {layer} Gerber"));
        }
        passes("", &mm1);
        assert_eq!(
            silk("B.SilkS", &legend(""), &mm1).unwrap_err(),
            "the B.SilkS Gerber is `Legend,Top`, not `Legend,Bot`"
        );
        // A region wholly inside a rectangular opening, off its centre.
        refused(
            "G36*\nX100000Y-100000D02*\nX300000Y-100000D01*\nX300000Y-300000D01*\nX100000Y-100000D01*\nG37*\n",
            &mm1,
        );
    }
}
