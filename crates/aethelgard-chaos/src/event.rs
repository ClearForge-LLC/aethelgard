//! Trace items: the header, the events, and the manifest, each as a CBOR
//! array of the shape `README.md` states.

use crate::cbor::Value;
use crate::record::{self, Record};

/// The only time unit the trace admits.
pub const TIME_UNIT: &str = "ns";
/// The format version of the mirror record.
pub const VERSION: u64 = 1;
/// The format version of the trace header: each version from 2, what it
/// changed, is a row of [`TRACE_CHANGES`]. An archive of any other version is
/// refused by name (`Fault::Version`); an older one with the rows since it
/// (`AET-WO-2310`, `AET-WO-1215`'s pattern).
pub const TRACE_VERSION: u64 = TRACE_CHANGES[TRACE_CHANGES.len() - 1].version;

/// One trace version and what it changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceChange {
    pub version: u64,
    pub work_order: &'static str,
    pub change: &'static str,
}

const fn row(version: u64, work_order: &'static str, change: &'static str) -> TraceChange {
    TraceChange {
        version,
        work_order,
        change,
    }
}

/// Every trace version from 2, in order; the last is [`TRACE_VERSION`].
pub const TRACE_CHANGES: &[TraceChange] = &[
    row(2, "AET-WO-2300", "the campaign's event kinds 5 to 14"),
    row(
        3,
        "AET-WO-3100",
        "kind 15, the solved I2C bus, and the run rules that join to it",
    ),
    row(4, "AET-WO-2301", "kinds 16 to 20, a declared supply droop"),
    row(
        5,
        "AET-WO-2204",
        "kind 13 is the device model's log of each identity read, and kind 19 carries the same",
    ),
    row(
        6,
        "AET-WO-2205",
        "the header names the tools that judged the run; kind 7 is the rise time computed; kinds 7 and 8 state the deck's window; kind 10 carries the executable segments; kind 19's witness is its lines",
    ),
    row(
        7,
        "AET-WO-4200",
        "kinds 21 to 23 (an SPI identity read, its witness, the solved SPI controller) and override 4 (an SPI device absent)",
    ),
    row(
        8,
        "AET-WO-4300a",
        "kinds 24 to 26 (a solved motor output, its static timing check, its twin witness)",
    ),
    row(
        9,
        "AET-WO-4210",
        "kinds 12, 13, 21 and 22 are one event per step of a device's script",
    ),
    row(
        10,
        "AET-WO-4220",
        "a device of several configuration writes names each step configure 1 to configure 4",
    ),
    row(
        11,
        "AET-WO-4300b",
        "kinds 27 to 29 (a solved serial port, its static framing judgement, its twin witness)",
    ),
    row(
        12,
        "AET-WO-4230",
        "kind 10 carries the brown-out word and the flash controller's accesses",
    ),
    row(
        13,
        "AET-WO-2302",
        "every board boots 100 ms with per-witness windows: kind 26's anchor, kind 29's injection instant, kind 30's judge stops",
    ),
    row(
        14,
        "AET-WO-4400g",
        "kind 26's period and high time are the ns Renode realizes at kind 25's kernel_hz",
    ),
    row(
        15,
        "AET-WO-2304b",
        "kind 31, a battery sag's chain; overrides 6 (battery_sag) and 7 (rail_out_of_band)",
    ),
    row(
        16,
        "AET-WO-3305",
        "kind 13's absent holds the addresses found absent during its own step",
    ),
    row(
        17,
        "AET-WO-2305",
        "kind 32, a droop's recovery bound from the same boot undisturbed; kind 19 probes at it",
    ),
    row(
        18,
        "AET-WO-1211c",
        "a pin device: kinds 33 to 37; overrides 8 (pin_held) and 9 (analog_value)",
    ),
    row(
        19,
        "AET-WO-2310",
        "each header tool is [name, version, sha256 or nothing], with ngspice's library and rust-toolchain's sysroot; overrides 3 and 6 plant their instant from_boot_word_ns, signed, and the droop states no bor_level; kinds 16 and 31 carry the resolved instant, kind 16 the specification's BOR level; kind 32 is archived for every planted run",
    ),
    row(
        20,
        "AET-WO-4400i",
        "kinds 38 to 40, a foreign run's declared input (the file verbatim), its stimuli and the firmware's transmitted bytes",
    ),
    row(
        21,
        "AET-WO-4417d2c",
        "kind 41, a guarded run's Tviburi release, ledger and guarded instances; the header names tviburi and tviburi-ledger, each hashed, exactly when kind 41 is archived",
    ),
    row(
        22,
        "AET-WO-4420",
        "kind 42, a stand-ins test run's admitted tools; kind 41 names the guarded instances alone, and a guarded run's release and ledger hashes are release.cbor beside the trace; the header names twin (stock or tviburi), Renode's recorded hash, each stock Renode file at its pin, stand-ins exactly when kind 42 is archived, and a guarded run's Tviburi entries in place of its release and ledger; a foreign run's header is held to its records too, and its records may hold kinds 41 and 42",
    ),
];

