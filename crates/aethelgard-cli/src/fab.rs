//! The fabrication package `verify --fab-out` writes and `--against-fab`
//! derives again (`AET-WO-3300` §1.2, §1.3, ruling on PR #103).
//!
//! It runs only after every gate of a `verify` has passed. The board is
//! copied from `verify`'s scratch into a scratch of its own, hashed and bound
//! to the generated board, and prepared exactly as `check drc` prepares it
//! (the specification's setup and rules, `RUL-03`). KiCad then exports, in
//! the sandbox:
//!
//! - the Gerbers of every layer the board uses, refilling every zone
//!   (`--check-zones`), so the copper plotted is the copper DRC judged;
//! - the drill file, Excellon with KiCad's minimal header;
//! - the placement file, CSV in millimetres.
//!
//! **The one change to KiCad's output.** KiCad 10.0.7 writes the wall clock
//! into lines 2 and 9 of every Gerber, and no option of its own stops it
//! (FEEDBACK §1.1). [`strip_clock`] deletes exactly those two lines and
//! nothing else, after checking each is where and what KiCad writes, and
//! that no other line carries a date. Any departure is a `ToolError`, exit 5,
//! and nothing is written.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;

use serde::Serialize;

// The KiCad whose output this module is written against: its version is in
// the two lines `strip_clock` deletes and in the line before them.
use crate::kicad::{self, KICAD_VERSION};
use crate::run::{self, MAX_CAPTURE, Stop};
use crate::tree;

const TOOL: &str = "kicad-cli";

/// Each Gerber: the layer KiCad is asked for, the name KiCad gives its file
/// after the copy's stem (`input-`), the line its creator line is on, as
/// measured, and what the notes call it. The package names the file after the project instead.
///
/// The creator line follows KiCad's header attributes, and the outline
/// carries one fewer (no `%TF.FilePolarity`), so its creator line is line 8
/// (`GERBER_plotter.cpp` `StartPlot`; FEEDBACK F3).
pub const LAYERS: [(&str, &str, usize, &str); 9] = [
    ("F.Cu", "F_Cu.gtl", 9, "Gerber, top copper"),
    ("B.Cu", "B_Cu.gbl", 9, "Gerber, bottom copper"),
    ("F.Paste", "F_Paste.gtp", 9, "Gerber, top solder paste"),
    ("B.Paste", "B_Paste.gbp", 9, "Gerber, bottom solder paste"),
    ("F.SilkS", "F_Silkscreen.gto", 9, "Gerber, top silkscreen"),
    (
        "B.SilkS",
        "B_Silkscreen.gbo",
        9,
        "Gerber, bottom silkscreen",
    ),
    ("F.Mask", "F_Mask.gts", 9, "Gerber, top solder mask"),
    ("B.Mask", "B_Mask.gbs", 9, "Gerber, bottom solder mask"),
    ("Edge.Cuts", "Edge_Cuts.gm1", 8, "Gerber, board outline"),
];

/// The package's manifest: written last, named in the verdict like every
/// other file.
pub const MANIFEST: &str = "MANIFEST.json";

/// The package's ELF: `<project>.elf` (`rebind::Firmware` names it so too).
pub fn elf_name(project: &str) -> String {
    format!("{project}.elf")
}
pub const NOTES: &str = "FAB-NOTES.md";

/// The copy's stem, as `check drc` names it: KiCad names every output after it.
const STEM: &str = kicad::STEM;

/// What `verify` hands the package: everything it has already bound.
pub struct Bound<'a> {
    pub project: &'a str,
    pub spec: &'a aethelgard_ir::Specification,
    pub specification_sha256: &'a str,
    /// The generated board, in `verify`'s scratch, and its generated sha256.
    pub board: &'a Path,
    pub board_sha256: &'a str,
    /// The ELF `build` wrote, and the sha256 `build` reported, `simulate`
    /// booted and every campaign run was named by.
    pub elf: &'a Path,
    pub elf_sha256: &'a str,
    /// `emit`'s bill of materials, as generated.
    pub bom: &'a [u8],
    /// The conditions the `extract` gate's verdict stated, as it stated them.
    pub conditions: &'a [String],
    /// The verdict's lifecycle lines: its banner, then each part unheld.
    pub lifecycle: &'a [String],
    /// The support gate's verdict, as lines for the notes (`AET-WO-4300g`).
    pub support: &'a [String],
    /// What the campaign's verdicts do not claim, each once (`AET-WO-2304b`
    /// §1.7, §1.11): the notes state them verbatim.
    pub campaign: &'a [String],
    /// What the board was built at, as `extract` read it (`AET-WO-4310`
    /// (4)): [`built_lines`].
    pub built: &'a [String],
}

/// The line FAB-NOTES states the board's outline on, by its key.
pub const OUTLINE_KEY: &str = "- Outline as built: ";
/// The line FAB-NOTES states the capacitance ladder on, by its key.
pub const LADDER_KEY: &str = "- Capacitance ladder: ";

/// FAB-NOTES' two lines of what the board was built at (`AET-WO-4310` (4),
/// ruled D6), from the `extract` gate's `built`: its outline, and its
/// capacitance ladder's rung and pour step or that it ran none. Empty when
/// the gate states neither.
pub fn built_lines(built: &serde_json::Value) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(o) = built["outline_mm"].as_str() {
        out.push(format!(
            "{OUTLINE_KEY}{o} mm, the board's `Edge.Cuts` rectangle as `extract` read it"
        ));
    }
    let l = &built["capacitance_ladder"];
    if l == "not_run" {
        out.push(format!(
            "{LADDER_KEY}not run: the specification declares no `board.stackup.fab_tolerances`"
        ));
    } else if let Some(r) = l["rung"].as_u64() {
        let step = l["pour_step"]
            .as_u64()
            .map_or_else(|| "none (no buck)".to_owned(), |s| s.to_string());
        out.push(format!(
            "{LADDER_KEY}rung {r}, pour step {step}, as the board records it and `extract` read it"
        ));
    }
    out
}

/// What the export reports for the verdict's `fab` key: the tool it ran and
/// whether the uid boundary held, as every tool gate reports them.
pub struct Exported {
    /// Every file but the manifest, by its name in the package.
    pub files: BTreeMap<String, Vec<u8>>,
    /// Each file a judge compared with the judged board, and by what
    /// ([`judge`]): the manifest's `judged`.
    pub judged: BTreeMap<String, &'static str>,
    pub tool_version: String,
    /// The hash `kicad-cli`'s set was bound by (`run::Tool::sha256`; `AET-WO-4420` B2).
    pub tool_sha256: Option<String>,
    pub sandbox: run::SandboxReport,
}

/// Exports and assembles every file of the package but the manifest.
pub fn derive(b: &Bound<'_>) -> Result<Exported, Stop> {
    let mut files = BTreeMap::new();
    // The ELF first, bound to the hash the gates were bound to. It is
    // `firmware.elf` in the tool's directory (`verify`'s `Tail`), so its
    // parent is the directory the CLI made.
    let elf = run::tool_output(
        "aethelgard",
        "firmware.elf",
        b.elf.parent().unwrap_or(Path::new("/")),
        b.elf,
        MAX_CAPTURE as u64,
    )?;
    if tree::sha256(&elf) != b.elf_sha256 {
        return Err(Stop {
            code: crate::EXIT_TOOL_ERROR,
            kind: "BindingMismatch",
            id: Some("fab".to_owned()),
            message: format!(
                "the firmware read for the package has sha256 {}, not the {} build reported",
                tree::sha256(&elf),
                b.elf_sha256
            ),
        });
    }

    let scratch = crate::Scratch::new()?;
    let copy = scratch.tool.join(kicad::Check::Drc.copy_name());
    let input = crate::input::file(b.board, &copy)?;
    if input.sha256 != b.board_sha256 {
        return Err(Stop {
            code: crate::EXIT_TOOL_ERROR,
            kind: "BindingMismatch",
            id: Some("fab".to_owned()),
            message: format!(
                "the board copied for export has sha256 {}, not the generated {}",
                input.sha256, b.board_sha256
            ),
        });
    }
    let stack = aethelgard_eda::stack::Stack::of(b.spec).map_err(crate::undeclared)?;
    let rules = aethelgard_eda::rules::Rules::from_stack(&stack);
    let tree =
        kicad::prepare(kicad::Check::Drc, &copy, &scratch.tool, &rules)?.ok_or_else(|| {
            Stop::tool_error("aethelgard", "no strict reading of the board".to_owned())
        })?;
    aethelgard_eda::route::declared(&tree, &stack).map_err(|d| {
        Stop::tool_error(
            "aethelgard",
            format!(
                "the board is not the declared one ({}): {}",
                d.kind, d.message
            ),
        )
    })?;
    // `read` refuses every hole but a routed via, a declared array's via and
    // a plated round through-hole pad: an unplated hole would share KiCad's
    // one drill file with no plating mark, and a slot is a `G85` line
    // (measured, `AET-WO-4300d2` FEEDBACK).
    let (board, routed) = aethelgard_eda::route::read(&tree, &stack)
        .map_err(|e| Stop::tool_error("aethelgard", format!("the board's copper: {e}")))?;
    let drills = aethelgard_eda::fab::drills(&board, &routed)
        .map_err(|e| Stop::tool_error("aethelgard", format!("the board's holes: {e}")))?;
    // the stack as read: a declared power ground split over its zone's
    // region (`AET-WO-4415` h1, F34), so the notes name both nets on each
    // split layer; any other board's is `stack` itself
    let stack = &board.stack;
    let layers = gerbers(stack);

    let tool = run::Tool::find(TOOL)?;
    let invocation = |args: Vec<OsString>, status: &str| run::Invocation {
        tool: &tool,
        args,
        env: Vec::new(),
        workdir: &scratch.tool,
        cwd: scratch.tool.clone(),
        status: scratch.root.join(status),
        read_only: tool.dirs(),
        read_write: Vec::new(),
        writable: Vec::new(),
    };
    // Reported, not compared: `strip_clock` refuses a Gerber from any other
    // version, which KiCad writes into line 1 and the creator line.
    let version = crate::version(invocation(run::args(["version"]), "status-version"))?;
    let mut out_dir = scratch.tool.clone().into_os_string();
    out_dir.push("/");
    let names: Vec<&str> = layers.iter().map(|(l, ..)| l.as_str()).collect();
    let pos = scratch.tool.join(format!("{STEM}-pos.csv"));
    let exports = [
        (
            "status-gerbers",
            run::args([
                "pcb",
                "export",
                "gerbers",
                "--layers",
                &names.join(","),
                "--check-zones",
            ]),
            &out_dir,
        ),
        (
            "status-drill",
            run::args(["pcb", "export", "drill", "--excellon-min-header"]),
            &out_dir,
        ),
        (
            "status-pos",
            run::args([
                "pcb", "export", "pos", "--format", "csv", "--units", "mm", "--side", "both",
            ]),
            &pos.clone().into_os_string(),
        ),
    ];
    let mut sandbox = None;
    for (status, mut args, out) in exports {
        args.push("-o".into());
        args.push(out.clone());
        args.push(copy.clone().into_os_string());
        let ran = invocation(args, status).run()?;
        let code = ran.code(TOOL)?;
        if code != 0 {
            return Err(Stop::tool_error(
                TOOL,
                format!("`{TOOL}` exited {code} exporting ({status})"),
            ));
        }
        // The weakest of the three runs is the one the verdict reports.
        sandbox = Some(match sandbox {
            None => ran.sandbox,
            Some(s) => weaker(s, ran.sandbox),
        });
    }

    let mut copper = BTreeMap::new();
    for (layer, suffix, creator, _) in &layers {
        let (layer, creator) = (layer.as_str(), *creator);
        let name = format!("{STEM}-{suffix}");
        let raw = output(&scratch.tool, &name)?;
        let stripped = strip_clock(&raw, creator).map_err(|m| {
            Stop::tool_error(TOOL, format!("the {layer} Gerber is not as measured: {m}"))
        })?;
        if layer.ends_with(".Cu") {
            copper.insert(layer, stripped.clone());
        }
        files.insert(format!("{}-{suffix}", b.project), stripped);
    }
    for aethelgard_eda::route::Zone { net, layer, .. } in &routed.zones {
        let plotted = copper
            .get(layer.as_str())
            .map(Vec::as_slice)
            .unwrap_or_default();
        if !pours(plotted, net) {
            return Err(Stop::tool_error(
                TOOL,
                format!(
                    "the board declares a {net} zone on {}, and its Gerber carries no region of {net}: the copper plotted is not the copper DRC judged",
                    layer
                ),
            ));
        }
    }
    let drill = output(&scratch.tool, &format!("{STEM}.drl"))?;
    aethelgard_eda::fab::holes(&drill, &drills)
        .map_err(|m| Stop::tool_error(TOOL, format!("the drill file: {m}")))?;
    files.insert(format!("{}.drl", b.project), drill);
    let placement = output(&scratch.tool, &format!("{STEM}-pos.csv"))?;
    // Reads the placement file row by row (`aethelgard_eda::fab::placement`),
    // refusing one KiCad's unescaped quotes would shift.
    let (jlcpcb_bom, jlcpcb_cpl) = jlcpcb(b.bom, &placement)?;
    files.insert(format!("{}-pos.csv", b.project), placement);
    files.insert(format!("{}.bom.csv", b.project), b.bom.to_vec());
    files.insert(format!("{}-jlcpcb-bom.csv", b.project), jlcpcb_bom);
    files.insert(format!("{}-jlcpcb-cpl.csv", b.project), jlcpcb_cpl);
    files.insert(elf_name(b.project), elf);
    let zoned: Vec<&str> = routed.zones.iter().map(|z| z.layer.as_str()).collect();
    let judged = judge(&tree, b.project, &layers, &files, &zoned)?;

    let notes = notes(
        b.project,
        env!("CARGO_PKG_VERSION"),
        b.specification_sha256,
        b.spec,
        stack,
        &drills,
        &Stated {
            built: b.built,
            conditions: b.conditions,
            lifecycle: b.lifecycle,
            support: b.support,
            campaign: b.campaign,
        },
    );
    let notes = notes + &noted(b.project, b.bom)?;
    files.insert(NOTES.to_owned(), notes.into_bytes());
    Ok(Exported {
        files,
        judged,
        tool_version: version,
        tool_sha256: tool.sha256.clone(),
        sandbox: sandbox.expect("three exports ran"),
    })
}

