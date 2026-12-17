//! KiCad's re-save of a board the engine emitted, read for its fill alone
//! (`AET-WO-4423` A3b, ruled 2026-12-17T15:30Z (2)).
//!
//! `check fill` has `kicad-cli pcb drc --refill-zones --save-board` fill a
//! copy of the emitted board and save it. The saved file is KiCad's own
//! output, not input under judgement: the board judged is the emitted one,
//! read by [`crate::strict`] (its pads, zones and copper). From the re-save
//! this reads only each top-level zone's `(net)`, `(layer)` and
//! `(filled_polygon (layer) (pts (xy ..) ..))`, strictly: a repeat, a fill
//! on another layer than its zone's, a point that is not an exact `xy`, or a
//! zone child or top-level item KiCad 10.0.7 does not write is refused by
//! name. What KiCad adds on a re-save (`setup`, `pcbplotparams`, a zone's
//! `connect_pads` and `placement`, …) is skipped by name, never read.

use crate::sexpr::{self, Sx};

/// The top-level items a re-save of an emitted board holds, skipped by
/// name: KiCad's own output, never read. The board's copper is judged on the
/// emitted file.
const SKIPPED: &[&str] = &[
    "version",
    "generator",
    "generator_version",
    "general",
    "paper",
    "title_block",
    "layers",
    "setup",
    "property",
    "net",
    "footprint",
    "gr_line",
    "gr_rect",
    "gr_circle",
    "gr_arc",
    "gr_poly",
    "gr_text",
    "segment",
    "arc",
    "via",
    "group",
    "embedded_fonts",
];

/// A zone's children KiCad writes and this skips by name: its outline,
/// settings and rule-area flags. Its net, layer and fill are read.
const ZONE_SKIPPED: &[&str] = &[
    "uuid",
    "name",
    "hatch",
    "connect_pads",
    "min_thickness",
    "filled_areas_thickness",
    "fill",
    "polygon",
    "keepout",
    "placement",
    "priority",
];

/// A coordinate beyond a metre is refused, so the exact tests in
/// [`crate::fill`] stay well inside i128.
pub const MAX_NM: i64 = 1_000_000_000;

/// One top-level zone as KiCad saved it: its net (none for a rule area), its
/// one layer, and each filled polygon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zone {
    pub net: Option<String>,
    pub layer: String,
    pub fills: Vec<Fill>,
}

/// One filled polygon: its points in nm, as written, and whether KiCad
/// marked it `(island yes)`, which it does in a zone keeping its islands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fill {
    pub points: Vec<(i64, i64)>,
    pub island: bool,
}

/// The single string argument of `(head "x")`, or why not.
fn string(item: &Sx, what: &str) -> Result<String, String> {
    match item.items() {
        [_, Sx::Str(s)] => Ok(s.clone()),
        _ => Err(format!("{what} is not one quoted string")),
    }
}

/// The re-save's top-level zones, in file order. Refused by name: text that
/// is not one `kicad_pcb` list, an item KiCad does not write there, and any
/// zone [`zone`] refuses.
pub fn zones(text: &str) -> Result<Vec<Zone>, String> {
    let root = sexpr::parse(text).map_err(|e| format!("the saved board: {e}"))?;
    if root.head() != Some("kicad_pcb") {
        return Err("the saved board is not a `kicad_pcb`".to_owned());
    }
    let mut out = Vec::new();
    for (i, item) in root.items().iter().enumerate().skip(1) {
        match item.head() {
            Some("zone") => out.push(zone(item, out.len() + 1)?),
            Some(h) if SKIPPED.contains(&h) => {}
            Some(h) => {
                return Err(format!(
                    "the saved board has a top-level `{h}`, which KiCad's re-save of an emitted board does not write"
                ));
            }
            None => return Err(format!("the saved board's item {i} is not a list")),
        }
    }
    Ok(out)
}