/// The rows after `found`, oldest first: what an archive of `found` lacks.
/// Empty for a version that is not older than this reader's.
pub fn changes_since(found: u64) -> &'static [TraceChange] {
    &TRACE_CHANGES[TRACE_CHANGES.partition_point(|c| c.version <= found)..]
}
/// The manifest's version. 2 since `AET-WO-0400a`: `state_hash` chains each
/// event's delta, not the whole state, so a version-1 manifest means a hash
/// this reader no longer computes.
pub const MANIFEST_VERSION: u64 = 2;
/// The longest tool version a header carries.
pub const MAX_TOOL_VERSION_BYTES: usize = 256;
pub const TRACE_MAGIC: &str = "aethelgard-trace";
pub const MANIFEST_MAGIC: &str = "aethelgard-manifest";
pub const MIRROR_MAGIC: &str = "aethelgard-mirror";

/// One simulator event. The timestamp is in [`TIME_UNIT`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    RegisterWrite {
        timestamp: u64,
        address: u32,
        value: u32,
    },
    PinLevel {
        timestamp: u64,
        pin: String,
        level: u8,
    },
    Interrupt {
        timestamp: u64,
        line: u16,
    },
    AnalogSample {
        timestamp: u64,
        net: String,
        microvolts: i64,
    },
    FaultInjected {
        timestamp: u64,
        scenario: String,
        detail: String,
    },
    /// Kinds 5 to 20: a campaign run's records (`AET-WO-2300`, `AET-WO-3100`,
    /// `AET-WO-2301`).
    Record {
        timestamp: u64,
        record: Record,
    },
}

/// Why an item cannot be built from a decoded value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    UnknownKind(u64),
    Malformed(&'static str),
    Version(u64),
}

fn malformed<T>(reason: &'static str) -> Result<T, Fault> {
    Err(Fault::Malformed(reason))
}

/// A pin, net or scenario name: 1 to 64 bytes of printable ASCII, no space.
pub fn name_ok(s: &str) -> bool {
    (1..=64).contains(&s.len()) && s.bytes().all(|b| (0x21..=0x7e).contains(&b))
}

/// Free text: up to `max` bytes of printable ASCII, space included.
pub fn text_ok(s: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&s.len()) && s.bytes().all(|b| (0x20..=0x7e).contains(&b))
}

fn uint(v: &Value) -> Option<u64> {
    match v {
        Value::Uint(n) => Some(*n),
        _ => None,
    }
}

fn text(v: &Value) -> Option<&str> {
    match v {
        Value::Text(t) => Some(t),
        _ => None,
    }
}

impl Event {
    pub fn timestamp(&self) -> u64 {
        match self {
            Self::RegisterWrite { timestamp, .. }
            | Self::PinLevel { timestamp, .. }
            | Self::Interrupt { timestamp, .. }
            | Self::AnalogSample { timestamp, .. }
            | Self::FaultInjected { timestamp, .. }
            | Self::Record { timestamp, .. } => *timestamp,
        }
    }

