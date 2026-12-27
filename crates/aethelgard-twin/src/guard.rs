//! The class map (`AET-WO-4417c`, ruled 2026-11-29T18:59Z and 20:52Z): an
//! emitted platform rewritten for Tviburi v0.3.0's guards, from the release's
//! `MANIFEST` and its ten restate files, as `spike/4417` measured it
//! (`RESULTS.md` §3–§4).
//!
//! Each restate file cancels a stock entry and declares its guard at the
//! entry's address under the stock name (`as "<name>"`). An untyped update
//! left on the stock name binds to the cancelled entry with no error
//! (Tviburi `RUL-09` (b)). So the platform's own text is rewritten:
//! - **B1, B3, B5, B7:** every untyped block on a restated name (`rcc:`,
//!   `gpioPortX:`, `usartN:`, `timerN:`) moves onto the guard's variable,
//!   after its declaration, properties and routes with it. Every other
//!   reference to a restated name is renamed onto it: a registration on
//!   `rcc`, a sensor `@ i2cN`, a route `-> gpioPortX#…` or `-> dmamux1@N`, a
//!   `dmamux: dmamux1`.
//! - **B2:** `spi1`/`spi2` are retyped only where the platform declares them.
//! - **B8:** our PWR script is dropped: the PWR guard answers.
//! - **C6:** the flash block's option-byte word becomes the guard's
//!   `optionBytes`, and the block is dropped (E29).
//! - **C1:** a board with an HSE carries its `hseFrequency` on the guard.
//! - **C2, C3, C5:** the declared revision, the declared level of every
//!   battery sense, and the package, each on its guard, refused when absent.
//! - **The three consumer rules of part (1)'s §4:**
//!   1. a name the platform restates itself is dropped from the RCC
//!      restatement's registrations;
//!   2. under a subset, a restate file's reference to an unrestated guard
//!      (the GPIO file's `tviburiTimer1`/`8`, the DMAMUX file's
//!      `tviburiDma1`/`2`) goes to the platform's own entry;
//!   3. every `-> dmamux1@N` is repointed (the rename above).
//!
//! [`left_on_cancelled`] is the check that nothing of ours names a cancelled
//! entry. It is `retype.rs`'s rule, extended to every line we write.

use std::collections::{BTreeMap, BTreeSet};

use aethelgard_ir::SolvedTopology;

use crate::TwinError;

/// Every guard's mode: a pass needs an enforcing witness (consumer item A3).
pub const MODE: &str = "enforcing";

/// A release's class map, as the caller read it.
pub struct ClassMap<'a> {
    pub manifest: &'a str,
    /// Each restate file, by its name in `model/`.
    pub restates: &'a [(String, String)],
}

/// What the board declares that the guards need.
pub struct Board {
    /// The silicon revision, "V" or "Y" (C2).
    pub revision: String,
    /// The level at each battery sense net's pin, in volts as text (C3).
    pub levels: BTreeMap<String, String>,
}

/// The guarded platform, and what it guards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guarded {
    pub text: String,
    /// Each guarded instance, by its stock name, to its guard's type (B6).
    pub guarded: BTreeMap<String, String>,
    /// The lines we wrote (the platform's and our property blocks), for
    /// [`left_on_cancelled`]; the release's own files are not ours.
    pub own: String,
    /// Each guard class the run loads, in load order, with the restate file that declares it: the platform's own
    /// retypes first (none), then the `MANIFEST`'s `file` order less the subset (`AET-WO-4420` Amendment 1, AQ1).
    pub loaded: Vec<(String, Option<String>)>,
}

fn refuse(what: impl Into<String>) -> TwinError {
    TwinError::TviburiClassMap { what: what.into() }
}

fn undeclared(what: impl Into<String>) -> TwinError {
    TwinError::TviburiPropertyUndeclared { what: what.into() }
}