/// What the manifest says the copper, the drill file and the ELF were
/// judged by: the checks `derive` already made, named as they stand.
pub const COPPER: &str = "each zone the board declares on this layer plotted as a region of its net; pads, tracks and vias not judged";
pub const DRILL: &str = "each tool, its diameter and every hit the board's holes, and no other";
pub const ELF: &str = "the firmware the gates judged: its sha256 the one build reported";

/// The judges of the bytes KiCad exported (`AET-WO-4434`, audit V6; ruled
/// 2026-12-30T00:30Z), on the board as `derive` read it: each side's paste
/// and mask openings against the pads, each side's silkscreen against that
/// mask's openings, and the position and JLCPCB placement files against the
/// footprints ([`aethelgard_eda::fab_judge`]). Returns each judged file and
/// its judge, the copper, drill file and ELF's checks above included.
///
/// A mismatch, or an input a judge does not model, refuses the package by
/// name: `FabMismatch` under `fab`, exit 5, as `BindingMismatch` is (ruled
/// R1). It is not a gate of `verify`'s table, so the verdict line the
/// manifest hashes does not move.
fn judge(
    tree: &aethelgard_eda::strict::Tree,
    project: &str,
    layers: &[(String, String, usize, String)],
    files: &BTreeMap<String, Vec<u8>>,
    zoned: &[&str],
) -> Result<BTreeMap<String, &'static str>, Stop> {
    use aethelgard_eda::{fab_judge as j, gerber};
    let refused = |judge: &str, m: String| Stop {
        code: crate::EXIT_TOOL_ERROR,
        kind: "FabMismatch",
        id: Some("fab".to_owned()),
        message: format!("the {judge} judge: {m}; no package is written"),
    };
    let fps = j::footprints(tree).map_err(|m| refused("board", m))?;
    let name = |layer: &str| {
        layers
            .iter()
            .find(|(l, ..)| l == layer)
            .map(|(_, suffix, ..)| format!("{project}-{suffix}"))
    };
    let bytes = |file: &str| files.get(file).map(Vec::as_slice).unwrap_or_default();
    let mut judged = BTreeMap::new();
    for side in ["F", "B"] {
        let mut mask = Vec::new();
        for kind in ["Paste", "Mask"] {
            let layer = format!("{side}.{kind}");
            let file = name(&layer).expect("LAYERS names every paste and mask layer");
            let read = gerber::read(bytes(&file))
                .map_err(|m| refused("opening", format!("the {layer} Gerber: {m}")))?;
            j::openings(&fps, &layer, &read).map_err(|m| refused("opening", m))?;
            if kind == "Mask" {
                mask = read.flashes;
            }
            judged.insert(file, j::OPENINGS);
        }
        let layer = format!("{side}.SilkS");
        let file = name(&layer).expect("LAYERS names both silkscreens");
        let read = gerber::read(bytes(&file))
            .map_err(|m| refused("silk", format!("the {layer} Gerber: {m}")))?;
        j::silk(&layer, &read, &mask).map_err(|m| refused("silk", m))?;
        judged.insert(file, j::SILK);
    }
    let pos = format!("{project}-pos.csv");
    j::position(&fps, bytes(&pos)).map_err(|m| refused("position", m))?;
    judged.insert(pos, j::POSITION);
    let cpl = format!("{project}-jlcpcb-cpl.csv");
    j::placement(&fps, bytes(&cpl)).map_err(|m| refused("placement", m))?;
    judged.insert(cpl, j::PLACEMENT);
    for layer in zoned {
        if let Some(file) = name(layer) {
            judged.insert(file, COPPER);
        }
    }
    judged.insert(format!("{project}.drl"), DRILL);
    judged.insert(elf_name(project), ELF);
    Ok(judged)
}

/// The Gerbers of the declared board (`AET-WO-4100`): today's nine, and each
/// inner copper layer after `B.Cu`, named as KiCad 10.0.7 names it
/// (`In1_Cu.g1`, `In2_Cu.g2`), its creator line on line 9 as on every copper
/// layer (measured, S1). The list follows the specification, never the
/// board, so a package cannot lose a declared layer.
pub fn gerbers(stack: &aethelgard_eda::stack::Stack) -> Vec<(String, String, usize, String)> {
    let mut out = Vec::new();
    for (layer, suffix, creator, what) in LAYERS {
        out.push((
            layer.to_owned(),
            suffix.to_owned(),
            creator,
            what.to_owned(),
        ));
        if layer == "B.Cu" {
            for (i, inner) in stack.copper[1..stack.copper.len() - 1].iter().enumerate() {
                out.push((
                    inner.clone(),
                    format!("{}.g{}", inner.replace('.', "_"), i + 1),
                    9,
                    format!(
                        "Gerber, inner copper layer {}, a plane (see Stackup)",
                        i + 1
                    ),
                ));
            }
        }
    }
    out
}

/// What the verdict states that the notes repeat: `extract`'s conditions,
/// the lifecycle lines, and the support gate's lines.
struct Stated<'a> {
    built: &'a [String],
    conditions: &'a [String],
    lifecycle: &'a [String],
    support: &'a [String],
    campaign: &'a [String],
}

/// `FAB-NOTES.md` for the package of `spec`'s board, whose drill file holds
/// `drills`, with the `extract` verdict's `conditions` and `lifecycle` lines
/// as it stated them (`AET-WO-3303`).
fn notes(
    project: &str,
    engine: &str,
    specification_sha256: &str,
    spec: &aethelgard_ir::Specification,
    stack: &aethelgard_eda::stack::Stack,
    drills: &[aethelgard_eda::fab::Drill],
    stated: &Stated<'_>,
) -> String {
    let layers = gerbers(stack);
    let described = describe(project, &layers);
    let mut text = aethelgard_eda::fab::notes(&aethelgard_eda::fab::Notes {
        project,
        engine_version: engine,
        specification_sha256,
        kicad_version: KICAD_VERSION,
        files: &described,
        stack,
        built: stated.built,
        conditions: stated.conditions,
        lifecycle: stated.lifecycle,
        drills,
        power: &aethelgard_eda::loops::conditions(spec),
        support: stated.support,
        acknowledged: &spec.acknowledge_unwitnessed,
    });
    text.push_str(&campaign_section(stated.campaign));
    text.push_str(&brown_out_step(spec.mcu.bor_level));
    text.push_str(&aethelgard_eda::fab::jlcpcb_notes(project));
    text
}

/// The notes' last section (`AET-WO-2308` (1)): every part of the emitter's
/// BOM that carries a note, by reference, so no stand-in reaches a person
/// reading the package unlabelled. The BOM and the JLCPCB BOM carry the same
/// note on the part's line; the JLCPCB placement file names the part by
/// reference only, and KiCad's, unedited, prints its value with no note, so
/// this section is its label. None for a board with no noted part, so its
/// notes keep their bytes.
fn noted(project: &str, bom: &[u8]) -> Result<String, Stop> {
    let parts = aethelgard_eda::fab::noted(bom)
        .map_err(|m| Stop::tool_error("aethelgard", format!("the BOM: {m}")))?;
    if parts.is_empty() {
        return Ok(String::new());
    }
    let mut text = format!(
        "
## Parts with a note

Each part below is not what its value alone says: a symbol stands in for the
ordered part, or no datasheet states its value. Read the note before ordering.
`{project}.bom.csv` and `{project}-jlcpcb-bom.csv` carry it on the part's line.
`{project}-jlcpcb-cpl.csv` names the part by reference only. `{project}-pos.csv` is
KiCad's placement file, unedited: it prints the part's value with no note, and
this section is its label.

"
    );
    for [reference, value, note] in parts {
        text.push_str(&format!("- {reference} ({value}): {note}\n"));
    }
    Ok(text)
}

/// The campaign's conditions (`AET-WO-2304b` §1.7, §1.11), each as its
/// verdict states it; none for a campaign that names none, so every other
/// board's notes keep their bytes.
fn campaign_section(conditions: &[String]) -> String {
    if conditions.is_empty() {
        return String::new();
    }
    let mut text = String::from(
        "\n## What the fault campaign does not claim\n\nEach as the campaign's verdicts state it:\n\n",
    );
    for c in conditions {
        text.push_str(&format!("- {c}\n"));
    }
    text
}

/// The three values of `FLASH_OPTSR_CUR` on record (`AET-WO-4230` R8, the
/// architect's ruling on Q-J), each with `BOR_LEV` `00`: they agree in the
/// low 16 bits only, so no fixed word is written.
/// - read on the bench: `AET-WO-3302`, a NUCLEO-H753ZI rev V, 2026-11-16
///   05:00 UTC;
/// - RM0433 Rev 9 Table 21 (p. 177), the factory word with the
///   part-dependent bits 28:27 and 20:19 (`X` in the table) at 0;
/// - Renode 1.17.0's model (`AET-WO-4230` FEEDBACK §2, measured).
const OPTSR_BENCH: u32 = 0x1BC6_AAF0;
const OPTSR_TABLE_21: u32 = 0x0006_AAF0;
const OPTSR_RENODE: u32 = 0x0406_AAF0;

