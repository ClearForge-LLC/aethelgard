//! Tier 1: `aethelgard check pinout`'s exit codes and its one JSON line
//! (`AET-WO-4400a`), on the synthetic ELF of `aethelgard-pincheck`'s tests and
//! the solver's real pin table. The real ArduPilot ELFs are judged in CI.

#[path = "../../aethelgard-pincheck/tests/common/mod.rs"]
mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use common::{Elf, step_g_words};

fn dir(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("pinout-{name}"));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

const TOPOLOGY: &str = "../aethelgard-pincheck/tests/common/topology.json";
const ALLOW: &str = "../aethelgard-pincheck/fixtures/step-g.allow.json";

/// Runs the check; returns the exit code and stdout's one line.
fn run(
    d: &Path,
    elf: &Elf,
    header: Option<[[u32; 7]; 11]>,
    topology: &str,
    allow: &str,
) -> (i32, String) {
    // With hwdef.h the identity judge runs (`AET-WO-4400b2`), and it reads
    // the ELF's serial table: the reference topology's one port, its console
    // on USART1, TX PA9 and RX PA10 (`AET-WO-4410` R9), as ArduPilot writes
    // SERIAL0's entry (`SD1`, the lines `PAL_LINE(GPIOA,9U)` and `10U`); and
    // its serial parameters (`AET-WO-4405`), SERIAL0's alone.
    let mut elf = elf.clone();
    if header.is_some() && elf.serial.is_none() {
        elf.serial = Some(vec![common::serial_bytes(
            &aethelgard_pincheck::elf::SerialEntry {
                instance: 1,
                is_usb: false,
                tx_line: 0x5802_0009,
                rx_line: 0x5802_000a,
                empty: false,
                driver_is_instance: true,
            },
        )]);
        elf.var_info = Some(common::var_info(&common::SERIAL0_ONLY));
    }
    fs::write(d.join("fw.elf"), elf.bytes()).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_aethelgard"));
    cmd.args(["check", "pinout", "--topology", topology, "--elf"])
        .arg(d.join("fw.elf"));
    cmd.args(["--allow", allow]);
    if let Some(words) = header {
        fs::write(d.join("hwdef.h"), common::header(&words)).unwrap();
        cmd.arg("--hwdef-h").arg(d.join("hwdef.h"));
    }
    let out = cmd.output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(stdout.lines().count(), 1, "one JSON line: {stdout}");
    (out.status.code().unwrap(), stdout)
}

