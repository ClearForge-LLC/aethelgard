//! `check pinout` (`AET-WO-4400a`): the pinout check of `aethelgard-pincheck`
//! over a linked firmware ELF, optionally its `hwdef.h`, a `SolvedTopology`
//! and a declared allow-list. It starts no process: the check reads bytes.
//!
//! The package is the solver's own pin table for `STM32H753ZITx`, the one
//! part the check's register layout knows. A topology naming another MCU is
//! refused (`PartMismatch`, `AET-WO-1218`).

use std::path::Path;

use aethelgard_pincheck::{AllowList, Judgement, Refusal as CheckRefusal};
use serde::Serialize;
use serde_json::error::Category;
use sha2::{Digest, Sha256};

use crate::input::hex;
use crate::run::Stop;
use crate::{EXIT_INTERNAL, EXIT_INVALID_SPEC, EXIT_TOOL_ERROR, EXIT_UNREADABLE, read_input};

/// The verdict: the check's judgement (`ok` first among its fields) and the
/// sha256 of every input it read.
#[derive(Serialize)]
pub struct Verdict {
    pub check: &'static str,
    /// The topology's lifecycle banner (`AET-WO-1607` (6)); absent when empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lifecycle: Vec<String>,
    pub topology_sha256: String,
    pub elf_sha256: String,
    pub hwdef_h_sha256: Option<String>,
    pub allow_sha256: Option<String>,
    #[serde(flatten)]
    pub judgement: Judgement,
}

fn sha256(bytes: &[u8]) -> String {
    hex(Sha256::digest(bytes))
}

fn read(path: &Path) -> Result<Vec<u8>, Stop> {
    read_input(Some(path)).map_err(|r| Stop {
        code: EXIT_UNREADABLE,
        kind: r.error.kind,
        id: Some(path.display().to_string()),
        message: r.error.message,
    })
}

pub(crate) fn refused(err: CheckRefusal) -> Stop {
    let code = match err {
        // Two witnesses of one image that disagree: never a verdict (RUL-10).
        CheckRefusal::DecodesDisagree { .. } => EXIT_TOOL_ERROR,
        CheckRefusal::InvalidPin { .. }
        | CheckRefusal::NoPinSpeed { .. }
        | CheckRefusal::GpioNotJudged { .. }
        | CheckRefusal::SwdPinNamed { .. }
        | CheckRefusal::PartMismatch { .. } => EXIT_INVALID_SPEC,
        // `AET-WO-5105`: `run` judges the topology's part first, exit 2, so
        // the one `admit` refuses here is the vendored table's own: a
        // corrupted build, as `UnsupportedPart` was (`AET-WO-4429`).
        CheckRefusal::PartNotModelled(_) => EXIT_INTERNAL,
        CheckRefusal::Elf { .. }
        | CheckRefusal::Header { .. }
        | CheckRefusal::Conditional { .. }
        | CheckRefusal::Allow { .. } => EXIT_UNREADABLE,
    };
    Stop {
        code,
        kind: err.kind(),
        id: err.id(),
        message: err.to_string(),
    }
}

/// A topology's bytes as a `SolvedTopology`: the wrong shape is exit 2
/// (`SchemaViolation`), not JSON exit 3 (`InvalidJson`). `generate hwdef`
/// reads its input the same way.
pub(crate) fn parse_topology(bytes: &[u8]) -> Result<aethelgard_ir::SolvedTopology, Stop> {
    serde_json::from_slice(bytes).map_err(|err| {
        let (code, kind) = if err.classify() == Category::Data {
            (EXIT_INVALID_SPEC, "SchemaViolation")
        } else {
            (EXIT_UNREADABLE, "InvalidJson")
        };
        Stop {
            code,
            kind,
            id: None,
            message: format!("the topology: {err}"),
        }
    })
}

