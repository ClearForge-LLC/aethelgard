//! The strict reader of the Gerbers the fabrication judges read
//! (`AET-WO-4434`, ruled 2026-12-30T00:30Z): KiCad 10.0.7's paste, solder
//! mask and silkscreen files, as `fab`'s `strip_clock` leaves them.
//!
//! It reads exactly what KiCad 10.0.7 writes on those layers, as measured on
//! every package the fab tests export (step 0, `spike/4434`), and refuses
//! anything else by name, never skipping it:
//!
//! - the header attributes `%TF.GenerationSoftware`, `%TF.ProjectId`,
//!   `%TF.SameCoordinates`, `%TF.FileFunction`, `%TF.FilePolarity`; then
//!   `%FSLAX46Y46*%`, `%MOMM*%` and `%LPD*%`, each exactly;
//! - `G04` comments, and the one aperture macro KiCad defines, `RoundRect`,
//!   compared line for line with [`ROUND_RECT`];
//! - apertures `C` (a diameter), `R` (width × height) and `RoundRect` (a
//!   radius, four corners of an axis-aligned rectangle, rotation `0`): any
//!   other is refused (R2);
//! - `D<n>` selections, `G01`, `G02`, `G03`, `G75`, `G36` and `G37`;
//! - `X…Y…D03` flashes, `X…Y…D02` moves, `X…Y…D01` draws and, after `G75`,
//!   `X…Y…I…J…D01` arcs; a region's contour of straight draws, closed;
//! - `%TO.C,<reference>*%` and `%TD*%`, so each flash carries its footprint;
//! - `M02*` last, and nothing after it.
//!
//! Every coordinate is returned in nanometres in the board's own frame:
//! format 4.6 in millimetres is a whole number of nanometres, and KiCad
//! plots the board's Y negated, so the reader negates it back.

/// KiCad 10.0.7's `RoundRect` macro: the lines after `%AMRoundRect*`, the
/// last closing it (measured on every paste and mask file).
pub const ROUND_RECT: [&str; 15] = [
    "0 Rectangle with rounded corners*",
    "0 $1 Rounding radius*",
    "0 $2 $3 $4 $5 $6 $7 $8 $9 X,Y pos of 4 corners*",
    "0 Add a 4 corners polygon primitive as box body*",
    "4,1,4,$2,$3,$4,$5,$6,$7,$8,$9,$2,$3,0*",
    "0 Add four circle primitives for the rounded corners*",
    "1,1,$1+$1,$2,$3*",
    "1,1,$1+$1,$4,$5*",
    "1,1,$1+$1,$6,$7*",
    "1,1,$1+$1,$8,$9*",
    "0 Add four rect primitives between the rounded corners*",
    "20,1,$1+$1,$2,$3,$4,$5,0*",
    "20,1,$1+$1,$4,$5,$6,$7,0*",
    "20,1,$1+$1,$6,$7,$8,$9,0*",
    "20,1,$1+$1,$8,$9,$2,$3,0*%",
];

/// A point in the board's frame, in nanometres.
pub type Point = (i64, i64);

/// A flashed aperture's shape, axis-aligned: its full width and height and
/// its corner radius, in nanometres. A circle is its diameter both ways and
/// half that as its corner; a rectangle has corner 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Shape {
    pub w: i64,
    pub h: i64,
    pub corner: i64,
}

/// One flash (`D03`): where, what shape, and the footprint KiCad named
/// around it (`%TO.C`), if any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flash {
    pub at: Point,
    pub shape: Shape,
    pub component: Option<String>,
}

/// A straight draw with a round aperture of diameter `width`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stroke {
    pub a: Point,
    pub b: Point,
    pub width: i64,
}

/// An arc drawn with a round aperture: from `a` to `b` about `centre`,
/// counter-clockwise in the board's frame (x right, y down, so on the
/// board as seen it turns the other way) when `ccw`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arc {
    pub a: Point,
    pub b: Point,
    pub centre: Point,
    pub ccw: bool,
    pub width: i64,
}