/// The level at a battery sense's pin at the pack's declared full charge,
/// `cells_max × cell_max_millivolts` through the held divider (Q2, ruled
/// 2026-11-29T18:59Z), in volts to the microvolt, rounded down.
pub fn full_charge_level(
    top_ohms: u32,
    bottom_ohms: u32,
    cells_max: u32,
    cell_max_millivolts: u32,
) -> String {
    let pack_uv = u64::from(cells_max) * u64::from(cell_max_millivolts) * 1000;
    let uv = pack_uv * u64::from(bottom_ohms) / (u64::from(top_ohms) + u64::from(bottom_ohms));
    format!("{}.{:06}", uv / 1_000_000, uv % 1_000_000)
}

fn ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `line` with every whole-token `from` outside double quotes renamed.
fn rename(line: &str, names: &BTreeMap<String, String>) -> String {
    let mut out = String::with_capacity(line.len());
    let (mut quoted, mut word) = (false, String::new());
    let flush = |word: &mut String, out: &mut String| {
        out.push_str(
            names
                .get(word.as_str())
                .map_or(word.as_str(), String::as_str),
        );
        word.clear();
    };
    for c in line.chars() {
        if !quoted && ident(c) {
            word.push(c);
            continue;
        }
        flush(&mut word, &mut out);
        if c == '"' {
            quoted = !quoted;
        }
        out.push(c);
    }
    flush(&mut word, &mut out);
    out
}

/// Removes every untyped block headed `name:` (the header, then its
/// indented lines), returning the text left and each block's body.
fn take_blocks(text: &str, name: &str) -> (String, Vec<String>) {
    let (mut left, mut bodies, mut inside) = (String::new(), Vec::new(), false);
    for line in text.lines() {
        if line == format!("{name}:") {
            inside = true;
            bodies.push(String::new());
            continue;
        }
        if inside && (line.starts_with(' ') || line.starts_with('\t')) {
            let body = bodies.last_mut().expect("a block was opened");
            body.push_str(line);
            body.push('\n');
            continue;
        }
        inside = false;
        left.push_str(line);
        left.push('\n');
    }
    (left, bodies)
}

/// Removes our `pwr:` script block: its indented lines and its script, whose
/// lines start at column 0 between `'''` marks.
fn drop_pwr(text: &str) -> String {
    let (mut left, mut inside, mut script) = (String::new(), false, false);
    for line in text.lines() {
        if line == "pwr:" {
            inside = true;
            continue;
        }
        if inside && script {
            script = !line.contains("'''");
            continue;
        }
        if inside && line.contains("'''") {
            script = line.matches("'''").count() % 2 == 1;
            continue;
        }
        if inside && (line.starts_with(' ') || line.starts_with('\t')) {
            continue;
        }
        inside = false;
        left.push_str(line);
        left.push('\n');
    }
    left
}

/// Each declaration of `text` under another name, `var: Type @ … as
/// "<name>"`: (its variable, its type, the name). The `as` is on the
/// declaration's line or on an indented line of its block.
fn declarations(text: &str) -> Vec<(String, String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let Some((var, rest)) = l.split_once(": ") else {
            continue;
        };
        let kind = rest.split(' ').next().unwrap_or("");
        if !ident_all(var) || !kind.contains('.') || !rest.contains(" @ ") {
            continue;
        }
        let block =
            std::iter::once(l).chain(lines[i + 1..].iter().take_while(|l| l.starts_with(' ')));
        let inst = block
            .filter_map(|l| l.split_once(" as \"").and_then(|(_, r)| r.split_once('"')))
            .map(|(n, _)| n.to_owned())
            .next();
        if let Some(inst) = inst {
            out.push((var.to_owned(), kind.to_owned(), inst));
        }
    }
    out
}

fn ident_all(s: &str) -> bool {
    !s.is_empty() && s.chars().all(ident)
}

