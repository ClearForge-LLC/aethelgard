//! Tviburi's records, read from a guarded run's Renode output
//! (`AET-WO-4417` stage d1; Tviburi `RUL-11`, `RUL-19`). A record is the
//! message after `<source>: ` on a framed log line, one JSON object:
//!
//! ```text
//! [00:00:00.000016880] [ERROR] spi1: {"tviburi":"refusal","seq":1,"rule":"TVI-SPI-MODF",…}
//! ```
//!
//! [`judge`] holds the run to the contract of Tviburi's reference check
//! (`tools/tviburi-check`, Tviburi `53478fa`), each failure under its own
//! name:
//! - any refusal fails, one fault each, carrying its rule, register and PC.
//!   A refusal with `pc: "none"` (a harness's or a DMA's access) fails like
//!   any other (`E1`): nothing excuses one;
//! - every guarded instance gives exactly one witness, in enforcing mode,
//!   naming the pinned release and the guard the class map put on it, then
//!   an end naming the release, with its sequence unbroken from 0;
//! - a record from a source that is not guarded, a record that cannot be
//!   framed, and a malformed one each fail: any of them could be a refusal
//!   read past;
//! - an acknowledged record (Tviburi v0.3.0, `TVI-WO-1309` S5: the firmware
//!   wrote a field the release declares stock-wrong or acknowledges by name)
//!   is read as the others are, in sequence and of the pinned release, and
//!   named as an info finding with its count, never a failure (`AET-WO-4420`
//!   Q11 (a), ruled 2026-12-24T15:37Z).
//!
//! The guarded set, each instance with its guard's type, is the class map's
//! own output (`aethelgard_twin::guard::Guarded::guarded`), never the sources the run
//! happened to log, so a run where no guard loaded cannot pass; an empty
//! set is refused for the same reason.

use std::collections::BTreeMap;

use serde_json::Value;

/// A refusal record: the guard refused an access (`D3`).
pub const REFUSAL: &str = "tviburi_refusal";
/// A guarded instance gave no witness: its guard did not load (`A3`).
pub const WITNESS_MISSING: &str = "tviburi_witness_missing";
/// A guarded instance gave no end: Renode did not tear it down (`A3`).
pub const END_MISSING: &str = "tviburi_end_missing";
/// A witness or an end names a release other than the pinned one (`A3`,
/// `RUL-10`).
pub const RELEASE_MISMATCH: &str = "tviburi_release_mismatch";
/// A witness not in enforcing mode, or a would-refuse record: a recorded
/// run is never a pass (`A3`, `RUL-19`).
pub const RECORDED: &str = "tviburi_recorded";
/// A witness from a guard other than the one the class map put on its
/// instance, or a class-map type that names no Tviburi guard.
pub const GUARD_MISMATCH: &str = "tviburi_guard_mismatch";
/// Record lines a guarded run's log cut past its budget (the CLI's capture
/// keeps a bounded few there): what was cut is never read, so the run is
/// refused, with the count (`D6`).
pub const RECORDS_CUT: &str = "tviburi_records_cut";
/// A record that cannot be framed or read, out of sequence, after its end,
/// a second witness, or from a source that is not guarded.
pub const RECORD_INVALID: &str = "tviburi_record_invalid";
/// The fields a guard recorded as acknowledged, one per instance, class,
/// register and field, with its count: an info finding, never a failure
/// (`AET-WO-4420` Q11 (a)).
pub const ACKNOWLEDGED: &str = "tviburi_acknowledged";

/// One failure of the records contract, under its finding kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    pub kind: &'static str,
    pub message: String,
}

const LEVELS: [&str; 5] = ["NOISY", "DEBUG", "INFO", "WARNING", "ERROR"];

/// Whether a line holds a record, framed or not: what a judge of stock log
/// lines must leave to [`judge`] (`D4`, `D5`).
pub fn is_record(line: &str) -> bool {
    line.contains("{\"tviburi\"")
}