/// One zone: exactly one `net` (or none), exactly one `layer`, and its
/// filled polygons, each on that layer.
fn zone(item: &Sx, n: usize) -> Result<Zone, String> {
    let what = format!("the saved board's zone {n}");
    let (mut net, mut layer, mut fills) = (None, None, Vec::new());
    for child in item.items().iter().skip(1) {
        match child.head() {
            Some("net") if net.is_none() => net = Some(string(child, &format!("{what}'s net"))?),
            Some("layer") if layer.is_none() => {
                layer = Some(string(child, &format!("{what}'s layer"))?);
            }
            Some("filled_polygon") => fills.push(child),
            Some(h @ ("net" | "layer")) => return Err(format!("{what} has two `{h}`")),
            Some(h) if ZONE_SKIPPED.contains(&h) => {}
            Some(h) => return Err(format!("{what} has `{h}`, which this reader does not skip")),
            None => return Err(format!("{what} has an item that is not a list")),
        }
    }
    let layer = layer.ok_or_else(|| format!("{what} names no layer"))?;
    let what = format!("{what} ({} on {layer})", net.as_deref().unwrap_or("no net"));
    if net.is_none() && !fills.is_empty() {
        return Err(format!("{what} has no net and is filled"));
    }
    let fills = fills
        .into_iter()
        .enumerate()
        .map(|(k, f)| polygon(f, &layer, &format!("{what}'s fill {}", k + 1)))
        .collect::<Result<_, _>>()?;
    Ok(Zone { net, layer, fills })
}