#[test]
fn every_exit_code_of_check_pinout() {
    let d = dir("codes");
    let good = Elf::default();

    // 0: step G, both decodes, one `ok` key (a flattened verdict once printed two).
    let (code, line) = run(&d, &good, Some(step_g_words()), TOPOLOGY, ALLOW);
    assert_eq!(code, 0, "{line}");
    assert_eq!(line.matches("\"ok\":").count(), 1, "{line}");
    assert!(line.contains("\"ok\":true") && line.contains("\"decodes\":\"elf and hwdef.h agree\""));
    // `AET-WO-4418` F1: the same ELF without hwdef.h is never ok: exit 1,
    // its one finding `identity_not_judged`; and a file whose segment holds
    // no code is refused `ElfHasNoCode` (exit 3) before any table is read.
    let (code, line) = run(&d, &good, None, TOPOLOGY, ALLOW);
    assert_eq!(code, 1, "{line}");
    let v: serde_json::Value = serde_json::from_str(&line).unwrap();
    assert_eq!(v["ok"], false, "{v}");
    assert_eq!(
        v["findings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["kind"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["identity_not_judged"],
        "{v}"
    );
    let decoy = Elf {
        no_code: true,
        ..Elf::default()
    };
    let (code, line) = run(&d, &decoy, Some(step_g_words()), TOPOLOGY, ALLOW);
    assert_eq!(code, 3, "{line}");
    assert!(line.contains("\"kind\":\"ElfHasNoCode\""), "{line}");

    // 1: PI0 an output, which the real LQFP144 pin table does not have.
    let mut w = step_g_words();
    w[8][0] = 1;
    let (code, line) = run(
        &d,
        &Elf {
            words: w,
            ..Elf::default()
        },
        None,
        TOPOLOGY,
        ALLOW,
    );
    assert_eq!(code, 1, "{line}");
    assert!(
        line.contains(r#""check":"package","kind":"NotInPackage","pin":"PI0""#),
        "{line}"
    );

    // 5: hwdef.h says AF6 where the ELF says AF4.
    let mut other = step_g_words();
    other[1][5] = 0x6600_0000;
    let (code, line) = run(&d, &good, Some(other), TOPOLOGY, ALLOW);
    assert_eq!(code, 5, "{line}");
    assert!(
        line.contains(r#""kind":"DecodesDisagree","id":"GPIOB_AFRL""#),
        "{line}"
    );

    // 3: a malformed ELF, and an allow-list naming a topology pin.
    let (code, line) = run(
        &d,
        &Elf {
            sym_size: 304,
            ..Elf::default()
        },
        None,
        TOPOLOGY,
        ALLOW,
    );
    assert_eq!(code, 3, "{line}");
    assert!(line.contains(r#""kind":"SymbolSize""#), "{line}");
    let hide = d.join("hide.json");
    fs::write(
        &hide,
        r#"{"allow":{"PB6":{"mode":"alternate","alternate_function":4,"why":"hide"}}}"#,
    )
    .unwrap();
    let (code, line) = run(&d, &good, None, TOPOLOGY, hide.to_str().unwrap());
    assert_eq!(code, 3, "{line}");
    assert!(line.contains(r#""kind":"AllowNamesTopologyPin""#), "{line}");

    // 2: a topology of the wrong shape.
    let bad = d.join("topology.json");
    fs::write(&bad, r#"{"schema_version":3}"#).unwrap();
    let (code, line) = run(&d, &good, None, bad.to_str().unwrap(), ALLOW);
    assert_eq!(code, 2, "{line}");
    assert!(line.contains(r#""kind":"SchemaViolation""#), "{line}");
}

/// `AET-WO-1218` (`1217` R2): the reference topology with `FLASH_CS` moved
/// to `PC2`, whose pad takes only an analog input. On the H753 `validate`
/// refuses it (`AnalogPadPin`); with `mcu` renamed, the pads `validate`
/// reads are no row's, and the check refuses the topology by its part
/// (`PartNotModelled` since `AET-WO-5105` Q4, `PartMismatch` before).
#[test]
fn a_pad_claim_is_refused_whatever_the_topology_calls_its_mcu() {
    let d = dir("pad-mcu");
    let mut t: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(TOPOLOGY).unwrap()).unwrap();
    t["gpio"]["FLASH_CS"]["pin"] = "PC2".into();
    for (mcu, kind) in [
        ("STM32H753ZITx", "AnalogPadPin"),
        ("STM32H743ZITx", "PartNotModelled"),
        ("stm32h753zitx", "PartNotModelled"),
    ] {
        t["mcu"] = mcu.into();
        let path = d.join(format!("{mcu}.json"));
        fs::write(&path, serde_json::to_vec(&t).unwrap()).unwrap();
        let (code, line) = run(&d, &Elf::default(), None, path.to_str().unwrap(), ALLOW);
        assert_eq!(code, 2, "{mcu}: {line}");
        assert!(
            line.contains(&format!(r#""kind":"{kind}""#)),
            "{mcu}: {line}"
        );
    }
}

/// `AET-WO-4410` (6), `1218` F4: every refusal the topology alone decides is
/// reported before the ELF is read, so an unreadable or missing ELF beside it
/// never hides it: `validate`'s own (`PinDeviceUndeclared`, a chip select
/// at `low`), the part (`PartMismatch` in `1218`, `PartNotModelled` since
/// `AET-WO-5105` Q4) and `SwdPinNamed` (`4410` (3)).
#[test]
fn a_topology_refusal_is_reported_beside_an_unreadable_elf() {
    let d = dir("order");
    let base: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(TOPOLOGY).unwrap()).unwrap();
    let truncated = d.join("truncated.elf");
    fs::write(&truncated, b"not an elf").unwrap();
    let missing = d.join("missing.elf");
    type Edit = fn(&mut serde_json::Value);
    let cases: [(&str, Edit, &str); 3] = [
        (
            "part",
            |t| t["mcu"] = "STM32H743ZITx".into(),
            "PartNotModelled",
        ),
        (
            "low",
            |t| t["gpio"]["FLASH_CS"]["initial"] = "low".into(),
            "PinDeviceUndeclared",
        ),
        (
            "swd",
            |t| t["gpio"]["FLASH_CS"]["pin"] = "PA13".into(),
            "SwdPinNamed",
        ),
    ];
    for (name, edit, kind) in cases {
        let mut t = base.clone();
        edit(&mut t);
        let path = d.join(format!("{name}.json"));
        fs::write(&path, serde_json::to_vec(&t).unwrap()).unwrap();
        for elf in [&truncated, &missing] {
            let out = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
                .args(["check", "pinout", "--topology"])
                .arg(&path)
                .arg("--elf")
                .arg(elf)
                .arg("--hwdef-h")
                .arg(&missing)
                .output()
                .unwrap();
            let line = String::from_utf8(out.stdout).unwrap();
            assert_eq!(out.status.code(), Some(2), "{name}: {line}");
            assert!(
                line.contains(&format!(r#""kind":"{kind}""#)),
                "{name}: {line}"
            );
        }
    }
}

/// `AET-WO-4412` (ruled 2026-11-26T17:35Z): `check pinout` admits the one
/// ROMFS `defaults.parm` that `generate hwdef` writes for the topology, byte
/// for byte, and refuses any other by `ParamDefaultsOverride`. On
/// `serial-dshot-9600`, a DShot board CI builds: its own file is not refused
/// (the run goes on to judge the synthetic ELF's pins), and the same file
/// with `MOT_PWM_TYPE` changed is.
#[test]
fn check_pinout_admits_only_the_defaults_parm_generate_hwdef_writes() {
    let d = dir("defaults");
    let aethelgard = |args: &[&std::ffi::OsStr]| {
        let out = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stdout)
        );
        out.stdout
    };
    let spec = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/serial-dshot-9600.json");
    let topology = d.join("topology.json");
    fs::write(
        &topology,
        aethelgard(&["solve".as_ref(), "--file".as_ref(), spec.as_os_str()]),
    )
    .unwrap();
    let hwdef = d.join("board.hwdef.dat");
    aethelgard(&[
        "generate".as_ref(),
        "hwdef".as_ref(),
        "--topology".as_ref(),
        topology.as_os_str(),
        "--out".as_ref(),
        hwdef.as_os_str(),
    ]);
    let own = fs::read_to_string(d.join("board.defaults.parm")).unwrap();
    assert!(own.contains("\nMOT_PWM_TYPE 6\n"), "{own}");
    let embedding = |text: &str| Elf {
        functions: vec![
            common::RELOAD_DEFAULTS_FILE.to_owned(),
            String::from_utf8(aethelgard_pincheck::elf::LOAD_DEFAULTS_FILE.to_vec()).unwrap(),
        ],
        romfs: Some(vec![
            common::RomfsFile {
                compressed: text.len() as u32 + 5,
                decompressed: text.len() as u32,
                contents: common::stored_deflate(text.as_bytes()),
                ..common::ROMFS_DEFAULTS
            },
            common::ROMFS_HWDEF,
        ]),
        ..Elf::default()
    };
    let topology = topology.to_str().unwrap();
    // Admitted, the run reaches the pin judgement: a pinout verdict (exit 1,
    // the synthetic ELF's pins are not this board's), never the refusal (3)
    // (`AET-WO-4412` review, 23:39Z (6)).
    let (code, line) = run(&d, &embedding(&own), None, topology, ALLOW);
    assert_eq!(code, 1, "{line}");
    assert!(
        line.starts_with(r#"{"check":"pinout""#) && line.contains(r#""configured":["#),
        "{line}"
    );
    assert!(!line.contains("ParamDefaultsOverride"), "{line}");
    let (code, line) = run(
        &d,
        &embedding(&own.replace("MOT_PWM_TYPE 6", "MOT_PWM_TYPE 5")),
        None,
        topology,
        ALLOW,
    );
    assert_eq!(code, 3, "{line}");
    assert!(
        line.contains(r#""kind":"ParamDefaultsOverride""#)
            && line.contains("`MOT_PWM_TYPE 5`, the topology's `MOT_PWM_TYPE 6`"),
        "{line}"
    );
    // `AET-WO-1802` (ruled 2026-11-26T20:16Z): a file another engine
    // version wrote is refused naming both versions, at the same length
    // (0.2.0 to 0.3.0) and at another (0.3.0 to 0.4.0-dev), and says
    // whether anything else differs once the versions agree.
    let ours = env!("CARGO_PKG_VERSION");
    let mark = |v: &str| format!(", generated by aethelgard-hwdef {v} ");
    assert!(own.lines().next().unwrap().contains(&mark(ours)), "{own}");
    let same_length = ours.replace(|c: char| c.is_ascii_digit(), "9");
    let longer = format!("{ours}-old");
    for (held, edit) in [
        (same_length.as_str(), None),
        (longer.as_str(), None),
        (
            same_length.as_str(),
            Some(("MOT_PWM_TYPE 6", "MOT_PWM_TYPE 5")),
        ),
    ] {
        let mut text = own.replacen(&mark(ours), &mark(held), 1);
        if let Some((from, to)) = edit {
            text = text.replace(from, to);
        }
        let (code, line) = run(&d, &embedding(&text), None, topology, ALLOW);
        assert_eq!(code, 3, "{line}");
        let named = format!(
            "its defaults were written by aethelgard {held}, this engine is {ours}: regenerate the hwdef with this engine and rebuild the firmware"
        );
        let rest = match edit {
            None => "(nothing else differs)".to_owned(),
            Some(_) => "the topology's `MOT_PWM_TYPE 6`)".to_owned(),
        };
        assert!(
            line.contains(r#""kind":"ParamDefaultsOverride""#)
                && line.contains(&named)
                && line.contains(&rest),
            "{line}"
        );
    }
}