/// Reads the topology and refuses what it alone decides (`AET-WO-4410` (6),
/// `1218` F4), then reads the image, `hwdef.h` and the allow-list, and judges.
pub fn check(
    topology: &Path,
    elf: &Path,
    hwdef_h: Option<&Path>,
    allow: Option<&Path>,
) -> Result<Verdict, Stop> {
    let topology_bytes = read(topology)?;
    let topology = parse_topology(&topology_bytes)?;
    // `AET-WO-5105`: a part the check does not model computes nothing, the
    // topology's `validate` included (whose analog pads are the part's).
    // The input's fault, so exit 2 (`AET-WO-5102` F3).
    aethelgard_ir::family::modelled(&topology.mcu, aethelgard_ir::family::Gate::CheckPinout)
        .map_err(|e| Stop {
            code: EXIT_INVALID_SPEC,
            ..refused(CheckRefusal::PartNotModelled(e))
        })?;
    topology.validate().map_err(|err| Stop {
        code: EXIT_INVALID_SPEC,
        kind: err.kind(),
        id: err.id().map(str::to_owned),
        message: format!("the topology: {err}"),
    })?;
    let table = crate::mcu_pin_table(aethelgard_pincheck::PART).map_err(crate::stop_of)?;
    aethelgard_pincheck::admit(&topology, &table).map_err(refused)?;

    let elf_bytes = read(elf)?;
    let header_bytes = hwdef_h.map(read).transpose()?;
    let allow_bytes = allow.map(read).transpose()?;
    // AET-WO-4412 (ruled 2026-11-26T17:35Z): the one defaults.parm admitted is
    // the one `generate hwdef` writes for this topology, byte for byte. A
    // topology it refuses, or one it writes no defaults for, admits none.
    let defaults = aethelgard_hwdef::generate(&topology)
        .ok()
        .and_then(|h| h.defaults);
    let config = aethelgard_pincheck::elf::read_admitting(&elf_bytes, defaults.as_deref())
        .map_err(refused)?;
    let header = match &header_bytes {
        Some(bytes) => {
            let text = std::str::from_utf8(bytes).map_err(|_| Stop {
                code: EXIT_UNREADABLE,
                kind: "MalformedHeader",
                id: None,
                message: "hwdef.h is not UTF-8".into(),
            })?;
            Some(aethelgard_pincheck::header::read(text).map_err(refused)?)
        }
        None => None,
    };
    let allow_list = match &allow_bytes {
        Some(bytes) => AllowList::parse(bytes).map_err(refused)?,
        None => AllowList::default(),
    };
    let mut judgement =
        aethelgard_pincheck::judge(&topology, &table, &config, header.as_ref(), &allow_list)
            .map_err(refused)?;
    // AET-WO-4400b2: ArduPilot's device tables, from hwdef.h and the ELF's
    // serial table, against the topology.
    if let Some(bytes) = &header_bytes {
        let text = std::str::from_utf8(bytes).expect("checked above");
        let parts = aethelgard_ir::parts::table().map_err(|err| Stop {
            code: EXIT_INTERNAL,
            kind: err.kind(),
            id: None,
            message: format!("the parts table is unusable: {err}"),
        })?;
        let pre = aethelgard_pincheck::header::preprocess(text).map_err(refused)?;
        let findings = aethelgard_pincheck::identity::judge(&topology, parts, &pre, &elf_bytes)
            .map_err(refused)?;
        judgement = judgement.with_identity(findings);
    } else {
        // `AET-WO-4418` F1: without hwdef.h the firmware's identity is not
        // judged, and the check does not pass on its GPIO table alone.
        judgement = judgement.without_identity();
    }
    Ok(Verdict {
        check: "pinout",
        lifecycle: topology.lifecycle_banner().unwrap_or_default(),
        topology_sha256: sha256(&topology_bytes),
        elf_sha256: sha256(&elf_bytes),
        hwdef_h_sha256: header_bytes.as_deref().map(sha256),
        allow_sha256: allow_bytes.as_deref().map(sha256),
        judgement,
    })
}