/// One Gerber file, read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gerber {
    /// `%TF.FileFunction`'s value, e.g. `Soldermask,Top`.
    pub function: String,
    /// `%TF.FilePolarity`'s value: `Positive` or `Negative`.
    pub polarity: String,
    pub flashes: Vec<Flash>,
    pub strokes: Vec<Stroke>,
    pub arcs: Vec<Arc>,
    /// Each region's closed contour (its first point repeated last).
    pub regions: Vec<Vec<Point>>,
}

#[derive(Clone, Copy)]
enum Ap {
    Circle(i64),
    Other(Shape),
}

/// A decimal in millimetres with at most six places, in nanometres.
fn mm(s: &str) -> Option<i64> {
    crate::sexpr::nm(s)
}

/// A coordinate word: an optional `-` and digits, already in nanometres.
fn whole(s: &str) -> Option<i64> {
    let digits = s.strip_prefix('-').unwrap_or(s);
    (!digits.is_empty() && digits.len() <= 12 && digits.bytes().all(|b| b.is_ascii_digit()))
        .then(|| s.parse().ok())
        .flatten()
}

/// `%ADD<n><kind>,<params>*%`, read: its number and aperture.
fn aperture(def: &str) -> Result<(u32, Ap), String> {
    let digits = def.bytes().take_while(u8::is_ascii_digit).count();
    let n: u32 = def[..digits]
        .parse()
        .map_err(|_| format!("aperture definition `{def}` has no number"))?;
    if n < 10 {
        return Err(format!("aperture D{n} is below D10"));
    }
    let (kind, params) = def[digits..]
        .split_once(',')
        .ok_or_else(|| format!("aperture D{n} has no parameters"))?;
    let p: Vec<i64> = params
        .split('X')
        .map(mm)
        .collect::<Option<_>>()
        .ok_or_else(|| format!("aperture D{n}'s parameters `{params}` are not decimals"))?;
    let ap = match (kind, p.as_slice()) {
        ("C", [d]) if *d > 0 => Ap::Circle(*d),
        ("R", [w, h]) if *w > 0 && *h > 0 => Ap::Other(Shape {
            w: *w,
            h: *h,
            corner: 0,
        }),
        ("RoundRect", [r, c @ .., 0]) if c.len() == 8 && *r >= 0 => {
            let xs = [c[0], c[2], c[4], c[6]];
            let ys = [c[1], c[3], c[5], c[7]];
            let (x0, x1) = (*xs.iter().min().unwrap(), *xs.iter().max().unwrap());
            let (y0, y1) = (*ys.iter().min().unwrap(), *ys.iter().max().unwrap());
            // Axis-aligned: every corner on the box, one at each of its corners.
            let mut corners: Vec<(i64, i64)> = xs.iter().copied().zip(ys).collect();
            corners.sort_unstable();
            let mut want = vec![(x0, y0), (x0, y1), (x1, y0), (x1, y1)];
            want.sort_unstable();
            // In drawing order, too: each corner one side of the box from the
            // next, or the outline would cross itself (a bow-tie plots half).
            let sides = (0..4).all(|k| {
                let (p, q) = (
                    (c[2 * k], c[2 * k + 1]),
                    (c[(2 * k + 2) % 8], c[(2 * k + 3) % 8]),
                );
                (p.0 == q.0) != (p.1 == q.1)
            });
            if corners != want || !sides || x0 != -x1 || y0 != -y1 {
                return Err(format!(
                    "aperture D{n}'s RoundRect corners are not an axis-aligned rectangle about its centre"
                ));
            }
            Ap::Other(Shape {
                w: x1 - x0 + 2 * r,
                h: y1 - y0 + 2 * r,
                corner: *r,
            })
        }
        ("C" | "R" | "RoundRect", _) => {
            return Err(format!("aperture D{n} ({kind}) has parameters `{params}`"));
        }
        _ => {
            return Err(format!(
                "aperture D{n} is `{kind}`, not C, R or RoundRect: not judged"
            ));
        }
    };
    Ok((n, ap))
}