/// The RCC restatement less each registration block of a name in `skip`
/// (consumer rule 1).
fn drop_registrations(text: &str, skip: &BTreeSet<String>) -> String {
    let (mut out, mut dropping) = (String::new(), false);
    for line in text.lines() {
        let header = line.strip_suffix(": @ {").filter(|n| skip.contains(*n));
        if header.is_some() {
            dropping = true;
            continue;
        }
        if dropping {
            dropping = line != "    }";
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// `platform`, emitted by [`crate::platform::emit`] for `topology`, rewritten
/// for the guards of `map`, less the restate files named in `skip` (a subset,
/// whose instances stay unguarded and are named so by the verdict).
pub fn guard(
    platform: &str,
    topology: &SolvedTopology,
    map: &ClassMap<'_>,
    board: &Board,
    skip: &BTreeSet<&str>,
) -> Result<Guarded, TwinError> {
    if !matches!(board.revision.as_str(), "V" | "Y") {
        return Err(undeclared(format!(
            "the silicon revision is `{}`, not V or Y (C2)",
            board.revision
        )));
    }
    let package = match topology.mcu.as_str() {
        "STM32H753ZITx" => "LQFP144",
        other => {
            return Err(undeclared(format!(
                "no package the GPIO guard holds for `{other}` (C5)"
            )));
        }
    };
    let file = |name: &str| {
        map.restates
            .iter()
            .find(|(f, _)| f == &format!("stm32h7-{name}-restate.repl"))
            .map(|(_, t)| t.as_str())
            .ok_or_else(|| refuse(format!("no restate file for `{name}`")))
    };
    // The restate files in the order they apply, the `MANIFEST`'s `file`
    // lines' (`AET-WO-4420`): the core (rcc, gpio, dmamux) first, then the
    // units, each after the guards it names.
    let order: Vec<&str> = crate::tviburi::restates(map.manifest)
        .into_iter()
        .filter_map(|(f, _)| f.strip_prefix("stm32h7-")?.strip_suffix("-restate.repl"))
        .collect();
    // The guards: variable, type and stock name, by file.
    let mut decls: BTreeMap<&str, Vec<(String, String, String)>> = BTreeMap::new();
    for &name in &order {
        decls.insert(name, declarations(file(name)?));
    }
    let cancelled_by_us: BTreeSet<String> = platform
        .lines()
        .filter_map(|l| l.strip_suffix(": @none").map(str::to_owned))
        .collect();
    // The platform's own entry for a stock name: a model it declared under
    // that name (`aethelgardTimer1 … as "timer1"`), else the stock entry.
    let ours = declarations(platform);
    let own_var = |inst: &str| {
        ours.iter()
            .find(|d| d.2 == inst)
            .map_or_else(|| inst.to_owned(), |d| d.0.clone())
    };
    let mut renames = BTreeMap::new();
    let mut unrestated = BTreeMap::new();
    for (name, ds) in &decls {
        for (var, _, inst) in ds {
            if skip.contains(name) {
                unrestated.insert(var.clone(), own_var(inst));
            } else if cancelled_by_us.contains(inst) {
                return Err(refuse(format!(
                    "`{inst}` is restated by the platform itself and by Tviburi's `{name}` file: leave that class unrestated (a subset)"
                )));
            } else {
                renames.insert(inst.clone(), var.clone());
            }
        }
    }
    // B8, C6: our PWR script dropped; the flash block's option bytes kept.
    let text = drop_pwr(platform);
    let (text, flash) = take_blocks(&text, "flashController");
    let option_bytes = flash
        .iter()
        .flat_map(|b| b.lines())
        .filter_map(|l| l.trim().strip_prefix("WriteDoubleWord 0x20 "))
        .next_back()
        .map(str::to_owned);
    // B1, B3: each untyped block on a restated name moves onto its guard,
    // after the guard's declaration. Order matters: a declaration's routes
    // replace earlier ones (the GPIO guards declare `[0-15] -> syscfg…`), so
    // a block left before it loses its routes (measured: Sentinel-03 under
    // (a′) ran no DShot frame with its observers' and TIM1's input routes
    // ahead of the GPIO restatement, and 7,355 with them after).
    let mut moved: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut text = text;
    for inst in renames.keys() {
        let (left, bodies) = take_blocks(&text, inst);
        text = left;
        if !bodies.is_empty() {
            moved.insert(inst.clone(), bodies);
        }
    }
    // B2, B6: spi1/spi2 retyped where the platform declares them. B5, B7:
    // every other reference to a restated name renamed onto its guard.
    let retypes: Vec<(String, String, String)> = map
        .manifest
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split(' ').collect();
            let kind = class_of(map.manifest, f.get(1)?)?;
            (f.len() == 3 && f[0] == "retype")
                .then(|| (format!("{}: {} @ {{", f[2], f[1]), f[2].to_owned(), kind))
        })
        .collect();
    let mut guarded = BTreeMap::new();
    let mut loaded: Vec<(String, Option<String>)> = Vec::new();
    let mut own: String = text
        .lines()
        .map(|l| {
            if let Some((_, inst, kind)) = retypes.iter().find(|r| r.0 == l) {
                guarded.insert(inst.clone(), kind.clone());
                if !loaded.iter().any(|(k, _)| k == kind) {
                    loaded.push((kind.clone(), None));
                }
                format!("{inst}: {kind} @ {{")
            } else if l.starts_with("//") {
                l.to_owned()
            } else {
                rename(l, &renames)
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    own.push('\n');
    for inst in guarded.keys() {
        own.push_str(&format!("{inst}:\n    mode: \"{MODE}\"\n"));
    }
    let mut out = own.clone();
    for &name in &order {
        if skip.contains(name) {
            continue;
        }
        // Each restate file declares one guard class (`AET-WO-4420` AQ1).
        let classes: Vec<&str> = decls[name]
            .iter()
            .map(|d| d.1.as_str())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let [class] = classes[..] else {
            return Err(refuse(format!(
                "the `{name}` file declares {} guard classes, not one",
                classes.len()
            )));
        };
        if loaded.iter().any(|(k, _)| k == class) {
            return Err(refuse(format!("`{class}` is declared twice")));
        }
        loaded.push((
            class.to_owned(),
            Some(format!("stm32h7-{name}-restate.repl")),
        ));
        let mut t = file(name)?.to_owned();
        if name == "rcc" {
            t = drop_registrations(&t, &cancelled_by_us);
        }
        t = t
            .lines()
            .map(|l| rename(l, &unrestated))
            .collect::<Vec<_>>()
            .join("\n");
        out.push('\n');
        out.push_str(&t);
        out.push('\n');
        let mut props = String::new();
        for (var, kind, inst) in &decls[name] {
            guarded.insert(inst.clone(), kind.clone());
            props.push_str(&format!("\n{var}:\n    mode: \"{MODE}\"\n"));
            match name {
                "gpio" => props.push_str(&format!("    package: \"{package}\"\n")),
                "flash" => {
                    if let Some(ob) = &option_bytes {
                        props.push_str(&format!("    optionBytes: {ob}\n"));
                    }
                }
                "adc" | "pwr" => props.push_str(&format!("    revision: \"{}\"\n", board.revision)),
                _ => {}
            }
            if name == "adc" {
                let levels = adc_levels(topology, inst, board)?;
                if !levels.is_empty() {
                    props.push_str(&format!("    levels: \"{levels}\"\n"));
                }
            }
            for body in moved.get(inst).into_iter().flatten() {
                props.push_str(&format!("{var}:\n"));
                for l in body.lines() {
                    props.push_str(&rename(l, &renames));
                    props.push('\n');
                }
            }
        }
        own.push_str(&props);
        out.push_str(&props);
    }
    // C1: a board with an HSE carries it on the RCC guard.
    if topology.clock.hse.is_some()
        && !out.contains(&format!("\n    hseFrequency: {}\n", topology.clock.hse_hz))
    {
        return Err(undeclared("the board's HSE is not on the RCC guard (C1)"));
    }
    // The guards are the MANIFEST's `restate` instances less the subset,
    // and its `retype` instances the platform declares.
    let skipped: BTreeSet<&str> = decls
        .iter()
        .filter(|(n, _)| skip.contains(*n))
        .flat_map(|(_, ds)| ds.iter().map(|d| d.2.as_str()))
        .collect();
    let wanted: BTreeSet<&str> = map
        .manifest
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split(' ').collect();
            // The H7's own restate lines: a second family's name a stock file outside the run's per-family list
            // (`AET-WO-4420` Amendment 1, plant (a)).
            let ours = f.len() == 4
                && crate::platform::RENODE_FILES
                    .iter()
                    .any(|(p, _)| *p == f[3]);
            match f.first() {
                Some(&"restate") if ours && !skipped.contains(f[2]) => Some(f[2]),
                Some(&"retype") if f.len() == 3 && guarded.contains_key(f[2]) => Some(f[2]),
                _ => None,
            }
        })
        .collect();
    if guarded
        .keys()
        .map(String::as_str)
        .ne(wanted.iter().copied())
    {
        return Err(refuse(format!(
            "the guards declared ({:?}) are not the MANIFEST's ({wanted:?})",
            guarded.keys().collect::<Vec<_>>()
        )));
    }
    Ok(Guarded {
        text: out,
        guarded,
        own,
        loaded,
    })
}

/// A stock type's guard, from the `MANIFEST`'s `class` line.
fn class_of(manifest: &str, stock: &str) -> Option<String> {
    manifest.lines().find_map(|l| {
        let f: Vec<&str> = l.split(' ').collect();
        (f.len() == 3 && f[0] == "class" && f[1] == stock).then(|| f[2].to_owned())
    })
}

/// The `levels` of ADC guard `inst` (`adcM1S2` holds ADC1's channels, `adc3`
/// ADC3's): every battery sense input solved onto it, each at its declared
/// level, refused when the board declares none (C3). A pin device's input
/// takes its value from the twin's own `SetVoltage`, which the guard honours.
fn adc_levels(topology: &SolvedTopology, inst: &str, board: &Board) -> Result<String, TwinError> {
    let mut levels = Vec::new();
    for (net, input) in &topology.adc_inputs {
        if input.transfer.is_some() {
            continue;
        }
        let on = match input.peripheral.as_str() {
            "ADC1" | "ADC2" => "adcM1S2",
            "ADC3" => "adc3",
            other => {
                return Err(undeclared(format!(
                    "`{net}` is on {other}, which no ADC guard holds"
                )));
            }
        };
        if on != inst {
            continue;
        }
        let channel = input
            .channel
            .strip_prefix("INP")
            .ok_or_else(|| undeclared(format!("`{net}`'s channel `{}`", input.channel)))?;
        let volts = board.levels.get(net).ok_or_else(|| {
            undeclared(format!(
                "`{net}` (ADC {}) has no declared level (C3)",
                input.channel
            ))
        })?;
        levels.push(format!("{channel}:{volts}"));
    }
    Ok(levels.join(" "))
}

/// Each line of `own` that names an entry `text` cancels (`<name>: @none`),
/// outside quotes and comments: an untyped update, a route, a parent, a
/// registration or a property value left on the stock name, which binds to
/// the cancelled entry with no error (Tviburi `RUL-09` (b)).
pub fn left_on_cancelled(text: &str, own: &str) -> Vec<String> {
    let cancelled: BTreeSet<&str> = text
        .lines()
        .filter_map(|l| l.strip_suffix(": @none"))
        .collect();
    own.lines()
        .filter(|l| !l.starts_with("//") && !l.ends_with(": @none"))
        .filter(|l| {
            let mut quoted = false;
            l.split(|c: char| {
                if c == '"' {
                    quoted = !quoted;
                }
                !ident(c) || quoted
            })
            .any(|w| cancelled.contains(w))
        })
        .map(str::to_owned)
        .collect()
}