/// Whether a record line is a witness or an end: kept whole past a log
/// budget, since a guarded instance gives one of each (`D6`).
pub fn lasting(line: &str) -> bool {
    line.contains("{\"tviburi\":\"witness\"") || line.contains("{\"tviburi\":\"end\"")
}

/// What a guarded boot carries into its commands and its judge
/// (`AET-WO-4417d2`): the bound overlay's copy in the scratch, included
/// before the platform loads (`A2`), the pinned release, and each guarded
/// instance with its guard's type, from the class map's output.
#[derive(Debug, Clone)]
pub struct GuardedRun {
    pub overlay: std::path::PathBuf,
    pub release: String,
    pub guarded: BTreeMap<String, String>,
}

/// The source and message of a framed log line: a stamp (Renode's host
/// `[HH:MM:SS.ffff]` or virtual `[hh:mm:ss.nnnnnnnnn]`), one or more spaces,
/// `[LEVEL] `, then `<source>: `. A carriage return around the line is not
/// part of it.
fn split_line(line: &str) -> Option<(&str, &str)> {
    let line = line.trim_matches('\r');
    let close = line.find(']')?;
    let b = line.as_bytes();
    let stamp = b[0] == b'['
        && (close == 14 || close == 19)
        && b[1..close].iter().enumerate().all(|(i, c)| match i {
            2 | 5 => *c == b':',
            8 => *c == b'.',
            _ => c.is_ascii_digit(),
        });
    if !stamp {
        return None;
    }
    let after = &line[close + 1..];
    let rest = after.trim_start_matches(' ');
    if rest.len() == after.len() {
        return None;
    }
    let (level, rest) = rest.strip_prefix('[')?.split_once("] ")?;
    if !LEVELS.contains(&level) {
        return None;
    }
    rest.split_once(": ")
}

#[derive(Default)]
struct Channel<'g> {
    /// The guard the class map put on the instance, as its witness names it.
    guard: Option<&'g str>,
    next: u64,
    witness: bool,
    end: bool,
}

fn text<'v>(record: &'v serde_json::Map<String, Value>, key: &str) -> Option<&'v str> {
    record.get(key).and_then(Value::as_str)
}

/// A refusal's message: its source, rule and kind, then the access.
fn refused(source: &str, r: &serde_json::Map<String, Value>) -> String {
    let field = |key: &str| text(r, key).unwrap_or("absent");
    let access = r.get("access").and_then(Value::as_object);
    let at = |key: &str| {
        access
            .and_then(|a| a.get(key))
            .map_or("absent".to_owned(), |v| {
                v.as_str().map_or_else(|| v.to_string(), str::to_owned)
            })
    };
    format!(
        "{source}: {} ({}) on {}: {}; the access: {} at offset {}, pc {}, virtual time {}",
        field("rule"),
        field("kind"),
        field("register"),
        field("bit"),
        at("value"),
        at("offset"),
        at("pc"),
        at("virtual_time"),
    )
}