    /// The field-level rules of `README.md`; the writer and the reader both apply them.
    pub fn check(&self) -> Result<(), &'static str> {
        match self {
            Self::RegisterWrite { .. } => Ok(()),
            Self::PinLevel { pin, level, .. } => {
                if !name_ok(pin) {
                    Err("pin name is not 1 to 64 printable ASCII bytes")
                } else if *level > 1 {
                    Err("pin level is not 0 or 1")
                } else {
                    Ok(())
                }
            }
            Self::Interrupt { line, .. } => {
                if *line > 1023 {
                    Err("interrupt line exceeds 1023")
                } else {
                    Ok(())
                }
            }
            Self::AnalogSample { net, .. } => {
                if name_ok(net) {
                    Ok(())
                } else {
                    Err("net name is not 1 to 64 printable ASCII bytes")
                }
            }
            Self::FaultInjected {
                scenario, detail, ..
            } => {
                if !name_ok(scenario) {
                    Err("scenario name is not 1 to 64 printable ASCII bytes")
                } else if !text_ok(detail, 0, 1024) {
                    Err("detail is not 0 to 1024 printable ASCII bytes")
                } else {
                    Ok(())
                }
            }
            Self::Record { record, .. } => record.check(),
        }
    }

    pub fn to_value(&self) -> Value {
        let t = |s: &str| Value::Text(s.to_owned());
        let u = |n: u64| Value::Uint(n);
        let items = match self {
            Self::RegisterWrite {
                timestamp,
                address,
                value,
            } => {
                vec![
                    u(0),
                    u(*timestamp),
                    u(u64::from(*address)),
                    u(u64::from(*value)),
                ]
            }
            Self::PinLevel {
                timestamp,
                pin,
                level,
            } => {
                vec![u(1), u(*timestamp), t(pin), u(u64::from(*level))]
            }
            Self::Interrupt { timestamp, line } => {
                vec![u(2), u(*timestamp), u(u64::from(*line))]
            }
            Self::AnalogSample {
                timestamp,
                net,
                microvolts,
            } => {
                vec![u(3), u(*timestamp), t(net), Value::from_i64(*microvolts)]
            }
            Self::FaultInjected {
                timestamp,
                scenario,
                detail,
            } => {
                vec![u(4), u(*timestamp), t(scenario), t(detail)]
            }
            Self::Record { timestamp, record } => {
                let mut items = vec![u(record.kind()), u(*timestamp)];
                items.extend(record.fields());
                items
            }
        };
        Value::Array(items)
    }

    pub fn from_value(value: &Value) -> Result<Self, Fault> {
        let Value::Array(items) = value else {
            return malformed("event is not an array");
        };
        let Some(kind) = items.first().and_then(uint) else {
            return malformed("event has no unsigned kind");
        };
        if kind > record::LAST_KIND {
            return Err(Fault::UnknownKind(kind));
        }
        let Some(timestamp) = items.get(1).and_then(uint) else {
            return malformed("event has no unsigned timestamp");
        };
        let event = match (kind, &items[2..]) {
            (0, [a, v]) => match (uint(a).map(u32::try_from), uint(v).map(u32::try_from)) {
                (Some(Ok(address)), Some(Ok(value))) => Self::RegisterWrite {
                    timestamp,
                    address,
                    value,
                },
                _ => return malformed("register write field is not a u32"),
            },
            (1, [p, l]) => match (text(p), uint(l).map(u8::try_from)) {
                (Some(pin), Some(Ok(level))) => Self::PinLevel {
                    timestamp,
                    pin: pin.to_owned(),
                    level,
                },
                _ => return malformed("pin level fields have the wrong types"),
            },
            (2, [l]) => match uint(l).map(u16::try_from) {
                Some(Ok(line)) => Self::Interrupt { timestamp, line },
                _ => return malformed("interrupt line is not a u16"),
            },
            (3, [n, m]) => match (text(n), m.as_i64()) {
                (Some(net), Some(microvolts)) => Self::AnalogSample {
                    timestamp,
                    net: net.to_owned(),
                    microvolts,
                },
                _ => return malformed("analog sample fields have the wrong types"),
            },
            (4, [s, d]) => match (text(s), text(d)) {
                (Some(scenario), Some(detail)) => Self::FaultInjected {
                    timestamp,
                    scenario: scenario.to_owned(),
                    detail: detail.to_owned(),
                },
                _ => return malformed("fault fields have the wrong types"),
            },
            (record::FIRST_KIND.., payload) => match Record::from_fields(kind, payload) {
                Some(record) => Self::Record { timestamp, record },
                None => return malformed("campaign record fields have the wrong types or length"),
            },
            _ => return malformed("event payload has the wrong length"),
        };
        match event.check() {
            Ok(()) => Ok(event),
            Err(reason) => malformed(reason),
        }
    }
}