/// The factory step that programs the declared brown-out level and reads it
/// back (`AET-WO-4230` §1.6): none for level 0, which is the factory value
/// (RM0433 Rev 9 Table 21, p. 177). The firmware never programs option
/// bytes; it reads `FLASH_OPTSR_CUR` into its boot record. The step is a
/// read-modify-write of the word as read, the only correct procedure (the
/// architect's ruling on Q-J), and cites the three values on record. Every address,
/// key and bit is RM0433 Rev 9's, at the section and page named in the
/// text; no programmer's command is cited, because ST's STM32CubeProgrammer
/// manual (UM2237) is not held, and the architect ruled it is not fetched
/// (Q-J).
fn brown_out_step(level: u8) -> String {
    if level == 0 {
        return String::new();
    }
    let bits = format!("{:02b}", level & 3);
    let (k1, k2) = (
        aethelgard_twin::boot::OPTKEY1,
        aethelgard_twin::boot::OPTKEY2,
    );
    let bench = OPTSR_BENCH | u32::from(level & 3) << 2;
    let lines = [
        String::new(),
        "## Brown-out level".to_owned(),
        String::new(),
        format!("The specification declares brown-out reset level {level} (`mcu.bor_level`). A"),
        "part leaves the factory at level 0 (RM0433 Rev 9 Table 21, p. 177), and the".to_owned(),
        "firmware reads the level but never programs option bytes, so each part is".to_owned(),
        "programmed once, before the board is used, and read back:".to_owned(),
        String::new(),
        "1. Read `FLASH_OPTSR_CUR` (0x5200201C; RM0433 Rev 9 §4.9.8, p. 212).".to_owned(),
        format!("2. Write 0x{k1:08X}, then 0x{k2:08X}, to `FLASH_OPTKEYR` (0x52002008) to"),
        "   unlock `FLASH_OPTCR` (§4.5.1, p. 182).".to_owned(),
        "3. Write to `FLASH_OPTSR_PRG` (0x52002020) the word read in step 1 with".to_owned(),
        format!("   bits 3:2 (`BOR_LEV`) set to `{bits}` and every other bit as read: the"),
        "   reserved bits must keep their reset value, and `RDP` (bits 15:8) must".to_owned(),
        "   stay 0xAA, since any other value raises the readout protection level".to_owned(),
        "   (§4.9.9, pp. 215-216). Read-modify-write of the word as read is the only".to_owned(),
        "   procedure: no fixed word is right for every part. Three values are on".to_owned(),
        "   record, each with `BOR_LEV` 00, and they agree only in bits 15:0:".to_owned(),
        format!("   - 0x{OPTSR_BENCH:08X}, read on the bench (AET-WO-3302, NUCLEO-H753ZI rev V,"),
        format!("     2026-11-16 05:00 UTC), for which the word to write is 0x{bench:08X};"),
        format!("   - 0x{OPTSR_TABLE_21:08X}, RM0433 Rev 9 Table 21 (p. 177), the factory word"),
        "     with its part-dependent bits 28:27 and 20:19 at 0;".to_owned(),
        format!("   - 0x{OPTSR_RENODE:08X}, the twin's model (Renode 1.17.0)."),
        "4. Set `OPTSTART` (`FLASH_OPTCR`, 0x52002018, bit 1), wait until `OPT_BUSY`".to_owned(),
        "   (`FLASH_OPTSR_CUR` bit 0) reads 0 (§4.4.3, p. 175), then set `OPTLOCK`".to_owned(),
        "   (`FLASH_OPTCR` bit 0).".to_owned(),
        format!("5. Read `FLASH_OPTSR_CUR` again: bits 3:2 must read `{bits}`. The firmware's"),
        format!("   boot record then holds the same word, and a level other than {level} is"),
        "   `BrownOutLevelNotProgrammed`.".to_owned(),
        String::new(),
        "No programmer's command is given: ST's STM32CubeProgrammer user manual".to_owned(),
        "(UM2237), which would state its option-byte syntax, is not held, and none".to_owned(),
        "is cited here.".to_owned(),
    ];
    lines.join("\n") + "\n"
}

/// Every file of the package but the notes and the manifest, with what it is.
fn describe<'a>(
    project: &str,
    layers: &'a [(String, String, usize, String)],
) -> Vec<(String, &'a str)> {
    let mut out: Vec<(String, &'a str)> = layers
        .iter()
        .map(|(_, suffix, _, what)| (format!("{project}-{suffix}"), what.as_str()))
        .collect();
    out.extend([
        (format!("{project}.drl"), "Excellon drill file"),
        (
            format!("{project}-pos.csv"),
            "placement: reference, value, package, X and Y in mm, rotation, side",
        ),
        (
            format!("{project}.bom.csv"),
            "bill of materials, as `aethelgard emit` writes it",
        ),
        (
            format!("{project}-jlcpcb-bom.csv"),
            "bill of materials in JLCPCB's upload format, its part number empty (below)",
        ),
        (
            format!("{project}-jlcpcb-cpl.csv"),
            "placement in JLCPCB's upload format, rotation in KiCad's frame (below)",
        ),
        (
            elf_name(project),
            "firmware: the ELF `build` produced, whose sha256 is the verdict's `elf_sha256`",
        ),
    ]);
    out.sort();
    out
}

/// The sandbox report naming the weaker of two runs: a boundary holds for
/// the package only if it held for every export.
fn weaker(a: run::SandboxReport, b: run::SandboxReport) -> run::SandboxReport {
    if a.uid_boundary && !b.uid_boundary {
        b
    } else {
        a
    }
}

/// `name`, a file KiCad wrote into `dir`, through the one reader.
fn output(dir: &Path, name: &str) -> Result<Vec<u8>, Stop> {
    run::tool_output(TOOL, name, dir, &dir.join(name), MAX_CAPTURE as u64)
}

/// `s` has exactly the shape `pattern` gives: `d` is an ASCII digit, `s` a
/// sign (`+` or `-`), and any other character itself.
fn shaped(s: &str, pattern: &str) -> bool {
    s.len() == pattern.len()
        && s.bytes().zip(pattern.bytes()).all(|(c, p)| match p {
            b'd' => c.is_ascii_digit(),
            b's' => c == b'+' || c == b'-',
            _ => c == p,
        })
}

/// Whether `line` carries anything that reads as a date or a time of day:
/// `dddd-dd-dd` or `dd:dd:dd` anywhere in it.
fn dated(line: &str) -> bool {
    let b = line.as_bytes();
    (0..b.len()).any(|i| {
        let at = |pat: &str| b.len() >= i + pat.len() && shaped(&line[i..i + pat.len()], pat);
        at("dddd-dd-dd") || at("dd:dd:dd")
    })
}

/// KiCad's two clock lines, deleted (ruling on PR #103, conditions 1 and 2).
///
/// The file must be ASCII with `\n` line ends. Line 1 must be
/// `%TF.GenerationSoftware,KiCad,Pcbnew,10.0.7*%`; line 2
/// `%TF.CreationDate,<YYYY-MM-DDThh:mm:ss±hh:mm>*%`; line `creator` (9, or
/// 8 for the outline, [`LAYERS`])
/// `G04 Created by KiCad (PCBNEW 10.0.7) date <YYYY-MM-DD hh:mm:ss>*`. No
/// other line may name a creation date or KiCad's creator line, or carry
/// anything that reads as a date or a time of day. The two lines are
/// deleted, never rewritten; every other byte is kept.
pub fn strip_clock(raw: &[u8], creator: usize) -> Result<Vec<u8>, String> {
    let text = std::str::from_utf8(raw)
        .ok()
        .filter(|t| t.is_ascii())
        .ok_or("it is not ASCII")?;
    if text.contains('\r') {
        return Err("it has a carriage return".to_owned());
    }
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let at = creator
        .checked_sub(1)
        .filter(|i| *i > 1)
        .ok_or("no creator line")?;
    if lines.len() <= at + 1 || lines.iter().any(|l| !l.ends_with('\n')) {
        return Err("its header is not complete lines".to_owned());
    }
    let body = |i: usize| lines[i].strip_suffix('\n').unwrap_or(lines[i]);
    let software = format!("%TF.GenerationSoftware,KiCad,Pcbnew,{KICAD_VERSION}*%");
    if body(0) != software {
        return Err(format!("line 1 is not {software}"));
    }
    let created = body(1)
        .strip_prefix("%TF.CreationDate,")
        .and_then(|r| r.strip_suffix("*%"));
    if !created.is_some_and(|d| shaped(d, "dddd-dd-ddTdd:dd:ddsdd:dd")) {
        return Err("line 2 is not %TF.CreationDate,<ISO 8601 with offset>*%".to_owned());
    }
    let prefix = format!("G04 Created by KiCad (PCBNEW {KICAD_VERSION}) date ");
    let date = body(at)
        .strip_prefix(prefix.as_str())
        .and_then(|r| r.strip_suffix('*'));
    if !date.is_some_and(|d| shaped(d, "dddd-dd-dd dd:dd:dd")) {
        return Err(format!(
            "line {creator} is not {prefix}<YYYY-MM-DD hh:mm:ss>*"
        ));
    }
    let mut out = Vec::with_capacity(raw.len());
    for (i, line) in lines.iter().enumerate() {
        if i == 1 || i == at {
            continue;
        }
        if line.contains("CreationDate") || line.contains("Created by") || dated(line) {
            return Err(format!(
                "line {} carries a date or a time of day (a name from the specification can put one there)",
                i + 1
            ));
        }
        out.extend_from_slice(line.as_bytes());
    }
    Ok(out)
}

/// Whether a copper Gerber carries a region (`G36`…`G37`) of `net`: KiCad
/// writes a filled zone as `%TO.N,<net>*%` then `G36*`, its outline, and
/// `G37*` (ruling condition 8).
pub fn pours(gerber: &[u8], net: &str) -> bool {
    let text = String::from_utf8_lossy(gerber);
    let lines: Vec<&str> = text.lines().collect();
    let attribute = format!("%TO.N,{net}*%");
    lines
        .windows(2)
        .enumerate()
        .any(|(i, w)| w[0] == attribute && w[1] == "G36*" && lines[i + 2..].contains(&"G37*"))
}

/// JLCPCB's BOM and placement file (`AET-WO-1604` §1.3, ruled on PR #199).
/// A part on the bottom side refuses the package by its reference, exit 3,
/// `BottomSidePart`: JLCPCB states no bottom-side convention, and no row is
/// written that cannot be filled (`INV-06`). Inputs that are not what KiCad
/// and the emitter write are `ToolError`.
fn jlcpcb(bom: &[u8], pos: &[u8]) -> Result<(Vec<u8>, Vec<u8>), Stop> {
    use aethelgard_eda::fab::JlcpcbRefusal;
    match aethelgard_eda::fab::jlcpcb(bom, pos) {
        Ok((b, c)) => Ok((b.into_bytes(), c.into_bytes())),
        Err(JlcpcbRefusal::BottomSide(reference)) => Err(Stop {
            code: crate::EXIT_UNREADABLE,
            kind: "BottomSidePart",
            message: format!(
                "`{reference}` is placed on the bottom side, and JLCPCB's assembly pages state no bottom-side convention (mirrored X, rotation seen from below): no placement row is written that cannot be filled, so no package is written"
            ),
            id: Some(reference),
        }),
        Err(JlcpcbRefusal::Malformed(m)) => {
            Err(Stop::tool_error(TOOL, format!("the JLCPCB files: {m}")))
        }
    }
}

/// `MANIFEST.json`: every other file's sha256, the specification's and the
/// topology's, the scenarios the run was given, and the sha256 of the
/// verdict line the same `verify` call prints without `--fab-out` or
/// `--against-fab`. That verdict carries each gate's sandbox report, so a run
/// under another uid or user namespace prints another (adversarial A2).
#[derive(Serialize)]
struct Manifest<'a> {
    project: &'a str,
    specification_sha256: &'a str,
    topology_sha256: &'a str,
    /// Each `--scenarios` file, in the order given: its name and sha256.
    scenarios: &'a [Scenario],
    /// Each precondition of the package and its state (`AET-WO-3303` §1.1),
    /// as the verdict's `fab.preconditions` states them.
    preconditions: &'a [Precondition],
    verdict_sha256: String,
    files: BTreeMap<&'a str, String>,
    /// Each file a judge compared with the judged board, and its judge
    /// (`AET-WO-4434`). Last, so a package written before it differs only
    /// by this block (`rebind`).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    judged: BTreeMap<&'a str, &'a str>,
}