/// A guard's name from the class map's type for it: exactly the `Tviburi.`
/// namespace, then one plain name, as its witnesses and Renode's listing
/// name it (`GuardedSTM32H7_SPI`); `None` for any other form.
pub fn guard_name(ty: &str) -> Option<&str> {
    ty.strip_prefix("Tviburi.")
        .filter(|g| !g.is_empty() && g.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
}

/// The faults of a guarded run's output against the pinned `release`
/// (`sha256:…`) and the instances the class map guarded, each to its guard's
/// type (`Tviburi.<guard>`). None but [`ACKNOWLEDGED`] only if every guarded
/// instance gave one enforcing witness of `release` from its own guard and
/// an end of `release`, in sequence, and nothing refused. Refusals come
/// first, in log order; the acknowledged fields last, in the order each was
/// first recorded.
pub fn judge<'l>(
    lines: impl IntoIterator<Item = &'l str>,
    release: &str,
    guarded: &BTreeMap<String, String>,
) -> Vec<Fault> {
    let mut refusals = Vec::new();
    let mut faults = Vec::new();
    // Each acknowledged field, by instance, class, register and field: its
    // count and its first record's value, PC and citation.
    let mut acknowledged: Vec<(String, u64, String)> = Vec::new();
    let mut channels: BTreeMap<&str, Channel> = BTreeMap::new();
    for (instance, ty) in guarded {
        let guard = guard_name(ty);
        if guard.is_none() {
            faults.push(Fault {
                kind: GUARD_MISMATCH,
                message: format!("{instance}: the class map's type {ty:?} is not Tviburi.<guard>"),
            });
        }
        channels.insert(
            instance,
            Channel {
                guard,
                ..Channel::default()
            },
        );
    }
    if guarded.is_empty() {
        faults.push(Fault {
            kind: WITNESS_MISSING,
            message: "no instance is guarded: a guarded run with nothing to witness".to_owned(),
        });
    }
    for (n, line) in lines.into_iter().enumerate() {
        let n = n + 1;
        let mut fail = |kind: &'static str, message: String| {
            faults.push(Fault {
                kind,
                message: format!("line {n}: {message}"),
            });
        };
        let Some((source, message)) = split_line(line) else {
            if is_record(line) {
                fail(RECORD_INVALID, "a record that cannot be framed".to_owned());
            }
            continue;
        };
        let Some(ch) = channels.get_mut(source) else {
            if message.starts_with('{') && is_record(message) {
                fail(
                    RECORD_INVALID,
                    format!("{source}: a record from an instance that is not guarded"),
                );
            }
            continue;
        };
        if !message.starts_with('{') {
            continue;
        }
        let Ok(Value::Object(record)) = serde_json::from_str::<Value>(message) else {
            fail(RECORD_INVALID, format!("{source}: a malformed record"));
            continue;
        };
        let Some(kind) = text(&record, "tviburi") else {
            fail(RECORD_INVALID, format!("{source}: no \"tviburi\" kind"));
            continue;
        };
        if kind == "refusal" {
            refusals.push(Fault {
                kind: REFUSAL,
                message: refused(source, &record),
            });
            if !matches!(text(&record, "kind"), Some("predicted-fault" | "unmodeled")) {
                fail(
                    RECORD_INVALID,
                    format!("{source}: a refusal without a kind (predicted-fault or unmodeled)"),
                );
            }
        }
        if record.get("seq").and_then(Value::as_u64) == Some(ch.next) {
            ch.next += 1;
        } else {
            fail(
                RECORD_INVALID,
                format!("{source}: out of sequence (expected seq {})", ch.next),
            );
        }
        if ch.end {
            fail(RECORD_INVALID, format!("{source}: a record after its end"));
        }
        match kind {
            "witness" => {
                if ch.witness {
                    fail(RECORD_INVALID, format!("{source}: a second witness"));
                } else if text(&record, "model_version") != Some(release) {
                    fail(
                        RELEASE_MISMATCH,
                        format!(
                            "{source}: the witness names {}, not the pinned {release}",
                            text(&record, "model_version").unwrap_or("no release")
                        ),
                    );
                } else if text(&record, "mode") != Some("enforcing") {
                    fail(
                        RECORDED,
                        format!(
                            "{source}: the witness's mode is {}, not enforcing",
                            text(&record, "mode").unwrap_or("absent")
                        ),
                    );
                }
                if let Some(want) = ch.guard
                    && text(&record, "guard") != Some(want)
                {
                    fail(
                        GUARD_MISMATCH,
                        format!(
                            "{source}: the witness is from {}, not the class map's {want}",
                            text(&record, "guard").unwrap_or("no guard")
                        ),
                    );
                }
                ch.witness = true;
            }
            "refusal" => {}
            "acknowledged" => {
                let (Some(class @ ("stock-wrong" | "acknowledged")), Some(register), Some(field)) = (
                    text(&record, "class"),
                    text(&record, "register"),
                    text(&record, "field"),
                ) else {
                    fail(
                        RECORD_INVALID,
                        format!(
                            "{source}: an acknowledged record without its class, register and field"
                        ),
                    );
                    continue;
                };
                if text(&record, "model_version") != Some(release) {
                    fail(
                        RELEASE_MISMATCH,
                        format!(
                            "{source}: an acknowledged record names {}, not the pinned {release}",
                            text(&record, "model_version").unwrap_or("no release")
                        ),
                    );
                }
                let key = format!("{source}: {class} {register} {field}");
                match acknowledged.iter_mut().find(|a| a.0 == key) {
                    Some(a) => a.1 += 1,
                    None => {
                        let first = acknowledged_first(&record);
                        acknowledged.push((key, 1, first));
                    }
                }
            }
            "end" => {
                if text(&record, "model_version") != Some(release) {
                    fail(
                        RELEASE_MISMATCH,
                        format!(
                            "{source}: the end names {}, not the pinned {release}",
                            text(&record, "model_version").unwrap_or("no release")
                        ),
                    );
                }
                ch.end = true;
            }
            "would-refuse" => fail(
                RECORDED,
                format!("{source}: a would-refuse record (a recorded-mode run)"),
            ),
            other => fail(
                RECORD_INVALID,
                format!("{source}: an unknown record kind {other:?}"),
            ),
        }
    }
    for (name, ch) in &channels {
        if !ch.witness {
            faults.push(Fault {
                kind: WITNESS_MISSING,
                message: format!("{name}: no witness: its guard did not load"),
            });
        }
        if !ch.end {
            faults.push(Fault {
                kind: END_MISSING,
                message: format!("{name}: no end: Renode did not tear it down (crashed or killed)"),
            });
        }
    }
    refusals.extend(faults);
    refusals.extend(acknowledged.into_iter().map(|(key, n, first)| Fault {
        kind: ACKNOWLEDGED,
        message: format!("{key}, recorded {n} time(s), the first {first}"),
    }));
    refusals
}