/// `(filled_polygon (layer "L") [(island yes)] (pts (xy x y) …))`: exactly
/// those children, the zone's layer, and at least three exact points.
fn polygon(item: &Sx, layer: &str, what: &str) -> Result<Fill, String> {
    let island = Sx::node("island", &["yes"]);
    let (on, island, pts) = match item.items() {
        [_, on, pts] => (on, false, pts),
        [_, on, mark, pts] if *mark == island => (on, true, pts),
        _ => {
            return Err(format!(
                "{what} is not `(layer)`, `(island yes)` or none, then `(pts)`"
            ));
        }
    };
    if on.head() != Some("layer") || pts.head() != Some("pts") {
        return Err(format!(
            "{what} is not `(layer)`, `(island yes)` or none, then `(pts)`"
        ));
    }
    if string(on, &format!("{what}'s layer"))? != layer {
        return Err(format!("{what} is on another layer than its zone"));
    }
    let points = pts
        .items()
        .iter()
        .skip(1)
        .map(|xy| match xy.items() {
            [Sx::Atom(h), Sx::Atom(x), Sx::Atom(y)] if h == "xy" => sexpr::nm(x)
                .zip(sexpr::nm(y))
                .filter(|&(x, y)| x.abs() <= MAX_NM && y.abs() <= MAX_NM)
                .ok_or_else(|| format!("{what} has a point that is not exact mm within a metre")),
            _ => Err(format!("{what} has a point that is not `(xy x y)`")),
        })
        .collect::<Result<Vec<_>, _>>()?;
    if points.len() < 3 {
        return Err(format!("{what} has fewer than three points"));
    }
    Ok(Fill { points, island })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILL: &str = r#"(kicad_pcb (version 20260206) (setup (pcbplotparams (mode 1)))
  (zone (net "GND") (layer "F.Cu") (uuid "u") (connect_pads (clearance 0.5)) (fill yes (island_removal_mode 1))
    (polygon (pts (xy 0 0) (xy 9 0) (xy 9 9)))
    (filled_polygon (layer "F.Cu") (pts (xy 1 1) (xy 2.5 1) (xy 2.5 2.000001)))
    (filled_polygon (layer "F.Cu") (island yes) (pts (xy 5 5) (xy 6 5) (xy 6 6) (xy 5 6))))
  (zone (layer "F.Cu") (name "sense U32.1") (keepout (copperpour not_allowed)) (polygon (pts (xy 0 0) (xy 1 0) (xy 1 1)))))"#;

    #[test]
    fn a_re_save_s_zones_are_read_with_their_fills_and_the_rest_skipped() {
        let z = zones(FILL).unwrap();
        assert_eq!(z.len(), 2);
        assert_eq!(z[0].net.as_deref(), Some("GND"));
        assert_eq!(z[0].layer, "F.Cu");
        assert_eq!(
            z[0].fills[0].points,
            [
                (1_000_000, 1_000_000),
                (2_500_000, 1_000_000),
                (2_500_000, 2_000_001)
            ]
        );
        assert!(!z[0].fills[0].island && z[0].fills[1].island);
        assert_eq!(z[0].fills.len(), 2);
        assert_eq!(
            z[1],
            Zone {
                net: None,
                layer: "F.Cu".to_owned(),
                fills: Vec::new()
            }
        );
    }

    /// Each refusal, planted into the file above.
    #[test]
    fn what_the_reader_does_not_read_is_refused_by_name() {
        let cases: &[(&str, &str, &str)] = &[
            (
                "(version 20260206)",
                "(version 20260206) (teardrops x)",
                "top-level `teardrops`",
            ),
            ("(kicad_pcb", "(kicad_sch", "not a `kicad_pcb`"),
            (
                "(net \"GND\") (layer \"F.Cu\") (uuid",
                "(net \"GND\") (net \"GND\") (layer \"F.Cu\") (uuid",
                "two `net`",
            ),
            (
                "(net \"GND\") (layer \"F.Cu\") (uuid",
                "(net \"GND\") (layer \"F.Cu\") (layer \"B.Cu\") (uuid",
                "two `layer`",
            ),
            (
                "(net \"GND\") (layer \"F.Cu\") (uuid",
                "(net \"GND\") (layers \"F.Cu\") (uuid",
                "`layers`",
            ),
            (
                "(net \"GND\") (layer",
                "(net GND) (layer",
                "net is not one quoted string",
            ),
            (
                "(net \"GND\") (layer \"F.Cu\") (uuid",
                "(net \"GND\") (uuid",
                "names no layer",
            ),
            (
                "(filled_polygon (layer \"F.Cu\") (pts (xy 1 1)",
                "(filled_polygon (layer \"B.Cu\") (pts (xy 1 1)",
                "another layer",
            ),
            ("(xy 2.5 1)", "(arc 2.5 1)", "not `(xy x y)`"),
            ("(xy 2.5 1)", "(xy 2.5 1e0)", "not exact mm"),
            ("(xy 2.5 1)", "(xy 2.5 1.0000001)", "not exact mm"),
            ("(xy 2.5 1)", "(xy 2.5 1000.000001)", "within a metre"),
            (
                "(pts (xy 5 5) (xy 6 5) (xy 6 6) (xy 5 6))",
                "(pts (xy 5 5) (xy 6 5))",
                "fewer than three",
            ),
            (
                "(island yes) (pts (xy 5 5)",
                "(island no) (pts (xy 5 5)",
                "`(island yes)` or none",
            ),
            (
                "(island yes) (pts (xy 5 5)",
                "(island) (pts (xy 5 5)",
                "`(island yes)` or none",
            ),
            (
                "(island yes) (pts (xy 5 5)",
                "(island yes) (island yes) (pts (xy 5 5)",
                "`(island yes)` or none",
            ),
            (
                "(filled_polygon (layer \"F.Cu\") (pts (xy 1 1)",
                "(filled_polygon (pts (xy 1 1)",
                "`(island yes)` or none",
            ),
            (
                "(name \"sense U32.1\")",
                "(name \"sense U32.1\") (filled_polygon (layer \"F.Cu\") (pts (xy 0 0) (xy 1 0) (xy 1 1)))",
                "no net and is filled",
            ),
        ];
        for (from, to, want) in cases {
            assert!(FILL.contains(from), "{from}");
            let planted = FILL.replacen(from, to, 1);
            let got = zones(&planted).expect_err(to);
            assert!(got.contains(want), "{to}: {got}");
        }
    }
}