/// One precondition of a package: `met`, or `unmet` with what fails it.
#[derive(Serialize, Clone)]
pub struct Precondition {
    pub precondition: &'static str,
    pub state: &'static str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unmet: Vec<String>,
    /// Coverage: each bus no device uses, named and not blocking
    /// (`AET-WO-3303` D1, ruled (c)).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub no_device: Vec<String>,
}

impl Precondition {
    pub fn of(precondition: &'static str, unmet: Vec<String>) -> Self {
        let state = if unmet.is_empty() { "met" } else { "unmet" };
        Self {
            precondition,
            state,
            unmet,
            no_device: Vec::new(),
        }
    }
}

/// The readiness gate's precondition row (`AET-WO-4418` V4), the last: `met`
/// when `aethelgard_cli::readiness` found no gap, else `unmet` naming the
/// first gap's id. `--fab-out` is refused on a gap before any gate, so only
/// `--against-fab` and `--rebind` derive it `unmet`.
pub const FABRICATION_READY: &str = "fabrication_ready";

/// One scenario the emitting run was given.
#[derive(Serialize)]
pub struct Scenario {
    pub scenario: String,
    pub sha256: String,
}

/// What the manifest names beside the files.
pub struct Named<'a> {
    pub project: &'a str,
    pub specification_sha256: &'a str,
    pub topology_sha256: &'a str,
    pub scenarios: &'a [Scenario],
    pub preconditions: &'a [Precondition],
    /// The verdict line the same call prints without the fab flags.
    pub verdict_line: &'a str,
    /// [`Exported::judged`].
    pub judged: &'a BTreeMap<String, &'static str>,
}

/// The manifest's bytes.
pub fn manifest(n: &Named<'_>, files: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    let m = Manifest {
        project: n.project,
        specification_sha256: n.specification_sha256,
        topology_sha256: n.topology_sha256,
        scenarios: n.scenarios,
        preconditions: n.preconditions,
        verdict_sha256: tree::sha256(n.verdict_line.as_bytes()),
        files: files
            .iter()
            .map(|(name, bytes)| (name.as_str(), tree::sha256(bytes)))
            .collect(),
        judged: n
            .judged
            .iter()
            .map(|(name, judge)| (name.as_str(), *judge))
            .collect(),
    };
    let mut out = serde_json::to_vec_pretty(&m).expect("a manifest serializes");
    out.push(b'\n');
    out
}

#[cfg(test)]
mod tests {

    /// `AET-WO-2308` (1): every part the emitter's BOM notes is listed by
    /// reference with its note as the BOM states it (D1's declared bulk,
    /// with RFC 4180 quoting and commas, and W25Q's symbol stand-in); a part
    /// with no note is not listed, and a BOM with none adds no byte.
    #[test]
    fn the_notes_list_every_part_the_bom_notes_and_only_those() {
        let head = "Reference,Value,Footprint,Symbol,Note\r\n";
        let d1 = "CVM2 declared, TI SLVSDS7B DRV8876 states no value: D1 fixture stand-in, not a design: SLVSDS7B 9.1 p. 31 leaves CVM2 to system testing";
        let w25q = "symbol Memory_Flash:W25Q32JVSS stands in for W25Q64JVSSIQ: same family, same SOIC-8 208-mil pinout (AET-WO-1300 D2)";
        let r1 = "R1,2k2,Resistor_SMD:R_0402_1005Metric,Device:R,\r\n";
        let bom = format!(
            "{head}C2,10u 50V GCM32EC71H106KA03,Capacitor_SMD:C_1210_3225Metric,Device:C,\"{d1}\"\r\n{r1}U4,W25Q64JVSSIQ,Package_SO:SOIC-8_5.3x5.3mm_P1.27mm,Memory_Flash:W25Q32JVSS,\"{w25q}\"\r\n"
        );
        let text = noted("p", bom.as_bytes()).unwrap();
        assert!(text.starts_with("\n## Parts with a note\n"), "{text}");
        assert!(
            text.ends_with(&format!(
                "\n\n- C2 (10u 50V GCM32EC71H106KA03): {d1}\n- U4 (W25Q64JVSSIQ): {w25q}\n"
            )),
            "{text}"
        );
        for file in [
            "`p.bom.csv`",
            "`p-jlcpcb-bom.csv`",
            "`p-pos.csv`",
            "`p-jlcpcb-cpl.csv`",
        ] {
            assert!(text.contains(file), "{file}");
        }
        assert!(
            text.contains("`p-pos.csv` is\nKiCad's placement file, unedited: it prints the part's value with no note"),
            "{text}"
        );
        assert!(!text.contains("R1"), "{text}");
        assert_eq!(noted("p", format!("{head}{r1}").as_bytes()).unwrap(), "");
        assert!(noted("p", b"Reference,Value\r\n").is_err());
    }

    /// `AET-WO-2304b` §2: FAB-NOTES states every campaign condition
    /// verbatim, in a section of its own; a campaign with none adds no byte.
    #[test]
    fn the_campaign_s_conditions_are_stated_verbatim_and_only_when_there_are_some() {
        assert_eq!(campaign_section(&[]), "");
        let conditions = [
            "The battery's load is the tree's declared static load; no motor current is commanded, so no reboot loop is shown or excluded.".to_owned(),
            "`VDD_5V` below its band is rendered as its consumers' absence (CRSF and MAVLINK RX open).".to_owned(),
        ];
        let text = campaign_section(&conditions);
        assert!(text.starts_with("\n## What the fault campaign does not claim\n"));
        for c in &conditions {
            assert!(text.contains(&format!("- {c}\n")), "{text}");
        }
    }

    use super::*;

    /// The first 20 lines of two layers, as KiCad 10.0.7 wrote them in the
    /// §1.1 spike (run A-1). Only header lines are committed, never a whole
    /// layer. A KiCad bump that changes them fails here.
    const REAL: &str = include_str!("../tests/fixtures/fab/kicad-10.0.7-F_Cu-header.gtl");
    const OUTLINE: &str = include_str!("../tests/fixtures/fab/kicad-10.0.7-Edge_Cuts-header.gm1");

    #[test]
    fn a_real_header_loses_exactly_its_two_clock_lines() {
        for (text, creator) in [(REAL, 9), (OUTLINE, 8)] {
            let out = strip_clock(text.as_bytes(), creator).unwrap();
            let want: String = text
                .split_inclusive('\n')
                .enumerate()
                .filter(|(i, _)| *i != 1 && *i != creator - 1)
                .map(|(_, l)| l)
                .collect();
            assert_eq!(String::from_utf8(out).unwrap(), want);
            assert_eq!(want.lines().count() + 2, text.lines().count());
        }
        // Each layer's creator line is where it was measured, and nowhere else.
        assert!(strip_clock(OUTLINE.as_bytes(), 9).is_err());
        assert!(strip_clock(REAL.as_bytes(), 8).is_err());
        assert_eq!(
            LAYERS.iter().map(|l| l.2).collect::<Vec<_>>(),
            [9, 9, 9, 9, 9, 9, 9, 9, 8]
        );
    }

    fn with(edit: impl Fn(&mut Vec<String>)) -> Vec<u8> {
        let mut lines: Vec<String> = REAL.split_inclusive('\n').map(str::to_owned).collect();
        edit(&mut lines);
        lines.concat().into_bytes()
    }

    /// Ruling condition 2: every departure is refused.
    #[test]
    fn every_departure_from_the_measured_header_is_refused() {
        let date2 = REAL.lines().nth(1).unwrap().to_owned() + "\n";
        let date9 = REAL.lines().nth(8).unwrap().to_owned() + "\n";
        let cases: Vec<(&str, Vec<u8>)> = vec![
            ("line 2 missing", with(|l| drop(l.remove(1)))),
            ("line 9 missing", with(|l| drop(l.remove(8)))),
            ("line 2 moved", with(|l| l.swap(1, 2))),
            ("line 9 moved", with(|l| l.swap(8, 9))),
            ("a second line 2", with(|l| l.insert(12, date2.clone()))),
            ("a second line 9", with(|l| l.insert(12, date9.clone()))),
            (
                "a date in a comment",
                with(|l| l.insert(12, "G04 2026-11-13*\n".to_owned())),
            ),
            (
                "a time in a comment",
                with(|l| l.insert(12, "G04 at 03:32:32*\n".to_owned())),
            ),
            (
                "another version on line 9",
                with(|l| l[8] = l[8].replace("10.0.7", "10.0.8")),
            ),
            (
                "another version on line 1",
                with(|l| l[0] = l[0].replace("10.0.7", "10.0.8")),
            ),
            (
                "line 2 without its offset",
                with(|l| l[1] = l[1].replace("+00:00", "")),
            ),
            (
                "line 2 as a comment (--no-x2)",
                with(|l| {
                    l[1] = l[1]
                        .replace("%TF.CreationDate,", "G04 #@! TF.CreationDate,")
                        .replace("*%", "*")
                }),
            ),
            (
                "line 9 with text after its date",
                with(|l| l[8] = l[8].replace("32*", "32 X*")),
            ),
            (
                "a carriage return",
                with(|l| l[3] = l[3].replace('\n', "\r\n")),
            ),
            (
                "not ASCII",
                with(|l| l[3] = l[3].replace("Original", "Originál")),
            ),
            ("no final newline", REAL.trim_end().as_bytes().to_vec()),
            (
                "too short",
                REAL.lines()
                    .take(9)
                    .collect::<Vec<_>>()
                    .join("\n")
                    .into_bytes(),
            ),
        ];
        for (what, bytes) in cases {
            assert!(strip_clock(&bytes, 9).is_err(), "{what} was accepted");
        }
        assert!(strip_clock(REAL.as_bytes(), 0).is_err());
        assert!(strip_clock(REAL.as_bytes(), 2).is_err());
    }

    #[test]
    fn a_date_or_time_anywhere_in_a_line_is_found() {
        for line in ["2026-11-13", "x 1999-01-02 y", "03:32:32", "aT12:00:00Z"] {
            assert!(dated(line), "{line}");
        }
        for line in [
            "X112625000Y-97625000D01*",
            "%TF.ProjectId,input,696e7075-742e-46b6-9963-61645f706362,rev?*%",
            "%ADD10RoundRect,0.100000X-0.437500X-0.300000*%",
            "12:34",
        ] {
            assert!(!dated(line), "{line}");
        }
    }

    /// Condition 8: the pour is a region of the zone's net.
    #[test]
    fn a_zone_is_poured_only_as_a_region_of_its_net() {
        let poured = b"%TA.AperFunction,Conductor*%\n%TO.N,GND*%\nG36*\nX1Y1D02*\nG37*\n";
        assert!(pours(poured, "GND"));
        assert!(!pours(poured, "VDD_3V3"));
        assert!(!pours(b"%TO.N,GND*%\nX1Y1D03*\n", "GND"));
        assert!(!pours(b"%TO.N,GND*%\nX1Y1D03*\nG37*\n", "GND"));
        assert!(!pours(b"%TO.N,GND*%\nG36*\nX1Y1D02*\n", "GND"));
        assert!(!pours(b"G36*\n%TO.N,GND*%\nG37*\n", "GND"));
    }