/// The first item of `trace.cbor`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub run_id: [u8; 16],
    /// `[name, sha256]`, sorted by name, names unique (`INV-03`).
    pub artifacts: Vec<(String, [u8; 32])>,
    /// `[name, version]` of each tool that judged the run, as the tool
    /// reported it, sorted by name, names unique (`AET-WO-2205` §1.1, review
    /// B4). Replay reports them; it does not require them equal to the
    /// replaying host's.
    pub tools: Vec<(String, String)>,
    /// `[name, sha256]` of each tool whose bytes were hashed, every name one
    /// of [`Header::tools`], sorted, unique (`AET-WO-2310`): written as the
    /// third item of that tool's entry, `[]` for a tool not hashed.
    pub tool_sha256: Vec<(String, [u8; 32])>,
}

impl Header {
    /// The sha256 the header holds for the tool `name`, if any.
    pub fn sha256_of(&self, name: &str) -> Option<&[u8; 32]> {
        self.tool_sha256
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, h)| h)
    }

    pub fn check(&self) -> Result<(), &'static str> {
        for (name, _) in &self.artifacts {
            if !text_ok(name, 1, 1024) {
                return Err("artifact name is not 1 to 1024 printable ASCII bytes");
            }
        }
        if self.artifacts.windows(2).any(|w| w[0].0 >= w[1].0) {
            return Err("artifacts are not sorted by unique name");
        }
        if !self
            .tools
            .iter()
            .all(|(name, version)| name_ok(name) && text_ok(version, 1, MAX_TOOL_VERSION_BYTES))
        {
            return Err("a tool is not a name and 1 to 256 printable ASCII bytes of version");
        }
        if self.tools.windows(2).any(|w| w[0].0 >= w[1].0) {
            return Err("tools are not sorted by unique name");
        }
        if self.tool_sha256.windows(2).any(|w| w[0].0 >= w[1].0) {
            return Err("tool hashes are not sorted by unique name");
        }
        if !self
            .tool_sha256
            .iter()
            .all(|(name, _)| self.tools.iter().any(|(n, _)| n == name))
        {
            return Err("a tool hash names no tool of the header");
        }
        Ok(())
    }

    pub fn to_value(&self) -> Value {
        let artifacts = self
            .artifacts
            .iter()
            .map(|(name, hash)| {
                Value::Array(vec![Value::Text(name.clone()), Value::Bytes(hash.to_vec())])
            })
            .collect();
        Value::Array(vec![
            Value::Text(TRACE_MAGIC.to_owned()),
            Value::Uint(TRACE_VERSION),
            Value::Bytes(self.run_id.to_vec()),
            Value::Text(TIME_UNIT.to_owned()),
            Value::Array(artifacts),
            Value::Array(
                self.tools
                    .iter()
                    .map(|(name, version)| {
                        Value::Array(vec![
                            Value::Text(name.clone()),
                            Value::Text(version.clone()),
                            Value::Array(
                                self.sha256_of(name)
                                    .map(|h| Value::Bytes(h.to_vec()))
                                    .into_iter()
                                    .collect(),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ])
    }

    pub fn from_value(value: &Value) -> Result<Self, Fault> {
        let items = envelope(value, TRACE_MAGIC, TRACE_VERSION)?;
        let [
            _,
            _,
            Value::Bytes(run_id),
            Value::Text(unit),
            Value::Array(list),
            Value::Array(tool_list),
        ] = items
        else {
            return malformed("header has the wrong shape");
        };
        if unit != TIME_UNIT {
            return malformed("time unit is not ns");
        }
        let Ok(run_id) = <[u8; 16]>::try_from(run_id.as_slice()) else {
            return malformed("run id is not 16 bytes");
        };
        let mut artifacts = Vec::with_capacity(list.len());
        for entry in list {
            let Value::Array(pair) = entry else {
                return malformed("artifact is not an array");
            };
            let [Value::Text(name), Value::Bytes(hash)] = pair.as_slice() else {
                return malformed("artifact is not [name, sha256]");
            };
            let Ok(hash) = <[u8; 32]>::try_from(hash.as_slice()) else {
                return malformed("artifact hash is not 32 bytes");
            };
            artifacts.push((name.clone(), hash));
        }
        let mut tools = Vec::with_capacity(tool_list.len());
        let mut tool_sha256 = Vec::new();
        for entry in tool_list {
            let Value::Array(triple) = entry else {
                return malformed("tool is not an array");
            };
            let [Value::Text(name), Value::Text(version), Value::Array(hash)] = triple.as_slice()
            else {
                return malformed("tool is not [name, version, [] or [sha256]]");
            };
            match hash.as_slice() {
                [] => {}
                [Value::Bytes(h)] => {
                    let Ok(h) = <[u8; 32]>::try_from(h.as_slice()) else {
                        return malformed("tool hash is not 32 bytes");
                    };
                    tool_sha256.push((name.clone(), h));
                }
                _ => return malformed("tool hash is not [] or [sha256]"),
            }
            tools.push((name.clone(), version.clone()));
        }
        let header = Self {
            run_id,
            artifacts,
            tools,
            tool_sha256,
        };
        match header.check() {
            Ok(()) => Ok(header),
            Err(reason) => malformed(reason),
        }
    }
}

/// Check the magic and the version of a `[magic, version, …]` item and
/// return its elements. The version is judged before the shape, so a future
/// format reads as an unknown version and not as a malformed one.
fn envelope<'a>(value: &'a Value, magic: &str, version: u64) -> Result<&'a [Value], Fault> {
    let Value::Array(items) = value else {
        return malformed("item is not an array");
    };
    if items.first().and_then(text) != Some(magic) {
        return malformed("magic text is wrong");
    }
    match items.get(1).and_then(uint) {
        Some(found) if found == version => Ok(items),
        Some(other) => Err(Fault::Version(other)),
        None => malformed("item has no unsigned version"),
    }
}

/// `manifest.cbor`: what makes a run committed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub trace_bytes: u64,
    pub trace_sha256: [u8; 32],
    pub event_count: u64,
    pub state_hash: [u8; 32],
}

impl Manifest {
    pub fn to_value(&self) -> Value {
        Value::Array(vec![
            Value::Text(MANIFEST_MAGIC.to_owned()),
            Value::Uint(MANIFEST_VERSION),
            Value::Uint(self.trace_bytes),
            Value::Bytes(self.trace_sha256.to_vec()),
            Value::Uint(self.event_count),
            Value::Bytes(self.state_hash.to_vec()),
        ])
    }

    pub fn from_value(value: &Value) -> Result<Self, Fault> {
        let items = envelope(value, MANIFEST_MAGIC, MANIFEST_VERSION)?;
        let [
            _,
            _,
            Value::Uint(trace_bytes),
            Value::Bytes(sha),
            Value::Uint(event_count),
            Value::Bytes(state),
        ] = items
        else {
            return malformed("manifest has the wrong shape");
        };
        let (Ok(trace_sha256), Ok(state_hash)) = (
            <[u8; 32]>::try_from(sha.as_slice()),
            <[u8; 32]>::try_from(state.as_slice()),
        ) else {
            return malformed("manifest hash is not 32 bytes");
        };
        Ok(Self {
            trace_bytes: *trace_bytes,
            trace_sha256,
            event_count: *event_count,
            state_hash,
        })
    }
}