/// Reads one Gerber, refusing by name anything [the module](self) does not
/// list. Lines are numbered from 1 as the file holds them.
pub fn read(bytes: &[u8]) -> Result<Gerber, String> {
    let text = std::str::from_utf8(bytes)
        .ok()
        .filter(|t| t.is_ascii() && !t.contains('\r') && t.ends_with('\n'))
        .ok_or("it is not ASCII lines ending in a newline")?;
    let lines: Vec<&str> = text.lines().collect();
    let mut g = Gerber::default();
    let mut aps: std::collections::BTreeMap<u32, Ap> = std::collections::BTreeMap::new();
    let (mut current, mut at, mut mode) = (None::<Ap>, None::<Point>, "G01");
    let (mut multi, mut region, mut contour) = (false, false, Vec::<Point>::new());
    let mut component: Option<String> = None;
    let (mut format, mut unit, mut polarity, mut ended) = (false, false, false, false);
    // Whether the file defines KiCad's `RoundRect` macro, before any
    // aperture that uses it (the review of #583, N2).
    let mut macro_defined = false;
    let mut i = 0;
    while i < lines.len() {
        let (n, line) = (i + 1, lines[i]);
        i += 1;
        let bad = |what: &str| format!("line {n} `{line}`: {what}");
        if ended {
            return Err(bad("follows M02"));
        }
        // One command per line, as KiCad writes them: a `*` ends a command
        // whatever line it is on, so a `*` or `%` inside a line would be a
        // second command this reader never saw (adversarial pass). The
        // macro's own lines are compared whole below.
        let one = if line.starts_with('%') {
            line.ends_with("*%") && line.matches('*').count() == 1 && line.matches('%').count() == 2
        } else {
            line.ends_with('*') && line.matches('*').count() == 1 && !line.contains('%')
        };
        if !one && line != "%AMRoundRect*" {
            return Err(bad("not one command: a `*` or `%` inside the line"));
        }
        if let Some(attr) = line.strip_prefix("%TF.").and_then(|l| l.strip_suffix("*%")) {
            let (key, value) = attr.split_once(',').ok_or_else(|| bad("no value"))?;
            match key {
                "GenerationSoftware" | "ProjectId" | "SameCoordinates" => {}
                "FileFunction" if g.function.is_empty() => g.function = value.to_owned(),
                "FilePolarity" if g.polarity.is_empty() => g.polarity = value.to_owned(),
                _ => return Err(bad("a file attribute not judged, or given twice")),
            }
            continue;
        }
        match line {
            "%FSLAX46Y46*%" if !format => format = true,
            "%MOMM*%" if !unit => unit = true,
            "%LPD*%" if !polarity => polarity = true,
            "G01*" | "G02*" | "G03*" if !region => mode = &line[..3],
            "G01*" => {}
            "G75*" => multi = true,
            "G36*" if !region => {
                (region, contour) = (true, Vec::new());
            }
            "G37*" if region => {
                if contour.len() < 4 || contour.first() != contour.last() {
                    return Err(bad("a region whose contour is not closed"));
                }
                g.regions.push(std::mem::take(&mut contour));
                region = false;
            }
            "%TD*%" => component = None,
            "M02*" if !region => ended = true,
            "%AMRoundRect*" => {
                let end = i + ROUND_RECT.len();
                if lines.get(i..end) != Some(&ROUND_RECT[..]) {
                    return Err(bad("the RoundRect macro is not KiCad 10.0.7's"));
                }
                macro_defined = true;
                i = end;
            }
            _ if line.starts_with("G04 ") && line.ends_with('*') => {}
            _ => {
                if !(format && unit && polarity) {
                    return Err(bad("before the format, unit and polarity are set"));
                }
                if let Some(def) = line.strip_prefix("%ADD").and_then(|l| l.strip_suffix("*%")) {
                    let (d, ap) = aperture(def).map_err(|m| bad(&m))?;
                    if !macro_defined
                        && def
                            .trim_start_matches(|c: char| c.is_ascii_digit())
                            .starts_with("RoundRect,")
                    {
                        return Err(bad(
                            "a RoundRect aperture, and the file defines no RoundRect macro before it",
                        ));
                    }
                    if aps.insert(d, ap).is_some() {
                        return Err(bad("an aperture defined twice"));
                    }
                } else if let Some(r) = line
                    .strip_prefix("%TO.C,")
                    .and_then(|l| l.strip_suffix("*%"))
                {
                    if r.is_empty() {
                        return Err(bad("a component attribute naming no component"));
                    }
                    component = Some(r.to_owned());
                } else if let Some(d) = line.strip_prefix('D').and_then(|l| l.strip_suffix('*')) {
                    let d: u32 = d.parse().map_err(|_| bad("not a selection"))?;
                    current = Some(*aps.get(&d).ok_or_else(|| bad("an aperture not defined"))?);
                } else {
                    operation(
                        &mut g,
                        line,
                        &bad,
                        &mut Op {
                            current,
                            at: &mut at,
                            mode,
                            multi,
                            region,
                            contour: &mut contour,
                            component: &component,
                        },
                    )?;
                }
            }
        }
    }
    if !ended {
        return Err("it does not end with M02".to_owned());
    }
    Ok(g)
}