    #[test]
    fn the_manifest_is_byte_stable_and_names_every_file() {
        let files = BTreeMap::from([
            ("b".to_owned(), b"2".to_vec()),
            ("a".to_owned(), b"1".to_vec()),
        ]);
        let scenarios = [Scenario {
            scenario: "s1".to_owned(),
            sha256: "ab".to_owned(),
        }];
        let named = Named {
            project: "p",
            specification_sha256: "s",
            topology_sha256: "t",
            scenarios: &scenarios,
            preconditions: &[
                Precondition::of("met_one", Vec::new()),
                Precondition::of("unmet_one", vec!["a".to_owned()]),
            ],
            verdict_line: "{\"ok\":true}",
            judged: &BTreeMap::from([("a".to_owned(), DRILL)]),
        };
        let m = manifest(&named, &files);
        assert_eq!(m, manifest(&named, &files));
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&m).unwrap()["scenarios"],
            serde_json::json!([{"scenario": "s1", "sha256": "ab"}])
        );
        let v: serde_json::Value = serde_json::from_slice(&m).unwrap();
        assert_eq!(v["verdict_sha256"], tree::sha256(b"{\"ok\":true}"));
        // `AET-WO-3303` §1.1: the package itself names each precondition.
        assert_eq!(
            v["preconditions"],
            serde_json::json!([
                {"precondition": "met_one", "state": "met"},
                {"precondition": "unmet_one", "state": "unmet", "unmet": ["a"]}
            ])
        );
        assert_eq!(v["files"]["a"], tree::sha256(b"1"));
        assert_eq!(v["files"].as_object().unwrap().len(), 2);
        // `AET-WO-4434`: each judged file and its judge, last.
        assert_eq!(v["judged"], serde_json::json!({"a": DRILL}));
        assert!(
            m.ends_with(format!("  \"judged\": {{\n    \"a\": \"{DRILL}\"\n  }}\n}}\n").as_bytes())
        );
    }

    /// `AET-WO-1604` §1.3, on KiCad 10.0.7's placement file and the
    /// emitter's BOM for Sentinel-01 as ordered (the committed package at
    /// `ac5f8c8`): the JLCPCB files carry exactly what those two say, with
    /// the part number empty for every kind of part and KiCad's rotation
    /// normalised, never offset (adversarial: no column holds a guess).
    #[test]
    fn the_jlcpcb_files_from_real_kicad_output_carry_nothing_invented() {
        let pos = include_bytes!("../tests/fixtures/fab/kicad-10.0.7-sentinel-01-bench-pos.csv");
        let bom = include_bytes!("../tests/fixtures/fab/emit-sentinel-01-bench.bom.csv");
        let (b, c) = jlcpcb(bom, pos).unwrap();
        let (b, c) = (String::from_utf8(b).unwrap(), String::from_utf8(c).unwrap());
        let b: Vec<&str> = b.strip_suffix("\r\n").unwrap().split("\r\n").collect();
        let c: Vec<&str> = c.strip_suffix("\r\n").unwrap().split("\r\n").collect();
        // `AET-WO-2308` (1): the sample's four columns, then `Note`.
        assert_eq!(
            b[0],
            "Comment,Designator,Footprint,JLCPCB Part #（optional）,Note"
        );
        assert_eq!(c[0], "Designator,Mid X,Mid Y,Layer,Rotation");
        // 13 kinds of part over 39 references (FEEDBACK §4, measured).
        assert_eq!(b.len(), 1 + 13);
        assert_eq!(
            b[1],
            "100n,\"C1,C2,C3,C4,C5,C6,C7,C8,C9,C10,C11,C13,C15,C19,C20,C21,C22\",C_0402_1005Metric,,"
        );
        // No part number is written; only U4, whose symbol stands in for
        // the ordered part, carries a note.
        for row in &b[1..] {
            assert!(
                row.ends_with(",,") || row.starts_with("W25Q64JVSSIQ,"),
                "a part number or a note was written: {row}"
            );
        }
        assert!(b.contains(&"TMP117xxDRV,\"U3\",WSON-6-1EP_2x2mm_P0.65mm_EP1x1.6mm,,"));
        assert!(b.contains(&"W25Q64JVSSIQ,\"U4\",SOIC-8_5.3x5.3mm_P1.27mm,,\"symbol Memory_Flash:W25Q32JVSS stands in for W25Q64JVSSIQ: same family, same SOIC-8 208-mil pinout (AET-WO-1300 D2)\""));
        // Every placement row, one for one, in KiCad's order.
        let kicad = aethelgard_eda::fab::placement(pos).unwrap();
        assert_eq!(c.len(), 1 + kicad.len());
        assert_eq!(kicad.len(), 39);
        for (row, k) in c[1..].iter().zip(&kicad) {
            let r = match k.rotation {
                "-90.000000" => "270",
                "0.000000" => "0",
                "90.000000" => "90",
                "180.000000" => "180",
                other => panic!("a rotation this fixture does not hold: {other}"),
            };
            assert_eq!(
                *row,
                format!("\"{}\",{}mm,{}mm,T,{r}", k.reference, k.x, k.y),
                "{row}"
            );
        }
    }

    #[test]
    fn a_bottom_side_part_refuses_the_package_by_name() {
        let pos = b"Ref,Val,Package,PosX,PosY,Rot,Side\n\"R1\",\"1k\",\"R_0402_1005Metric\",1.000000,-2.000000,0.000000,bottom\n";
        let bom = b"Reference,Value,Footprint,Symbol,Note\r\nR1,1k,Resistor_SMD:R_0402_1005Metric,Device:R,\r\n";
        let stop = jlcpcb(bom, pos).unwrap_err();
        assert_eq!(
            (stop.code, stop.kind),
            (crate::EXIT_UNREADABLE, "BottomSidePart")
        );
        assert_eq!(stop.id.as_deref(), Some("R1"));
        assert!(
            stop.message.contains("bottom-side convention"),
            "{}",
            stop.message
        );
    }

    #[test]
    fn the_notes_describe_every_file_and_the_package_names_them_after_the_project() {
        let spec: aethelgard_ir::Specification =
            serde_json::from_str(&repo_file("examples/sentinel-01-minimal.json")).unwrap();
        let layers = gerbers(&aethelgard_eda::stack::Stack::of(&spec).unwrap());
        let d = describe("p", &layers);
        assert_eq!(d.len(), LAYERS.len() + 6);
        assert!(
            d.iter()
                .all(|(n, _)| n.starts_with("p-") || n.starts_with("p."))
        );
    }

    /// The tool `derive` expects of a board whose only holes are `n` routed
    /// vias at the board's own rule.
    fn vias_only(n: usize) -> Vec<aethelgard_eda::fab::Drill> {
        vias_at((0..n as i64).map(|i| (i * 1_000_000, 0)).collect())
    }

    /// The same, its vias at `at` (board coordinates, nm, sorted).
    fn vias_at(at: Vec<(i64, i64)>) -> Vec<aethelgard_eda::fab::Drill> {
        vec![aethelgard_eda::fab::Drill {
            drill_nm: aethelgard_eda::route::DRILL_NM,
            hole: aethelgard_eda::fab::Hole::Via,
            what: vec![(
                aethelgard_eda::fab::Drilled::Routed {
                    via_nm: aethelgard_eda::route::VIA_NM,
                },
                at.len(),
            )],
            at,
        }]
    }

    /// A drill file's hits as board coordinates (nm, Y down), read here
    /// independently of `fab::holes`: `X<mm>Y<mm>` with Y up.
    fn hits(drl: &[u8]) -> Vec<(i64, i64)> {
        let nm = |t: &str| -> i64 {
            let (neg, t) = t.strip_prefix('-').map_or((false, t), |r| (true, r));
            let (w, f) = t.split_once('.').unwrap();
            let v =
                w.parse::<i64>().unwrap() * 1_000_000 + format!("{f:0<6}").parse::<i64>().unwrap();
            if neg { -v } else { v }
        };
        let mut at: Vec<(i64, i64)> = std::str::from_utf8(drl)
            .unwrap()
            .lines()
            .filter_map(|l| l.strip_prefix('X')?.split_once('Y'))
            .map(|(x, y)| (nm(x), -nm(y)))
            .collect();
        at.sort_unstable();
        at
    }

    /// `AET-WO-4300d2` §2: every existing board's package is byte-identical.
    /// KiCad's files pass through unchanged, so only `FAB-NOTES.md` (and the
    /// manifest's hash of it) could move. Each golden is the notes the code
    /// before `AET-WO-4300d2` wrote for that specification (captured at
    /// 9ce769c, same project, engine version and specification hash), and
    /// today's notes for its via-only board are those bytes: 2 layers, 4
    /// layers, and a net class with its own via (the clause that sentence
    /// carries).
    #[test]
    fn a_via_only_boards_notes_are_byte_identical_to_before_4300d2() {
        for (spec, project, golden) in [
            (
                "examples/sentinel-01-minimal.json",
                "sentinel-01",
                include_str!("../tests/fixtures/fab/notes-before-4300d2-sentinel-01-minimal.md"),
            ),
            (
                "crates/aethelgard-cli/tests/fixtures/four-layer.json",
                "sentinel-01-4l",
                include_str!("../tests/fixtures/fab/notes-before-4300d2-four-layer.md"),
            ),
            (
                "crates/aethelgard-cli/tests/fixtures/four-layer-power.json",
                "p",
                include_str!("../tests/fixtures/fab/notes-before-4300d2-four-layer-power.md"),
            ),
        ] {
            let spec: aethelgard_ir::Specification =
                serde_json::from_str(&repo_file(spec)).unwrap();
            // The conditions the code before 4300d2 wrote for these boards
            // (none declares off-board capacitance), which an `extract`
            // verdict now hands the notes (`AET-WO-3303`); no lifecycle line.
            let stated = aethelgard_eda::extract::conditions(
                &aethelgard_eda::stack::Stack::of(&spec).unwrap(),
            );
            // `AET-WO-4230` §1.6: a board declaring a brown-out level adds
            // its factory step after the files, and nothing else moves.
            // `AET-WO-1604` §1.3: the two JLCPCB files join the file list,
            // which is sorted by name, and their section ends the notes.
            let pos = format!("- `{project}-pos.csv`:");
            let golden = golden.replace(
                &pos,
                &format!(
                    "- `{project}-jlcpcb-bom.csv`: bill of materials in JLCPCB's upload format, its part number empty (below)\n\
                     - `{project}-jlcpcb-cpl.csv`: placement in JLCPCB's upload format, rotation in KiCad's frame (below)\n{pos}"
                ),
            );
            let golden = format!(
                "{golden}{}{}",
                brown_out_step(spec.mcu.bor_level),
                aethelgard_eda::fab::jlcpcb_notes(project)
            );
            // `AET-WO-4240v` §1.7: the PWR and FLASH.ACR acknowledgements are
            // listed first, before the brown-out row, and nothing else moves.
            // Each acknowledgement a work order added, as the notes list it.
            let added_by = |wo: &str| -> String {
                spec.acknowledge_unwitnessed
                    .iter()
                    .filter(|a| a.reason.contains(wo))
                    .map(|a| format!("{}\n", aethelgard_eda::fab::acknowledged_line(a)))
                    .collect()
            };
            let added = added_by("AET-WO-4240v");
            let golden = golden.replacen(
                "- `FLASH.OPTSR_CUR`",
                &format!("{added}- `FLASH.OPTSR_CUR`"),
                1,
            );
            // `AET-WO-4240e` Q8 and Q11: `RCC.CR`'s two acknowledgements, where
            // its one entry was.
            let switch = added_by("AET-WO-4240e");
            let golden: String = golden
                .split_inclusive('\n')
                .map(|l| {
                    if l.starts_with("- `RCC.CR` (ignored-by-model)") {
                        switch.as_str()
                    } else {
                        l
                    }
                })
                .collect();
            for n in [1, 64] {
                assert_eq!(
                    notes(
                        project,
                        "0.1.0",
                        "SPEC_SHA",
                        &spec,
                        &aethelgard_eda::stack::Stack::of(&spec).unwrap(),
                        &vias_only(n),
                        &Stated {
                            built: &[],
                            conditions: &stated,
                            lifecycle: &[],
                            support: &[],
                            campaign: &[],
                        },
                    ),
                    golden,
                    "{project}"
                );
            }
        }
    }

    /// `AET-WO-4230` §1.6, WO §5.3 (a package with no factory step): a level
    /// above 0 carries the step that programs it, its exact factory word and
    /// the read-back; level 0, the factory value, carries none. The step's
    /// addresses, keys and bits are the header's and the twin's.
    #[test]
    fn a_declared_brown_out_level_adds_its_factory_step_and_level_0_none() {
        assert_eq!(brown_out_step(0), "");
        let step = brown_out_step(3);
        assert!(step.starts_with(
            "\n## Brown-out level\n\nThe specification declares brown-out reset level 3"
        ));
        for want in [
            "bits 3:2 (`BOR_LEV`) set to `11`",
            // `AET-WO-4230` R8: the three values on record, and the one
            // procedure.
            "Read-modify-write of the word as read is the only\n   procedure",
            "   - 0x1BC6AAF0, read on the bench (AET-WO-3302, NUCLEO-H753ZI rev V,\n     2026-11-16 05:00 UTC), for which the word to write is 0x1BC6AAFC;",
            "   - 0x0006AAF0, RM0433 Rev 9 Table 21 (p. 177)",
            "   - 0x0406AAF0, the twin's model (Renode 1.17.0).",
            "bits 3:2 must read `11`",
            "a level other than 3 is\n   `BrownOutLevelNotProgrammed`",
            "Write 0x08192A3B, then 0x4C5D6E7F, to `FLASH_OPTKEYR` (0x52002008)",
            "No programmer's command is given",
        ] {
            assert!(step.contains(want), "{want}: {step}");
        }
        assert!(brown_out_step(1).contains("the word to write is 0x1BC6AAF4;"));
        assert!(!step.contains("0x0006AAFC"), "no fixed word from the table");
        assert!(brown_out_step(2).contains("set to `10`"));
        // The addresses the text states are the header's.
        let f = aethelgard_svd_hal::cmsis::register_facts().unwrap();
        let flash = f.layout("FLASH").unwrap();
        let base = f.base("FLASH_R").unwrap();
        for (reg, at) in [
            ("OPTKEYR", 0x5200_2008u32),
            ("OPTCR", 0x5200_2018),
            ("OPTSR_CUR", 0x5200_201C),
            ("OPTSR_PRG", 0x5200_2020),
        ] {
            assert_eq!(base + flash.offset(reg, 0).unwrap(), at, "{reg}");
            assert!(
                step.contains(&format!("{at:#010X}").replace("0X", "0x")),
                "{reg}"
            );
        }
        // Each line of the section fits the notes' width.
        assert!(step.lines().all(|l| l.len() <= 80), "{step}");
    }

    /// The reference's drill file as KiCad 10.0.7 wrote it from the emitted
    /// `sentinel-01` board (64 vias), pinned: the one tool and its hits, and
    /// an off-by-one either way refused; and each hole where the board has
    /// one: a via moved by a micrometre is refused (`AET-WO-1311` §1.3).
    #[test]
    fn todays_drill_file_holds_exactly_its_vias() {
        let drl = include_bytes!("../tests/fixtures/fab/kicad-10.0.7-vias.drl");
        let at = hits(drl);
        assert_eq!(at.len(), 64);
        assert_eq!(
            aethelgard_eda::fab::holes(drl, &vias_at(at.clone())),
            Ok(())
        );
        let mut moved = at.clone();
        moved[10].0 += 1_000;
        moved.sort_unstable();
        let e = aethelgard_eda::fab::holes(drl, &vias_at(moved)).unwrap_err();
        assert!(e.contains("tool T1 (0.3 mm) drills at"), "{e}");
        for n in [63, 65] {
            let mut at = at.clone();
            at.resize(n, (0, 0));
            at.sort_unstable();
            let e = aethelgard_eda::fab::holes(drl, &vias_at(at)).unwrap_err();
            assert!(
                e.contains(&format!("tool T1 (0.3 mm) has 64 hits, where the board holds {n}: routed vias, 0.6 mm pad ({n})")),
                "{e}"
            );
        }
        let e = aethelgard_eda::fab::holes(drl, &[]).unwrap_err();
        assert!(e.contains("no holes"), "{e}");
    }

    /// A repository file, read when the test runs: the package carries no file
    /// outside the crate, so nothing here may be `include_str!`ed from one.
    fn repo_file(path: &str) -> String {
        std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(path),
        )
        .unwrap()
    }

    /// The Gerber list follows the declared layers (`AET-WO-4100`): at 2
    /// layers exactly today's nine; at 4 both inner layers after `B.Cu`,
    /// named as KiCad 10.0.7 names them, creator line 9 (measured, S1).
    #[test]
    fn the_gerbers_are_the_declared_layers() {
        let load = |text: &str| {
            let spec: aethelgard_ir::Specification = serde_json::from_str(text).unwrap();
            gerbers(&aethelgard_eda::stack::Stack::of(&spec).unwrap())
        };
        let two = load(&repo_file("examples/sentinel-01-minimal.json"));
        let today: Vec<(String, String, usize, String)> = LAYERS
            .iter()
            .map(|(l, s, c, w)| ((*l).to_owned(), (*s).to_owned(), *c, (*w).to_owned()))
            .collect();
        assert_eq!(two, today);
        let four = load(&repo_file(
            "crates/aethelgard-cli/tests/fixtures/four-layer.json",
        ));
        let inner: Vec<(&str, &str, usize)> = four
            .iter()
            .filter(|(l, ..)| l.starts_with("In"))
            .map(|(l, s, c, _)| (l.as_str(), s.as_str(), *c))
            .collect();
        assert_eq!(
            inner,
            [("In1.Cu", "In1_Cu.g1", 9), ("In2.Cu", "In2_Cu.g2", 9)]
        );
        assert_eq!(four.len(), LAYERS.len() + 2);
    }

    /// `AET-WO-2308` F16 (`AET-WO-3300` F16): what a swap in `verify`'s
    /// scratch between the gates and the export leaves `derive`, one binding
    /// at a time with the other true. An ELF whose bytes are not the hash the
    /// gates were bound to is refused, `BindingMismatch` naming the firmware,
    /// before any copy; a board whose copy is not the generated hash is
    /// refused, naming the board, before KiCad is looked for. Neither needs a
    /// tool: with either guard gone, `derive` reads on and fails otherwise.
    #[test]
    fn a_swapped_elf_or_board_is_refused_by_its_own_binding() {
        let dir = std::env::temp_dir().join(format!("aet-2308-f16-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (elf, board) = (dir.join("firmware.elf"), dir.join("board.kicad_pcb"));
        std::fs::write(&elf, b"the ELF the gates ran").unwrap();
        std::fs::write(&board, b"the board the gates judged").unwrap();
        let (elf_sha, board_sha) = (
            tree::sha256(b"the ELF the gates ran"),
            tree::sha256(b"the board the gates judged"),
        );
        let swapped = tree::sha256(b"another");
        let spec: aethelgard_ir::Specification =
            serde_json::from_str(&repo_file("examples/sentinel-01-minimal.json")).unwrap();
        let bound = |elf_sha256: &str, board_sha256: &str| {
            let e = derive(&Bound {
                project: "p",
                spec: &spec,
                specification_sha256: "",
                board: &board,
                board_sha256,
                elf: &elf,
                elf_sha256,
                bom: b"",
                conditions: &[],
                lifecycle: &[],
                support: &[],
                campaign: &[],
                built: &[],
            });
            e.err().expect("a swapped binding is refused")
        };
        let e = bound(&swapped, &board_sha);
        assert_eq!((e.kind, e.id.as_deref()), ("BindingMismatch", Some("fab")));
        assert!(
            e.message
                .starts_with("the firmware read for the package has sha256")
                && e.message.contains(&swapped),
            "{}",
            e.message
        );
        let e = bound(&elf_sha, &swapped);
        assert_eq!((e.kind, e.id.as_deref()), ("BindingMismatch", Some("fab")));
        assert!(
            e.message
                .starts_with("the board copied for export has sha256")
                && e.message.contains(&swapped),
            "{}",
            e.message
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// `AET-WO-4434`: Sentinel-01's committed package (`fab/sentinel-01-bench`,
    /// the bytes ordered) and the board the gates judge for it, emitted again
    /// from `examples/sentinel-01.json`: the board's text, its Gerber list,
    /// the files the judges read, and the layers its zones are on.
    type S01 = (
        String,
        Vec<(String, String, usize, String)>,
        BTreeMap<String, Vec<u8>>,
        Vec<String>,
    );

    fn s01() -> &'static S01 {
        static S01: std::sync::OnceLock<S01> = std::sync::OnceLock::new();
        S01.get_or_init(|| {
            let path =
                Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/sentinel-01.json");
            let (spec, sha) = crate::read_spec(Some(&path)).ok().unwrap();
            let (topology, table) = crate::solve_spec(&spec, &sha).unwrap();
            let generated = aethelgard_cli::generate::tree(&spec, &topology, &table)
                .ok()
                .unwrap();
            let board = generated[&format!("kicad/{}.kicad_pcb", spec.project_name)].clone();
            let stack = aethelgard_eda::stack::Stack::of(&spec).ok().unwrap();
            let tree = aethelgard_eda::strict::board(&board).unwrap();
            let (read, routed) = aethelgard_eda::route::read(&tree, &stack).unwrap();
            let layers = gerbers(&read.stack);
            let mut files = BTreeMap::new();
            for suffix in [
                "F_Paste.gtp",
                "B_Paste.gbp",
                "F_Mask.gts",
                "B_Mask.gbs",
                "F_Silkscreen.gto",
                "B_Silkscreen.gbo",
                "pos.csv",
                "jlcpcb-cpl.csv",
            ] {
                let name = format!("sentinel-01-bench-{suffix}");
                let text = repo_file(&format!("fab/sentinel-01-bench/package/{name}"));
                files.insert(name, text.into_bytes());
            }
            let zoned = routed.zones.iter().map(|z| z.layer.clone()).collect();
            (board, layers, files, zoned)
        })
    }

    /// [`judge`] on `board` and the committed files after `edit`.
    fn judged(
        board: &str,
        edit: impl Fn(&mut BTreeMap<String, Vec<u8>>),
    ) -> Result<BTreeMap<String, &'static str>, Stop> {
        let (_, layers, files, zoned) = s01();
        let mut files = files.clone();
        edit(&mut files);
        let tree = aethelgard_eda::strict::board(board).unwrap();
        let zoned: Vec<&str> = zoned.iter().map(String::as_str).collect();
        judge(&tree, "sentinel-01-bench", layers, &files, &zoned)
    }

    /// One file's text, `from` replaced once by `to` (it must be there once).
    fn swap(
        name: &'static str,
        from: &'static str,
        to: &'static str,
    ) -> impl Fn(&mut BTreeMap<String, Vec<u8>>) {
        move |files| {
            let key = format!("sentinel-01-bench-{name}");
            let text = String::from_utf8(files[&key].clone()).unwrap();
            assert_eq!(text.matches(from).count(), 1, "{name}: {from}");
            files.insert(key, text.replacen(from, to, 1).into_bytes());
        }
    }

    fn refused(r: Result<BTreeMap<String, &'static str>, Stop>, judge: &str, says: &str) {
        let e = r.unwrap_err();
        assert_eq!(
            (e.kind, e.code, e.id.as_deref()),
            ("FabMismatch", crate::EXIT_TOOL_ERROR, Some("fab"))
        );
        assert!(
            e.message.starts_with(&format!("the {judge} judge: ")),
            "{}",
            e.message
        );
        assert!(e.message.contains(says), "{says}: {}", e.message);
    }

    /// `AET-WO-4434` (2): the committed package, the bytes ordered, passes every
    /// judge, and the manifest's `judged` names each file and its judge.
    #[test]
    fn the_committed_package_passes_every_judge_and_names_each() {
        let judged = judged(&s01().0, |_| {}).unwrap();
        let name = |s: &str| format!("sentinel-01-bench-{s}");
        let mut want = BTreeMap::from([
            (name("F_Paste.gtp"), aethelgard_eda::fab_judge::OPENINGS),
            (name("B_Paste.gbp"), aethelgard_eda::fab_judge::OPENINGS),
            (name("F_Mask.gts"), aethelgard_eda::fab_judge::OPENINGS),
            (name("B_Mask.gbs"), aethelgard_eda::fab_judge::OPENINGS),
            (name("F_Silkscreen.gto"), aethelgard_eda::fab_judge::SILK),
            (name("B_Silkscreen.gbo"), aethelgard_eda::fab_judge::SILK),
            (name("pos.csv"), aethelgard_eda::fab_judge::POSITION),
            (name("jlcpcb-cpl.csv"), aethelgard_eda::fab_judge::PLACEMENT),
            ("sentinel-01-bench.drl".to_owned(), DRILL),
            ("sentinel-01-bench.elf".to_owned(), ELF),
        ]);
        for layer in &s01().3 {
            let suffix = &LAYERS.iter().find(|(l, ..)| l == layer).unwrap().1;
            want.insert(name(suffix), COPPER);
        }
        assert!(!s01().3.is_empty(), "Sentinel-01 pours a zone");
        assert_eq!(judged, want);
        // The committed manifest's `judged` is what the judges say of its own
        // files, each a file it names (`AET-WO-4434`: the bench write's
        // artifact must equal it byte for byte).
        let manifest: serde_json::Value =
            serde_json::from_str(&repo_file("fab/sentinel-01-bench/package/MANIFEST.json"))
                .unwrap();
        assert_eq!(manifest["judged"], serde_json::json!(judged));
        for file in judged.keys() {
            assert!(manifest["files"].get(file).is_some(), "{file}");
        }
    }

    /// `AET-WO-4434` (2): each planted mismatch in the exported bytes is
    /// refused by its judge, by name.
    #[test]
    fn each_planted_mismatch_is_refused_by_its_judge() {
        let board = &s01().0;
        // A missing paste opening: C1 pad 1's.
        refused(
            judged(board, swap("F_Paste.gtp", "X87330000Y-99250000D03*\n", "")),
            "opening",
            "the F.Paste Gerber has no opening for C1 pad 1 at (87.33, 99.25) mm",
        );
        // An extra mask opening, inside C1's footprint.
        refused(
            judged(
                board,
                swap(
                    "F_Mask.gts",
                    "X87330000Y-99250000D03*\n",
                    "X87330000Y-99250000D03*\nX50000000Y-50000000D03*\n",
                ),
            ),
            "opening",
            "opening at (50, 50) mm, 0.56 × 0.62 mm, corner 0.14 mm in footprint C1 that matches no pad",
        );
        // A mask opening wider than its pad.
        refused(
            judged(
                board,
                swap(
                    "F_Mask.gts",
                    "%ADD20R,1.050000X0.650000*%",
                    "%ADD20R,1.100000X0.650000*%",
                ),
            ),
            "opening",
            "the F.Mask Gerber has no opening for SW1 pad",
        );
        // A CPL row turned, and one moved.
        refused(
            judged(
                board,
                swap(
                    "jlcpcb-cpl.csv",
                    "\"C1\",86.850000mm,-99.250000mm,T,180\r\n",
                    "\"C1\",86.850000mm,-99.250000mm,T,0\r\n",
                ),
            ),
            "placement",
            "the JLCPCB placement file turns C1 0, the board 180",
        );
        refused(
            judged(
                board,
                swap(
                    "jlcpcb-cpl.csv",
                    "\"C1\",86.850000mm,",
                    "\"C1\",86.950000mm,",
                ),
            ),
            "placement",
            "puts C1 at (86.950000mm, -99.250000mm), the board at (86.85 mm, -99.25 mm)",
        );
        // The position file's row turned.
        refused(
            judged(
                board,
                swap(
                    "pos.csv",
                    "\"C1\",\"100n\",\"C_0402_1005Metric\",86.850000,-99.250000,180.000000,top",
                    "\"C1\",\"100n\",\"C_0402_1005Metric\",86.850000,-99.250000,0.000000,top",
                ),
            ),
            "position",
            "the position file's C1 has rotation 0.000000, the board's 180",
        );
        // A silk stroke on a pad, and a long one across a test pad.
        refused(
            judged(
                board,
                swap(
                    "F_Silkscreen.gto",
                    "D10*\n",
                    "D10*\nX87330000Y-99000000D02*\nX87330000Y-99500000D01*\n",
                ),
            ),
            "silk",
            "the F.SilkS Gerber's a stroke from (87.33, 99) to (87.33, 99.5) mm meets the pad opening of C1",
        );
        refused(
            judged(
                board,
                swap(
                    "F_Silkscreen.gto",
                    "D10*\n",
                    "D10*\nX80000000Y-99250000D02*\nX95000000Y-99250000D01*\n",
                ),
            ),
            "silk",
            "from (80, 99.25) to (95, 99.25) mm meets the pad opening of",
        );
        // An arc whose chord clears C1's openings (a stroke along it passes)
        // and whose bulge crosses pad 1: refused on the arc, not the chord.
        judged(
            board,
            swap(
                "F_Silkscreen.gto",
                "D10*\n",
                "D10*\nX86530000Y-98850000D02*\nX88130000Y-98850000D01*\n",
            ),
        )
        .unwrap();
        refused(
            judged(
                board,
                swap(
                    "F_Silkscreen.gto",
                    "D10*\n",
                    "D10*\nG75*\nG03*\nX86530000Y-98850000D02*\nX88130000Y-98850000I800000J600000D01*\nG01*\n",
                ),
            ),
            "silk",
            "the F.SilkS Gerber's an arc's chord from (",
        );
        // A region over C1 pad 1, its edges clear of every opening.
        refused(
            judged(
                board,
                swap(
                    "F_Silkscreen.gto",
                    "D10*\n",
                    "D10*\nG36*\nX86900000Y-98600000D02*\nX87800000Y-98600000D01*\nX87800000Y-99900000D01*\nX86900000Y-99900000D01*\nX86900000Y-98600000D01*\nG37*\n",
                ),
            ),
            "silk",
            "the F.SilkS Gerber has a region over the pad opening of C1 at (87.33, 99.25) mm",
        );
        // A contour around C1 pad 1 twice: even-odd leaves it unfilled, a
        // nonzero viewer fills it, so it is refused as a region over it.
        let square = "X87800000Y-98600000D01*\nX87800000Y-99900000D01*\nX86900000Y-99900000D01*\nX86900000Y-98600000D01*\n";
        let twice = format!("D10*\nG36*\nX86900000Y-98600000D02*\n{square}{square}G37*\n");
        let twice: &'static str = Box::leak(twice.into_boxed_str());
        refused(
            judged(board, swap("F_Silkscreen.gto", "D10*\n", twice)),
            "silk",
            "the F.SilkS Gerber has a region over the pad opening of C1 at (87.33, 99.25) mm",
        );
        // A mask file that states the other polarity.
        refused(
            judged(
                board,
                swap(
                    "F_Mask.gts",
                    "%TF.FilePolarity,Negative*%",
                    "%TF.FilePolarity,Positive*%",
                ),
            ),
            "opening",
            "the F.Mask Gerber's polarity is `Positive`, not `Negative`",
        );
        refused(
            judged(
                board,
                swap(
                    "B_Silkscreen.gbo",
                    "%TF.FilePolarity,Positive*%",
                    "%TF.FilePolarity,Negative*%",
                ),
            ),
            "silk",
            "the B.SilkS Gerber's polarity is `Negative`, not `Positive`",
        );
        // An aperture that is not C, R or RoundRect.
        refused(
            judged(
                board,
                swap(
                    "F_Mask.gts",
                    "%ADD20R,1.050000X0.650000*%",
                    "%ADD20O,1.050000X0.650000*%",
                ),
            ),
            "opening",
            "aperture D20 is `O`, not C, R or RoundRect: not judged",
        );
        // A file that is another layer's.
        refused(
            judged(
                board,
                swap(
                    "B_Paste.gbp",
                    "%TF.FileFunction,Paste,Bot*%",
                    "%TF.FileFunction,Paste,Top*%",
                ),
            ),
            "opening",
            "the B.Paste Gerber is `Paste,Top`, not `Paste,Bot`",
        );
    }

    /// The board read once more, with `edit` made to its text (it must hold
    /// `from` once).
    fn board_with(from: &str, to: &str) -> String {
        let board = &s01().0;
        assert_eq!(board.matches(from).count(), 1, "{from}");
        board.replacen(from, to, 1)
    }

    /// `AET-WO-4434` R2: a margin, a pad off a right angle and a shape the
    /// judges do not model refuse the package by name, never modelled.
    #[test]
    fn a_margin_a_turned_pad_and_an_unmodelled_shape_are_refused() {
        let c1 = s01().0.find("(property \"Reference\" \"C1\"\n").unwrap();
        let pad = c1 + s01().0[c1..].find("(pad \"1\" smd roundrect").unwrap();
        let at = pad + s01().0[pad..].find("(at ").unwrap();
        let end = at + s01().0[at..].find(')').unwrap();
        let pad_at = s01().0[at..=end].to_owned();
        let edited = |to: &str| {
            let mut b = s01().0.clone();
            b.replace_range(at..=end, to);
            b
        };
        let turned = pad_at.replacen(" 180)", " 135)", 1);
        assert_ne!(turned, pad_at, "{pad_at}");
        refused(
            judged(&edited(&turned), |_| {}),
            "board",
            "not judged: C1 pad 1 is at angle \"135\", not a multiple of 90 degrees",
        );
        refused(
            judged(
                &edited(&format!("{pad_at} (solder_mask_margin 0.05)")),
                |_| {},
            ),
            "board",
            "not judged: C1 pad 1 sets `solder_mask_margin` \"0.05\", and no margin is modelled",
        );
        refused(
            judged(
                &edited(&format!("{pad_at} (solder_paste_margin_ratio -0.1)")),
                |_| {},
            ),
            "board",
            "sets `solder_paste_margin_ratio`",
        );
        // A margin on the footprint, not its pad.
        let attr = c1 + s01().0[c1..].find("(attr smd)").unwrap();
        let mut footprint = s01().0.clone();
        footprint.replace_range(
            attr..attr + "(attr smd)".len(),
            "(attr smd) (solder_paste_margin -0.02)",
        );
        refused(
            judged(&footprint, |_| {}),
            "board",
            "not judged: C1 sets `solder_paste_margin` \"-0.02\", and no margin is modelled",
        );
        // A footprint whose reference is empty would match flashes that
        // name no component.
        refused(
            judged(
                &board_with(
                    "(property \"Reference\" \"C1\"\n",
                    "(property \"Reference\" \"\"\n",
                ),
                |_| {},
            ),
            "board",
            "a footprint's reference is empty",
        );
        let shaped = s01().0[..pad].to_owned()
            + &s01().0[pad..].replacen("(pad \"1\" smd roundrect", "(pad \"1\" smd oval", 1);
        refused(
            judged(&shaped, |_| {}),
            "board",
            "not judged: C1 pad 1 has shape \"oval\"",
        );
        refused(
            judged(
                &board_with(
                    "(general",
                    "(setup\n\t\t(pad_to_mask_clearance 0.05)\n\t)\n\t(general",
                ),
                |_| {},
            ),
            "board",
            "not judged: the board's setup sets `pad_to_mask_clearance` \"0.05\"",
        );
        // `prepare`'s own setup, 0, is judged as KiCad plots it.
        judged(
            &board_with(
                "(general",
                "(setup\n\t\t(pad_to_mask_clearance 0)\n\t)\n\t(general",
            ),
            |_| {},
        )
        .unwrap();
    }

    /// `AET-WO-4434` (2): a part drawn but not fitted (`dnp`) keeps its
    /// position row, as KiCad 10.0.7 writes it (measured, step 0), and has
    /// no JLCPCB row, as `jlcpcb` writes none (`AET-WO-4300j` D7).
    #[test]
    fn a_dnp_part_has_a_position_row_and_no_jlcpcb_row() {
        let r1 = s01().0.find("(property \"Reference\" \"R1\"\n").unwrap();
        let attr = r1 + s01().0[r1..].find("(attr smd)").unwrap();
        let mut board = s01().0.clone();
        board.replace_range(attr..attr + "(attr smd)".len(), "(attr smd dnp)");
        let row = |files: &BTreeMap<String, Vec<u8>>| {
            let cpl = String::from_utf8(files["sentinel-01-bench-jlcpcb-cpl.csv"].clone()).unwrap();
            cpl.lines()
                .find(|l| l.starts_with("\"R1\","))
                .unwrap()
                .to_owned()
                + "\r\n"
        };
        let line = row(&s01().2);
        let without = move |files: &mut BTreeMap<String, Vec<u8>>| {
            let key = "sentinel-01-bench-jlcpcb-cpl.csv".to_owned();
            let cpl = String::from_utf8(files[&key].clone()).unwrap();
            files.insert(key, cpl.replacen(&line, "", 1).into_bytes());
        };
        judged(&board, &without).unwrap();
        refused(
            judged(&board, |_| {}),
            "placement",
            "the JLCPCB placement file's R1 is no fitted footprint the board places",
        );
        // Unmarked, the same row is owed.
        refused(
            judged(&s01().0, &without),
            "placement",
            "the JLCPCB placement file has no row for R1",
        );
    }

    /// The s01 board with `from` replaced by `to` inside C1's footprint
    /// (it must be there once), C1's footprint starting at `(footprint`.
    fn c1_with(from: &str, to: &str) -> String {
        let board = &s01().0;
        let r = board.find("(property \"Reference\" \"C1\"\n").unwrap();
        let start = board[..r].rfind("(footprint").unwrap();
        let end = r + board[r..].find("\n\t(footprint").unwrap();
        assert_eq!(board[start..end].matches(from).count(), 1, "{from}");
        let mut b = board.clone();
        b.replace_range(start..end, &board[start..end].replacen(from, to, 1));
        b
    }

    /// C1 pad 1's first three lines, as the emitter writes them.
    const C1_PAD1: &str =
        "(at -0.48 0 180)\n\t\t\t(size 0.56 0.62)\n\t\t\t(layers \"F.Cu\" \"F.Mask\" \"F.Paste\")";

    /// `AET-WO-4434` R2, R3 (the mutation pass): each board the judges do not
    /// model, and each margin at each level, refuses by its own words.
    #[test]
    fn every_footprint_and_margin_the_judges_do_not_model_is_refused() {
        let board = |b: String, says: &str| refused(judged(&b, |_| {}), "board", says);
        board(
            c1_with("(property \"Reference\" \"C1\"", "(property \"Ref\" \"C1\""),
            "a footprint has no reference",
        );
        board(
            c1_with("(property \"Value\" \"100n\"", "(property \"Val\" \"100n\""),
            "C1 has no value",
        );
        board(
            c1_with("(layer \"F.Cu\")\n\t\t(uuid", "(layer \"B.Cu\")\n\t\t(uuid"),
            "not judged: C1 is not on the front",
        );
        board(
            c1_with("(at 86.85 99.25 180)", "(at 86.85 99.25 45)"),
            "not judged: C1 is at angle \"45\"",
        );
        board(
            c1_with(C1_PAD1, "(at -0.48 0 180)\n\t\t\t(size 0.56 0.62)"),
            "C1 pad 1 names no layers",
        );
        board(
            c1_with(
                C1_PAD1,
                &C1_PAD1.replace("\"F.Paste\"", "\"F.Paste\" \"F.SilkS\""),
            ),
            "not judged: C1 pad 1 is on a silkscreen",
        );
        for (form, key) in [
            ("(padstack (mode front_inner_back))", "padstack"),
            ("(chamfer top_left)", "chamfer"),
            ("(chamfer_ratio 0.2)", "chamfer_ratio"),
        ] {
            board(
                c1_with(C1_PAD1, &format!("{C1_PAD1}\n\t\t\t{form}")),
                &format!("not judged: C1 pad 1 has `{key}`"),
            );
        }
        let pad1 = format!("{C1_PAD1}\n\t\t\t(roundrect_rratio 0.25)");
        board(c1_with(&pad1, C1_PAD1), "C1 pad 1: no `roundrect_rratio`");
        board(
            c1_with("(pad \"1\" smd roundrect", "(pad \"1\" smd circle"),
            "not judged: C1 pad 1 has shape \"circle\"",
        );
        board(
            c1_with(
                "(footprint \"Capacitor_SMD:C_0402_1005Metric\"",
                "(footprint",
            ),
            "C1 names no footprint",
        );
        // Every margin key, at the board's setup, the footprint and the pad,
        // listed here and not taken from the judge's own lists.
        for key in [
            "pad_to_mask_clearance",
            "pad_to_paste_clearance",
            "pad_to_paste_clearance_ratio",
            "solder_mask_min_width",
        ] {
            board(
                board_with(
                    "(general",
                    &format!("(setup\n\t\t({key} 0.05)\n\t)\n\t(general"),
                ),
                &format!("the board's setup sets `{key}` \"0.05\""),
            );
        }
        for key in [
            "solder_mask_margin",
            "solder_paste_margin",
            "solder_paste_margin_ratio",
            "solder_paste_ratio",
        ] {
            board(
                c1_with("(attr smd)", &format!("(attr smd) ({key} 0.05)")),
                &format!("C1 sets `{key}` \"0.05\""),
            );
            board(
                c1_with(&pad1, &format!("{pad1}\n\t\t\t({key} 0.05)")),
                &format!("C1 pad 1 sets `{key}` \"0.05\""),
            );
        }
    }

    /// One file of the committed package, its bytes edited by `edit`.
    fn bytes_of(
        name: &'static str,
        edit: impl Fn(&mut Vec<u8>),
    ) -> impl Fn(&mut BTreeMap<String, Vec<u8>>) {
        move |files| {
            let key = format!("sentinel-01-bench-{name}");
            let mut b = files[&key].clone();
            edit(&mut b);
            files.insert(key, b);
        }
    }

    /// `AET-WO-4434` (2), the mutation pass: each file a judge reads refuses,
    /// by its own words, each way it can differ from the board.
    #[test]
    fn every_file_that_differs_from_the_board_is_refused_by_its_judge() {
        let board = &s01().0;
        let file =
            |name: &'static str, from: &'static str, to: &'static str, judge: &str, says: &str| {
                refused(judged(board, swap(name, from, to)), judge, says);
            };
        // Marks on a mask or paste file, which holds only openings.
        let mark = |to: &'static str, says: &str| file("F_Mask.gts", "M02*\n", to, "opening", says);
        mark(
            "%ADD99C,0.100000*%\nD99*\nX0Y0D02*\nX100000Y0D01*\nM02*\n",
            "draws 1 strokes, 0 arcs and 0 regions",
        );
        mark(
            "%ADD99C,0.100000*%\nD99*\nG75*\nG03*\nX0Y0D02*\nX200000Y0I100000J0D01*\nG01*\nM02*\n",
            "draws 0 strokes, 1 arcs and 0 regions",
        );
        mark(
            "G36*\nX0Y0D02*\nX100000Y0D01*\nX100000Y100000D01*\nX0Y0D01*\nG37*\nM02*\n",
            "draws 0 strokes, 0 arcs and 1 regions",
        );
        // Silk: another side's file, a flash, a line the reader refuses, and
        // a region whose edge crosses C1 pad 1 while its centre is outside.
        file(
            "F_Silkscreen.gto",
            "Legend,Top",
            "Legend,Bot",
            "silk",
            "the F.SilkS Gerber is `Legend,Bot`, not `Legend,Top`",
        );
        file(
            "F_Silkscreen.gto",
            "D10*\n",
            "D10*\nX0Y0D03*\n",
            "silk",
            "the F.SilkS Gerber flashes 1 apertures",
        );
        file(
            "F_Silkscreen.gto",
            "D10*\n",
            "D10*\nJUNK*\n",
            "silk",
            "the F.SilkS Gerber: line",
        );
        file(
            "F_Silkscreen.gto",
            "D10*\n",
            "D10*\nG36*\nX87400000Y-98600000D02*\nX88500000Y-98600000D01*\nX88500000Y-99900000D01*\nX87400000Y-99900000D01*\nX87400000Y-98600000D01*\nG37*\n",
            "silk",
            "the F.SilkS Gerber's a region's edge from (",
        );
        // The position file: unreadable, a row twice, missing, each field, a
        // row for no footprint.
        let row = "\"C1\",\"100n\",\"C_0402_1005Metric\",86.850000,-99.250000,180.000000,top\n";
        let pos = |to: &'static str, says: &str| file("pos.csv", row, to, "position", says);
        pos(
            "\"C1\",100n,\"C_0402_1005Metric\",86.850000,-99.250000,180.000000,top\n",
            "the position file: ",
        );
        pos(
            "\"C1\",\"100n\",\"C_0402_1005Metric\",86.850000,-99.250000,180.000000,top\n\"C1\",\"100n\",\"C_0402_1005Metric\",86.850000,-99.250000,180.000000,top\n",
            "the position file names C1 twice",
        );
        pos("", "the position file has no row for C1");
        pos(
            "\"C1\",\"1u\",\"C_0402_1005Metric\",86.850000,-99.250000,180.000000,top\n",
            "the position file's C1 has value 1u, the board's 100n",
        );
        pos(
            "\"C1\",\"100n\",\"C_0603_1608Metric\",86.850000,-99.250000,180.000000,top\n",
            "the position file's C1 has package C_0603_1608Metric",
        );
        pos(
            "\"C1\",\"100n\",\"C_0402_1005Metric\",86.860000,-99.250000,180.000000,top\n",
            "the position file's C1 has x 86.860000",
        );
        pos(
            "\"C1\",\"100n\",\"C_0402_1005Metric\",86.850000,-99.260000,180.000000,top\n",
            "the position file's C1 has y -99.260000",
        );
        pos(
            "\"C1\",\"100n\",\"C_0402_1005Metric\",86.850000,-99.250000,180.000000,bottom\n",
            "the position file's C1 has side bottom",
        );
        pos(
            "\"C1\",\"100n\",\"C_0402_1005Metric\",86.850000,-99.250000,180.000000,top\n\"X9\",\"1\",\"R\",1.000000,1.000000,0.000000,top\n",
            "the position file's row X9 is no footprint the board places",
        );
        // The JLCPCB placement file: bytes, header, row shapes, layer, y.
        let cpl = "\"C1\",86.850000mm,-99.250000mm,T,180\r\n";
        let place =
            |to: &'static str, says: &str| file("jlcpcb-cpl.csv", cpl, to, "placement", says);
        place("C1\",86.850000mm,-99.250000mm,T,180\r\n", "is not `fab`'s");
        place("\"C1\"86.850000mm,-99.250000mm,T,180\r\n", "is not `fab`'s");
        place(
            "\"C1\",86.850000mm,-99.250000mm,T,180,x\r\n",
            "is not `fab`'s",
        );
        place(
            "\"C\"1\",86.850000mm,-99.250000mm,T,180\r\n",
            "is not `fab`'s",
        );
        place(
            "\"C1\",86.850000mm,-99.250000mm,B,180\r\n",
            "the JLCPCB placement file puts C1 on layer B",
        );
        place(
            "\"C1\",86.850000mm,-99.260000mm,T,180\r\n",
            "puts C1 at (86.850000mm, -99.260000mm)",
        );
        file(
            "jlcpcb-cpl.csv",
            "Designator,Mid X",
            "Ref,Mid X",
            "placement",
            "header is not the one `fab` writes",
        );
        let cpl_bytes = |edit: fn(&mut Vec<u8>), says: &str| {
            refused(
                judged(board, bytes_of("jlcpcb-cpl.csv", edit)),
                "placement",
                says,
            );
        };
        cpl_bytes(|b| b.push(0xff), "is not UTF-8");
        cpl_bytes(|b| b.truncate(b.len() - 2), "last row has no CRLF");
    }
}