/// An acknowledged record's value, the access's PC, and what the release
/// says the field behaves as and on what authority.
fn acknowledged_first(r: &serde_json::Map<String, Value>) -> String {
    let field = |key: &str| text(r, key).unwrap_or("absent");
    let pc = r
        .get("access")
        .and_then(|a| a.get("pc"))
        .map_or("absent".to_owned(), |v| {
            v.as_str().map_or_else(|| v.to_string(), str::to_owned)
        });
    format!(
        "{} at pc {pc}: behaves as {} ({})",
        field("value"),
        field("behaves_as"),
        field("citation"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const V: &str = "sha256:2a604cfd0edb35db944746b50614b2770fc8aabbbd65f82d579b1dd52e8358f7";

    fn rec(level: &str, src: &str, body: &str) -> String {
        format!("[00:00:00.000016880] [{level}] {src}: {body}")
    }
    fn witness(src: &str, seq: u32) -> String {
        rec(
            "INFO",
            src,
            &format!(
                r#"{{"tviburi":"witness","seq":{seq},"guard":"G","model_version":"{V}","mode":"enforcing"}}"#
            ),
        )
    }
    fn end(src: &str, seq: u32) -> String {
        rec(
            "INFO",
            src,
            &format!(r#"{{"tviburi":"end","seq":{seq},"guard":"G","model_version":"{V}"}}"#),
        )
    }
    fn refusal(seq: u32, pc: &str) -> String {
        rec(
            "ERROR",
            "spi1",
            &format!(
                r#"{{"tviburi":"refusal","seq":{seq},"rule":"TVI-SPI-MODF","kind":"unmodeled","register":"SPI_CR1 / SPI_CFG2","bit":"CFG2.SSM (bit 26) = 0","model_version":"{V}","access":{{"offset":"0x0","value":"0x1001","width":32,"pc":"{pc}","virtual_time":"00:00:00.000016880"}}}}"#
            ),
        )
    }
    fn typed(lines: &[String], guarded: &[(&str, &str)]) -> Vec<Fault> {
        let map = guarded
            .iter()
            .map(|(i, t)| ((*i).to_owned(), (*t).to_owned()))
            .collect();
        judge(lines.iter().map(String::as_str), V, &map)
    }
    /// Each instance guarded by `Tviburi.G`, the guard the fixtures' records name.
    fn run(lines: &[String], guarded: &[&str]) -> Vec<Fault> {
        let typed_: Vec<(&str, &str)> = guarded.iter().map(|i| (*i, "Tviburi.G")).collect();
        typed(lines, &typed_)
    }
    fn kinds(faults: &[Fault]) -> Vec<&'static str> {
        faults.iter().map(|f| f.kind).collect()
    }

    #[test]
    fn a_witness_and_an_end_from_each_guarded_instance_pass() {
        let log = [
            witness("rcc", 0),
            witness("spi1", 0),
            rec("WARNING", "spi1", "Unhandled write to offset 0x0."),
            "plain console text".to_owned(),
            end("spi1", 1),
            end("rcc", 1),
        ];
        assert_eq!(run(&log, &["rcc", "spi1"]), []);
        // A carriage return the console leaves is not part of the line.
        let crlf = [witness("spi1", 0) + "\r", end("spi1", 1) + "\r"];
        assert_eq!(run(&crlf, &["spi1"]), []);
    }

    fn acknowledged(src: &str, seq: u32, class: &str, field: &str, version: &str) -> String {
        rec(
            "INFO",
            src,
            &format!(
                r#"{{"tviburi":"acknowledged","seq":{seq},"class":"{class}","peripheral":"{src}","register":"RCC_CFGR","field":"{field}","value":"010","reset":"twin","reset_value":"000","row":"r","behaves_as":"stored","citation":"RM0433 8.7.7","model_version":"{version}","access":{{"offset":"0x10","value":"0x8908800","width":32,"pc":"0x081088B8","virtual_time":"00:00:00.000000000"}}}}"#
            ),
        )
    }

    /// `AET-WO-4420` Q11 (a): an acknowledged record is an info finding, one
    /// per instance, class, register and field with its count, after every
    /// fault; it is read in sequence and of the pinned release like any other.
    #[test]
    fn acknowledged_fields_are_named_once_each_with_their_count_and_never_fail() {
        let log = [
            witness("rcc", 0),
            acknowledged("rcc", 1, "stock-wrong", "MCO1", V),
            acknowledged("rcc", 2, "stock-wrong", "MCO1", V),
            acknowledged("rcc", 3, "acknowledged", "MCO2", V),
            end("rcc", 4),
        ];
        let f = run(&log, &["rcc"]);
        assert_eq!(kinds(&f), [ACKNOWLEDGED, ACKNOWLEDGED]);
        assert_eq!(
            f[0].message,
            "rcc: stock-wrong RCC_CFGR MCO1, recorded 2 time(s), the first 010 at pc 0x081088B8: behaves as stored (RM0433 8.7.7)"
        );
        assert!(
            f[1].message
                .starts_with("rcc: acknowledged RCC_CFGR MCO2, recorded 1 time(s)")
        );
        // Another release, another class, or a field absent: each fails by name.
        let other = "sha256:".to_owned() + &"0".repeat(64);
        for (record, kind) in [
            (
                acknowledged("rcc", 1, "stock-wrong", "MCO1", &other),
                RELEASE_MISMATCH,
            ),
            (acknowledged("rcc", 1, "modeled", "MCO1", V), RECORD_INVALID),
            (
                acknowledged("rcc", 1, "stock-wrong", "MCO1", V).replace(r#""field":"MCO1","#, ""),
                RECORD_INVALID,
            ),
        ] {
            let log = [witness("rcc", 0), record, end("rcc", 2)];
            assert!(kinds(&run(&log, &["rcc"])).contains(&kind), "{kind}");
        }
        // One cut from the sequence is a gap, as any record's is.
        let gap = [
            witness("rcc", 0),
            acknowledged("rcc", 2, "stock-wrong", "MCO1", V),
            end("rcc", 3),
        ];
        assert!(kinds(&run(&gap, &["rcc"])).contains(&RECORD_INVALID));
    }

    #[test]
    fn a_refusal_fails_by_its_rule_register_and_pc_and_one_with_no_pc_fails_alike() {
        for pc in ["0x08000C92", "none"] {
            let f = run(
                &[witness("spi1", 0), refusal(1, pc), end("spi1", 2)],
                &["spi1"],
            );
            assert_eq!(kinds(&f), [REFUSAL], "{pc}");
            assert_eq!(
                f[0].message,
                format!(
                    "spi1: TVI-SPI-MODF (unmodeled) on SPI_CR1 / SPI_CFG2: CFG2.SSM (bit 26) = 0; \
                     the access: 0x1001 at offset 0x0, pc {pc}, virtual time 00:00:00.000016880"
                )
            );
        }
        // Refusals come first, and a refusal with no witness or end still names both.
        let f = run(&[refusal(0, "none")], &["spi1"]);
        assert_eq!(kinds(&f), [REFUSAL, WITNESS_MISSING, END_MISSING]);
    }

    #[test]
    fn a_missing_witness_or_end_fails_by_name_and_so_does_an_empty_guarded_set() {
        assert_eq!(kinds(&run(&[], &["spi1"])), [WITNESS_MISSING, END_MISSING]);
        assert_eq!(kinds(&run(&[end("spi1", 0)], &["spi1"])), [WITNESS_MISSING]);
        assert_eq!(kinds(&run(&[witness("spi1", 0)], &["spi1"])), [END_MISSING]);
        // A guard that never loaded is missed by the set the class map gave, not
        // by the sources the run logged.
        let f = run(&[witness("rcc", 0), end("rcc", 1)], &["rcc", "spi1"]);
        assert_eq!(kinds(&f), [WITNESS_MISSING, END_MISSING]);
        assert!(f[0].message.starts_with("spi1: "), "{f:?}");
        assert_eq!(kinds(&run(&[], &[])), [WITNESS_MISSING]);
    }

    #[test]
    fn another_release_and_a_recorded_mode_fail_by_name() {
        let other = witness("spi1", 0).replace(&V[7..], &"0".repeat(64));
        assert_eq!(
            kinds(&run(&[other, end("spi1", 1)], &["spi1"])),
            [RELEASE_MISMATCH]
        );
        let recorded = witness("spi1", 0).replace("enforcing", "recorded");
        assert_eq!(
            kinds(&run(&[recorded, end("spi1", 1)], &["spi1"])),
            [RECORDED]
        );
        let modeless = witness("spi1", 0).replace(r#","mode":"enforcing""#, "");
        assert_eq!(
            kinds(&run(&[modeless, end("spi1", 1)], &["spi1"])),
            [RECORDED]
        );
        let would = rec(
            "WARNING",
            "spi1",
            r#"{"tviburi":"would-refuse","seq":1,"rule":"R"}"#,
        );
        let f = run(&[witness("spi1", 0), would, end("spi1", 2)], &["spi1"]);
        assert_eq!(kinds(&f), [RECORDED]);
    }

    #[test]
    fn a_witness_from_another_guard_and_an_end_of_another_release_fail_by_name() {
        let log = [witness("spi1", 0), end("spi1", 1)];
        let f = typed(&log, &[("spi1", "Tviburi.GuardedSTM32H7_SPI")]);
        assert_eq!(kinds(&f), [GUARD_MISMATCH]);
        assert!(
            f[0].message
                .contains("from G, not the class map's GuardedSTM32H7_SPI"),
            "{f:?}"
        );
        let guardless = witness("spi1", 0).replace(r#""guard":"G","#, "");
        assert_eq!(
            kinds(&run(&[guardless, end("spi1", 1)], &["spi1"])),
            [GUARD_MISMATCH]
        );
        let other_end = end("spi1", 1).replace(&V[7..], &"0".repeat(64));
        let f = run(&[witness("spi1", 0), other_end], &["spi1"]);
        assert_eq!(kinds(&f), [RELEASE_MISMATCH]);
        assert!(f[0].message.contains("the end names sha256:000"), "{f:?}");
    }

    #[test]
    fn a_class_map_type_that_is_not_exactly_tviburi_and_one_name_is_refused() {
        let log = [witness("spi1", 0), end("spi1", 1)];
        for ty in [
            "G",
            "tviburi.G",
            "Tviburi.",
            "Tviburi.A.G",
            "Other.G",
            "Tviburi.G ",
        ] {
            let f = typed(&log, &[("spi1", ty)]);
            assert_eq!(kinds(&f), [GUARD_MISMATCH], "{ty:?}");
            assert!(
                f[0].message.starts_with("spi1: the class map's type"),
                "{ty:?}"
            );
        }
        assert_eq!(typed(&log, &[("spi1", "Tviburi.G")]), []);
    }

    #[test]
    fn sequence_and_shape_faults_are_invalid_records() {
        for log in [
            vec![witness("spi1", 0), end("spi1", 2)],
            vec![witness("spi1", 0), witness("spi1", 1), end("spi1", 2)],
            vec![witness("spi1", 0), end("spi1", 1), end("spi1", 2)],
            vec![witness("spi1", 1), end("spi1", 2)],
        ] {
            assert!(
                kinds(&run(&log, &["spi1"])).contains(&RECORD_INVALID),
                "{log:?}"
            );
        }
        for bad in [
            r#"{"tviburi":"witness","seq":0"#,
            r#"{"tviburi":"witness","seq":0} (2)"#,
            r#"{"tviburi":"other","seq":0}"#,
            r#"{"seq":0}"#,
            r#"{"tviburi":1,"seq":0}"#,
        ] {
            let log = [witness("spi1", 0), rec("INFO", "spi1", bad), end("spi1", 1)];
            let k = kinds(&run(&log, &["spi1"]));
            assert!(
                !k.is_empty() && k.iter().all(|k| *k == RECORD_INVALID),
                "{bad}: {k:?}"
            );
        }
        let kindless = rec(
            "ERROR",
            "spi1",
            r#"{"tviburi":"refusal","seq":1,"rule":"R"}"#,
        );
        let f = run(&[witness("spi1", 0), kindless, end("spi1", 2)], &["spi1"]);
        assert_eq!(kinds(&f), [REFUSAL, RECORD_INVALID]);
    }

    #[test]
    fn a_record_from_an_unguarded_source_or_unframed_fails_and_a_forged_uart_line_is_ignored() {
        let other = witness("spi1", 0).replace("] spi1: ", "] spi2: ");
        let f = run(&[witness("spi1", 0), other, end("spi1", 1)], &["spi1"]);
        assert_eq!(kinds(&f), [RECORD_INVALID]);
        assert!(
            f[0].message
                .contains("spi2: a record from an instance that is not guarded")
        );
        for noise in [
            format!("(machine-0) {}", refusal(0, "none")),
            refusal(0, "none")[1..].to_owned(),
            "spi1: {\"tviburi\":\"refusal\",\"seq\":0}".to_owned(),
            refusal(0, "none").replace("[ERROR]", "[FATAL]"),
        ] {
            let f = run(
                &[witness("spi1", 0), noise.clone(), end("spi1", 1)],
                &["spi1"],
            );
            assert_eq!(kinds(&f), [RECORD_INVALID], "{noise}");
            assert!(f[0].message.contains("cannot be framed"), "{noise}");
        }
        // The firmware's own UART line quoting a record is not one.
        let forged = rec(
            "INFO",
            "usart3",
            &format!("[host: 0.29s|virt: 0s] {}", refusal(0, "none")),
        );
        assert_eq!(
            run(&[witness("spi1", 0), forged, end("spi1", 1)], &["spi1"]),
            []
        );
    }

    #[test]
    fn is_record_finds_a_record_framed_or_not() {
        assert!(is_record(&refusal(1, "none")));
        assert!(is_record("spi1: {\"tviburi\":\"end\"}"));
        assert!(!is_record(
            "[00:00:00.000000000] [ERROR] spi1: Unhandled write"
        ));
    }
}