struct Op<'a> {
    current: Option<Ap>,
    at: &'a mut Option<Point>,
    mode: &'a str,
    multi: bool,
    region: bool,
    contour: &'a mut Vec<Point>,
    component: &'a Option<String>,
}

/// One `X…Y…[I…J…]D0n*` word.
fn operation(
    g: &mut Gerber,
    line: &str,
    bad: &dyn Fn(&str) -> String,
    o: &mut Op<'_>,
) -> Result<(), String> {
    let body = line
        .strip_prefix('X')
        .and_then(|l| l.strip_suffix('*'))
        .ok_or_else(|| bad("not a line this reader judges"))?;
    let (rest, d) = body
        .rsplit_once('D')
        .ok_or_else(|| bad("an operation with no D code"))?;
    let (x, rest) = rest.split_once('Y').ok_or_else(|| bad("no Y"))?;
    let (y, ij) = match rest.split_once('I') {
        Some((y, ij)) => (y, Some(ij)),
        None => (rest, None),
    };
    let x = whole(x).ok_or_else(|| bad("X is not a whole number"))?;
    let to = (x, -whole(y).ok_or_else(|| bad("Y is not a whole number"))?);
    let width = |ap: Option<Ap>| match ap {
        Some(Ap::Circle(d)) => Ok(d),
        Some(Ap::Other(_)) => Err(bad("a draw with an aperture that is not round")),
        None => Err(bad("a draw before any aperture is selected")),
    };
    match (d, ij) {
        ("03", None) if !o.region => {
            let shape = match o
                .current
                .ok_or_else(|| bad("a flash before any aperture"))?
            {
                Ap::Circle(d) => Shape {
                    w: d,
                    h: d,
                    corner: d / 2,
                },
                Ap::Other(s) => s,
            };
            g.flashes.push(Flash {
                at: to,
                shape,
                component: o.component.clone(),
            });
        }
        ("02", None) => {
            if o.region {
                if !o.contour.is_empty() {
                    return Err(bad("a region with a second contour"));
                }
                o.contour.push(to);
            }
        }
        ("01", None) if o.mode == "G01" => {
            let from = (*o.at).ok_or_else(|| bad("a draw from no point"))?;
            if o.region {
                if o.contour.is_empty() {
                    return Err(bad("a region edge before its start"));
                }
                o.contour.push(to);
            } else {
                g.strokes.push(Stroke {
                    a: from,
                    b: to,
                    width: width(o.current)?,
                });
            }
        }
        ("01", Some(ij)) if o.mode != "G01" && o.multi && !o.region => {
            let from = (*o.at).ok_or_else(|| bad("an arc from no point"))?;
            let (i, j) = ij.split_once('J').ok_or_else(|| bad("an arc with no J"))?;
            let i = whole(i).ok_or_else(|| bad("I is not a whole number"))?;
            let j = whole(j).ok_or_else(|| bad("J is not a whole number"))?;
            // The centre is the start plus (I, J) in Gerber's frame; its Y
            // negated like every other. Negating Y mirrors the turn, so
            // Gerber's clockwise `G02` is counter-clockwise in the board's.
            let centre = (from.0 + i, from.1 - j);
            // Both ends on one circle about the centre, to KiCad's 1 nm: with
            // two radii, a viewer's sweep is its own (adversarial pass).
            let r = |p: Point| ((p.0 - centre.0) as f64).hypot((p.1 - centre.1) as f64);
            if (r(from) - r(to)).abs() > 1.0 {
                return Err(bad(
                    "an arc whose ends are not on one circle about its centre",
                ));
            }
            g.arcs.push(Arc {
                a: from,
                b: to,
                centre,
                ccw: o.mode == "G02",
                width: width(o.current)?,
            });
        }
        _ => return Err(bad("an operation this reader does not judge here")),
    }
    *o.at = Some(to);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(body: &str) -> Vec<u8> {
        let mut t = String::from(
            "%TF.GenerationSoftware,KiCad,Pcbnew,10.0.7*%\n%TF.FileFunction,Soldermask,Top*%\n%TF.FilePolarity,Negative*%\n%FSLAX46Y46*%\nG04 Gerber Fmt 4.6, Leading zero omitted, Abs format (unit mm)*\n%MOMM*%\n%LPD*%\nG01*\n%AMRoundRect*\n",
        );
        for l in ROUND_RECT {
            t.push_str(l);
            t.push('\n');
        }
        t.push_str(body);
        t.push_str("M02*\n");
        t.into_bytes()
    }

    #[test]
    fn a_flash_a_draw_an_arc_and_a_region_are_read_in_the_board_s_frame() {
        let g = read(&file(
            "%ADD10RoundRect,0.140000X0.140000X0.170000X-0.140000X0.170000X-0.140000X-0.170000X0.140000X-0.170000X0*%\n%ADD11C,0.150000*%\nD10*\n%TO.C,C1*%\nX87330000Y-99250000D03*\n%TD*%\nD11*\nX1000000Y-2000000D02*\nX3000000Y-2000000D01*\nG75*\nG02*\nX5000000Y-2000000I1000000J0D01*\nG01*\nG36*\nX0Y0D02*\nX1000000Y0D01*\nX1000000Y-1000000D01*\nX0Y0D01*\nG37*\n",
        ))
        .unwrap();
        assert_eq!(g.function, "Soldermask,Top");
        assert_eq!(
            g.flashes,
            vec![Flash {
                at: (87_330_000, 99_250_000),
                shape: Shape {
                    w: 560_000,
                    h: 620_000,
                    corner: 140_000
                },
                component: Some("C1".to_owned()),
            }]
        );
        assert_eq!(
            g.strokes,
            vec![Stroke {
                a: (1_000_000, 2_000_000),
                b: (3_000_000, 2_000_000),
                width: 150_000
            }]
        );
        assert_eq!(
            g.arcs,
            vec![Arc {
                a: (3_000_000, 2_000_000),
                b: (5_000_000, 2_000_000),
                centre: (4_000_000, 2_000_000),
                ccw: true,
                width: 150_000
            }]
        );
        assert_eq!(g.regions.len(), 1);
    }

    #[test]
    fn every_line_it_does_not_judge_is_refused_by_name() {
        for (body, says) in [
            ("%ADD10O,1.000000X0.500000*%\n", "not C, R or RoundRect"),
            ("%ADD10Outline45,1.000000*%\n", "not C, R or RoundRect"),
            ("%LPC*%\n", "not a line"),
            ("%TO.P,C1,1*%\n", "not a line"),
            (
                "%ADD10C,0.150000*%\nD10*\nG02*\nX1Y1I1J0D01*\n",
                "does not judge here",
            ),
            (
                "%ADD10R,1.000000X1.000000*%\nD10*\nX0Y0D02*\nX1Y1D01*\n",
                "not round",
            ),
            ("X0Y0D03*\n", "before any aperture"),
            (
                "%ADD10C,0.150000*%\nG36*\nX0Y0D02*\nX1Y0D01*\nG37*\n",
                "not closed",
            ),
            ("%ADD10C,0.150000*%\n%ADD10C,0.150000*%\n", "defined twice"),
            ("D12*\n", "not defined"),
            // From the adversarial pass: a second command hidden on a line
            // (a `*` ends a command wherever it is), a component attribute
            // naming none, corners that cross (a bow-tie plots half the
            // box), and an arc whose ends are on two circles.
            ("G04 x*X50000000Y-50000000D03*\n", "not one command"),
            (
                "%TF.ProjectId,x*%X50000000Y-50000000D03*%TF.SameCoordinates,y*%\n",
                "not one command",
            ),
            (
                "%TO.C,C1*%X50000000Y-50000000D03*%TD*%\n",
                "not one command",
            ),
            ("%TO.C,*%\n", "naming no component"),
            // Each guard of the reader by its own words (the mutation pass).
            ("%ADD5C,0.100000*%\n", "below D10"),
            ("%ADD10C*%\n", "has no parameters"),
            ("%ADD10C,abc*%\n", "are not decimals"),
            ("%ADD10C,0.000000*%\n", "(C) has parameters"),
            ("%ADD10C,0.100000X0.200000*%\n", "(C) has parameters"),
            ("%ADD10R,0.000000X1.000000*%\n", "(R) has parameters"),
            (
                "%ADD10RoundRect,-0.100000X-0.500000X0.300000X-0.500000X-0.300000X0.500000X-0.300000X0.500000X0.300000X0*%\n",
                "(RoundRect) has parameters",
            ),
            (
                "%ADD10RoundRect,0.100000X-0.500000X0.300000X-0.500000X-0.300000X0.500000X-0.300000X0.400000X0.300000X0*%\n",
                "not an axis-aligned rectangle",
            ),
            (
                "%ADD10RoundRect,0.100000X-0.400000X0.300000X-0.400000X-0.300000X0.600000X-0.300000X0.600000X0.300000X0*%\n",
                "not an axis-aligned rectangle",
            ),
            (
                "%ADD10RoundRect,0.100000X-0.500000X0.400000X-0.500000X-0.200000X0.500000X-0.200000X0.500000X0.400000X0*%\n",
                "not an axis-aligned rectangle",
            ),
            (
                // A corner twice, a side drawn there and back: in drawing
                // order and symmetric, and still no rectangle.
                "%ADD10RoundRect,0.100000X-0.500000X-0.300000X0.500000X-0.300000X-0.500000X-0.300000X-0.500000X0.300000X0*%\n",
                "not an axis-aligned rectangle",
            ),
            ("%TF.ProjectId*%\n", "no value"),
            ("%TF.Unknown,x*%\n", "not judged, or given twice"),
            (
                "%TF.FileFunction,Paste,Top*%\n",
                "not judged, or given twice",
            ),
            (
                "%TF.FilePolarity,Positive*%\n",
                "not judged, or given twice",
            ),
            ("%FSLAX46Y46*%\n", "`%FSLAX46Y46*%`: not a line"),
            ("%MOMM*%\n", "`%MOMM*%`: not a line"),
            ("%LPD*%\n", "`%LPD*%`: not a line"),
            ("G37*\n", "`G37*`: not a line"),
            ("Dab*\n", "not a selection"),
            ("G36*\nG02*\n", "`G02*`: not a line"),
            ("G36*\nG36*\n", "`G36*`: not a line"),
            ("G36*\nX0Y0D02*\nM02*\n", "`M02*`: not a line"),
            (
                "G36*\nX0Y0D02*\nX1Y0D01*\nX1Y1D01*\nX0Y1D01*\nG37*\n",
                "not closed",
            ),
            ("G36*\nX0Y0D02*\nX1Y0D01*\nX0Y0D01*\nG37*\n", "not closed"),
            (
                "%ADD10C,0.150000*%\nD10*\nG36*\nX0Y0D03*\n",
                "does not judge here",
            ),
            ("G36*\nX0Y0D02*\nX1Y0D01*\nX5Y5D02*\n", "second contour"),
            ("X0Y0D02*\nG36*\nX1Y0D01*\n", "edge before its start"),
            ("X1Y1*\n", "no D code"),
            ("X1D02*\n", "no Y"),
            ("X1.5Y0D02*\n", "X is not a whole number"),
            ("X1Y0.5D02*\n", "Y is not a whole number"),
            ("X0Y0D02*\nX1Y1D01*\n", "before any aperture is selected"),
            (
                "%ADD10C,0.150000*%\nD10*\nG75*\nG02*\nX0Y0D02*\nX1Y1D01*\n",
                "does not judge here",
            ),
            (
                "%ADD10C,0.150000*%\nD10*\nX1Y1D01*\n",
                "a draw from no point",
            ),
            (
                "%ADD10C,0.150000*%\nD10*\nG75*\nX0Y0D02*\nX2Y0I1J0D01*\n",
                "does not judge here",
            ),
            (
                "%ADD10C,0.150000*%\nD10*\nG75*\nG02*\nG36*\nX0Y0D02*\nX2Y0I1J0D01*\n",
                "does not judge here",
            ),
            (
                "%ADD10C,0.150000*%\nD10*\nG75*\nG02*\nX2Y0I1J0D01*\n",
                "an arc from no point",
            ),
            (
                "%ADD10C,0.150000*%\nD10*\nG75*\nG02*\nX0Y0D02*\nX2Y0I1D01*\n",
                "an arc with no J",
            ),
            (
                "%ADD10C,0.150000*%\nD10*\nG75*\nG02*\nX0Y0D02*\nX2Y0I1.5J0D01*\n",
                "I is not a whole number",
            ),
            (
                "%ADD10C,0.150000*%\nD10*\nG75*\nG02*\nX0Y0D02*\nX2Y0I1J0.5D01*\n",
                "J is not a whole number",
            ),
            (
                "%ADD11RoundRect,0.000000X0.500000X0.300000X-0.500000X-0.300000X-0.500000X0.300000X0.500000X-0.300000X0*%\n",
                "not an axis-aligned rectangle",
            ),
            (
                "%ADD10C,0.150000*%\nD10*\nG75*\nG03*\nX1000000Y0D02*\nX2000000Y0I-1000000J0D01*\n",
                "not on one circle",
            ),
        ] {
            let e = read(&file(body)).unwrap_err();
            assert!(e.contains(says), "{body:?}: {e}");
        }
        let mut late = file("");
        late.extend_from_slice(b"G04 after*\n");
        assert!(read(&late).unwrap_err().contains("follows M02"));
        // The file as a whole: ASCII lines, `\n` only, a last newline, M02
        // last, KiCad's macro as it is, the format before any aperture.
        let whole = String::from_utf8(file("")).unwrap();
        let unlike = |text: String, says: &str| {
            let e = read(text.as_bytes()).unwrap_err();
            assert!(e.contains(says), "{says}: {e}");
        };
        unlike(
            whole.replacen("G04 Gerber", "G04 Gérber", 1),
            "not ASCII lines",
        );
        unlike(whole.replace('\n', "\r\n"), "not ASCII lines");
        unlike(whole.trim_end().to_owned(), "not ASCII lines");
        unlike(whole.replacen("M02*\n", "", 1), "does not end with M02");
        let defined = format!("%AMRoundRect*\n{}\n", ROUND_RECT.join("\n"));
        assert_eq!(whole.matches(&defined).count(), 1);
        unlike(
            whole.replacen(&defined, "", 1).replacen(
                "M02*\n",
                "%ADD10RoundRect,0.100000X-0.500000X0.300000X-0.500000X-0.300000X0.500000X-0.300000X0.500000X0.300000X0*%\nM02*\n",
                1,
            ),
            "defines no RoundRect macro before it",
        );
        unlike(
            whole.replacen(ROUND_RECT[0], "0 changed*", 1),
            "not KiCad 10.0.7's",
        );
        unlike(
            whole.replacen("%FSLAX46Y46*%\n", "%ADD10C,0.100000*%\n%FSLAX46Y46*%\n", 1),
            "before the format, unit and polarity are set",
        );
    }
}
