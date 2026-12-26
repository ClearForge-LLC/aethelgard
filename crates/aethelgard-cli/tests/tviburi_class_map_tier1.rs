//! `AET-WO-4417c`: the class map (`aethelgard_twin::guard`) on the
//! platforms Sentinel-02's runs take, against Tviburi v0.3.0's own
//! `MANIFEST` and restate files (`tests/fixtures/tviburi-0.3.0/`, each held
//! to the pinned release hash here; `AET-WO-4420`).
//!
//! - Every guard of the `MANIFEST` is declared: less an undeclared `spi2`
//!   on a board with one SPI, and less a subset where one is asked for.
//! - Nothing of ours is left on a cancelled entry: `retype.rs`'s rule,
//!   extended to every line we write. The `as "<stock name>"` trap is
//!   planted, an untyped `rcc:` update and a `-> dmamux1@N` route, and named.
//! - Every property is on its guard (C1, C2, C3, C5, C6). An undeclared one
//!   is refused, as is a name both the platform and Tviburi restate.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use aethelgard_twin::TwinError;
use aethelgard_twin::guard::{self, Board, ClassMap, Guarded};
use sha2::{Digest, Sha256};

fn release() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/tviburi-0.3.0")
}

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The fixture's MANIFEST and restate files, each held to its pin.
fn class_map() -> (String, Vec<(String, String)>) {
    let manifest = std::fs::read_to_string(release().join("MANIFEST")).unwrap();
    assert_eq!(
        format!("sha256:{}", sha(manifest.as_bytes())),
        aethelgard_twin::tviburi::RELEASE_SHA256
    );
    let mut restates = Vec::new();
    for e in std::fs::read_dir(release().join("model")).unwrap() {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_str().unwrap().to_owned();
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(
            manifest.contains(&format!("\nfile {} {name}\n", sha(text.as_bytes()))),
            "{name}"
        );
        restates.push((name, text));
    }
    assert_eq!(restates.len(), 10);
    (manifest, restates)
}

fn solved(spec: &Path) -> aethelgard_ir::SolvedTopology {
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(spec).unwrap()).unwrap();
    let s: aethelgard_ir::Specification = serde_json::from_value(v).unwrap();
    let table = aethelgard_svd_hal::pin_table(&s.mcu.part).unwrap();
    aethelgard_ir::solve(&s, &table, &"0".repeat(64)).unwrap()
}

fn board(levels: &[(&str, &str)]) -> Board {
    Board {
        revision: "V".into(),
        levels: levels
            .iter()
            .map(|(n, v)| ((*n).into(), (*v).into()))
            .collect(),
    }
}

fn guarded(
    platform: &str,
    t: &aethelgard_ir::SolvedTopology,
    b: &Board,
    skip: &[&str],
) -> Result<Guarded, TwinError> {
    let (manifest, restates) = class_map();
    let skip: BTreeSet<&str> = skip.iter().copied().collect();
    guard::guard(
        platform,
        t,
        &ClassMap {
            manifest: &manifest,
            restates: &restates,
        },
        b,
        &skip,
    )
}

/// The block `var:` declares or updates, every one of them, joined.
fn blocks(text: &str, var: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for l in text.lines() {
        if l == format!("{var}:") || l.starts_with(&format!("{var}: ")) {
            inside = true;
            continue;
        }
        if inside && l.starts_with(' ') {
            out.push_str(l);
            out.push('\n');
        } else {
            inside = false;
        }
    }
    out
}

fn sentinel_02_s_common(g: &Guarded, spi2: bool) {
    assert_eq!(
        guard::left_on_cancelled(&g.text, &g.own),
        Vec::<String>::new()
    );
    assert_eq!(
        g.guarded.len(),
        if spi2 { 34 } else { 33 },
        "{:?}",
        g.guarded
    );
    assert_eq!(g.guarded["spi1"], "Tviburi.GuardedSTM32H7_SPI");
    assert_eq!(g.guarded.contains_key("spi2"), spi2);
    for x in 'A'..='K' {
        assert!(
            blocks(&g.text, &format!("tviburiGpio{x}")).contains("    package: \"LQFP144\"\n"),
            "{x}"
        );
    }
    for var in ["tviburiPwr", "tviburiAdc12", "tviburiAdc3"] {
        assert!(
            blocks(&g.text, var).contains("    revision: \"V\"\n"),
            "{var}"
        );
    }
    assert_eq!(
        g.text.matches("    mode: \"enforcing\"\n").count(),
        g.guarded.len()
    );
    // B8: our PWR script is gone, and the guard answers.
    assert!(
        !g.text.contains("\npwr:\n")
            && !g.text.contains("PythonPeripheral")
            && !g.text.contains("'''")
    );
    assert!(!blocks(&g.text, "tviburiPwr").contains("script"));
    // B7: no route is left on the stock DMAMUX1.
    assert!(!g.own.contains("-> dmamux1@") && g.own.contains("-> tviburiDmamux1@"));
}

#[test]
fn sentinel_02_s_generated_platforms_take_the_class_map_whole() {
    for (spec, hse) in [
        ("sentinel-02-bench.json", None),
        ("sentinel-02-bench-hse8.json", Some(8_000_000)),
    ] {
        let t = solved(&common::example(spec));
        let platform =
            aethelgard_twin::platform::emit(&aethelgard_cli::generate::generated(&t)).unwrap();
        let g = guarded(&platform, &t, &board(&[]), &[]).unwrap();
        sentinel_02_s_common(&g, false);
        let rcc = blocks(&g.text, "tviburiRcc");
        assert_eq!(
            rcc.contains("    hseFrequency: 8000000\n"),
            hse.is_some(),
            "{spec}"
        );
        assert!(
            !g.text.contains("\nrcc:\n"),
            "{spec}: an untyped rcc update is left"
        );
        // C6: the option bytes our flash block wrote, on the guard.
        assert!(platform.contains("WriteDoubleWord 0x20 0x0406AAF0"));
        assert!(
            blocks(&g.text, "tviburiFlash").contains("    optionBytes: 0x0406AAF0\n"),
            "{spec}"
        );
        assert!(!g.text.contains("\nflashController:\n"), "{spec}");
        // B5: the sensors' parent is the guard.
        assert!(
            g.own.contains("@ tviburiI2c1 ") && !g.own.contains("@ i2c1 "),
            "{spec}"
        );
        // `AET-WO-4420`: the restate files in the `MANIFEST`'s `file`
        // lines' order, the order a platform loads them (core first).
        let (manifest, _) = class_map();
        let at: Vec<usize> = aethelgard_twin::tviburi::restates(&manifest)
            .iter()
            .map(|(f, _)| {
                let stem = f.strip_suffix(".repl").unwrap();
                g.text
                    .find(&format!("// GENERATED by model/{stem}.awk"))
                    .unwrap_or_else(|| panic!("{spec}: {f} is not composed"))
            })
            .collect();
        assert_eq!(at.len(), 10, "{spec}");
        assert!(at.windows(2).all(|w| w[0] < w[1]), "{spec}: {at:?}");
        // B1: our registrations are on the RCC guard.
        assert!(
            !g.own.contains(" rcc RegistrationPeripheralAlias"),
            "{spec}"
        );
    }
}

/// `AET-WO-4420` Q13 (ruled 2026-12-24T15:37Z): on v0.3.0 the DMAMUX guard,
/// a core file, routes to the stock DMAs itself, so a platform that declares
/// no DMA model of its own composes with the DMA unit left out (refused
/// under v0.1.0), the stock DMAs unguarded and the core's routes on them.
#[test]
fn a_platform_with_no_dma_model_of_its_own_composes_without_the_dma_unit() {
    let t = solved(&common::example("sentinel-02-bench.json"));
    let platform =
        aethelgard_twin::platform::emit(&aethelgard_cli::generate::generated(&t)).unwrap();
    assert!(!platform.contains("\ndma1: @none") && !platform.contains("DMA.AethelgardSTM32DMA"));
    let g = guarded(&platform, &t, &board(&[]), &["dma"]).unwrap();
    assert!(!g.guarded.contains_key("dma1") && !g.guarded.contains_key("dma2"));
    assert!(g.guarded.contains_key("dmamux1"), "{:?}", g.guarded);
    assert!(!g.text.contains("tviburiDma1") && !g.text.contains("tviburiDma2"));
    let dmamux = blocks(&g.text, "tviburiDmamux1");
    assert!(
        dmamux.contains("    [0-7] -> dma1@[0-7]\n")
            && dmamux.contains("    [8-15] -> dma2@[0-7]\n"),
        "{dmamux}"
    );
    assert_eq!(
        guard::left_on_cancelled(&g.text, &g.own),
        Vec::<String>::new()
    );
}

#[test]
fn sentinel_02_own_s_foreign_platform_takes_it_whole() {
    let t =
        solved(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sentinel-02-own.json"));
    let platform = aethelgard_twin::platform::emit(&t).unwrap();
    let g = guarded(&platform, &t, &board(&[]), &[]).unwrap();
    sentinel_02_s_common(&g, true);
    // Its USART blocks (frequency and receive request) moved onto the guards.
    let u1 = blocks(&g.text, "tviburiUsart1");
    assert!(
        u1.contains("    frequency: ")
            && u1.contains("    ReceiveDmaRequest -> tviburiDmamux1@41\n"),
        "{u1}"
    );
}

/// Sentinel-03, the DShot board standing in for Sentinel-02's shape: whole,
/// both the platform (`retype.rs`) and Tviburi restate TIM1 and DMA1/2, which
/// is refused. As (a′) (ruled Q1), TIM1/TIM8, DMA1/2 and USART1–8 stay
/// unrestated and the rest are guarded, with the battery at the ruled level.
#[test]
fn sentinel_03_s_dshot_platform_takes_the_subset_and_is_refused_whole() {
    let t = solved(&common::example("sentinel-03.json"));
    let platform = aethelgard_twin::platform::emit(&t).unwrap();
    let level = guard::full_charge_level(100_000, 10_000, 4, 4350);
    assert_eq!(level, "1.581818");
    let b = board(&[("VBAT_SENSE", &level)]);
    match guarded(&platform, &t, &b, &[]) {
        Err(TwinError::TviburiClassMap { what }) => assert!(
            what.contains("is restated by the platform itself and by Tviburi"),
            "{what}"
        ),
        other => panic!("{other:?}"),
    }
    let g = guarded(&platform, &t, &b, &["timer", "dma", "usart"]).unwrap();
    assert_eq!(
        guard::left_on_cancelled(&g.text, &g.own),
        Vec::<String>::new()
    );
    let unguarded = [
        "timer1", "timer8", "dma1", "dma2", "usart1", "usart2", "usart3", "uart4", "uart5",
        "usart6", "uart7", "uart8",
    ];
    assert_eq!(g.guarded.len(), 34 - unguarded.len(), "{:?}", g.guarded);
    assert!(unguarded.iter().all(|u| !g.guarded.contains_key(*u)));
    assert!(blocks(&g.text, "tviburiAdc12").contains("    levels: \"10:1.581818\"\n"));
    assert!(blocks(&g.text, "tviburiRcc").contains("    hseFrequency: 16000000\n"));
    // Rule 1: the RCC restatement does not re-register what the platform
    // restated; rule 2: the GPIO file's TIM1 routes go to our own model, and
    // its TIM8 routes to the stock entry.
    assert!(!g.text.contains("\ntimer1: @ {\n") && !g.text.contains("\ndma1: @ {\n"));
    assert!(
        !g.text.contains("tviburiTimer")
            && !g.text.contains("tviburiDma1")
            && g.text.contains("\naethelgardTimer1:\n")
    );
    assert!(blocks(&g.text, "aethelgardDma1").contains("    dmamux: tviburiDmamux1\n"));
    // B1: our routes follow the guard's declaration, whose own routes would
    // replace them (DShot's TIM1 input on PA8, measured in `spike/4417`).
    let declared = g
        .text
        .find("\ntviburiGpioA: Tviburi.GuardedSTM32_GPIOPort @")
        .unwrap();
    let ours = g
        .text
        .find("\ntviburiGpioA:\n    7 -> aethelgardTimer1@00")
        .unwrap();
    assert!(declared < ours);
    // C3: the battery's level undeclared is refused, never a default.
    match guarded(&platform, &t, &board(&[]), &["timer", "dma", "usart"]) {
        Err(TwinError::TviburiPropertyUndeclared { what }) => {
            assert!(what.contains("`VBAT_SENSE`"), "{what}")
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_as_stock_name_trap_and_an_undeclared_property_are_named() {
    let t = solved(&common::example("sentinel-02-bench-hse8.json"));
    let platform =
        aethelgard_twin::platform::emit(&aethelgard_cli::generate::generated(&t)).unwrap();
    let g = guarded(&platform, &t, &board(&[]), &[]).unwrap();
    // Each planted, and the one line of it that names a cancelled entry.
    for (planted, named) in [
        ("rcc:\n    hseFrequency: 8000000", "rcc:"),
        (
            "tviburiTimer1:\n    UpdateDmaRequest -> dmamux1@15",
            "    UpdateDmaRequest -> dmamux1@15",
        ),
        (
            "u9: Sensors.BMP581 @ i2c1 0x47",
            "u9: Sensors.BMP581 @ i2c1 0x47",
        ),
        ("tviburiDma1:\n    dmamux: dmamux1", "    dmamux: dmamux1"),
    ] {
        let own = format!("{}{planted}\n", g.own);
        let text = format!("{}{planted}\n", g.text);
        assert_eq!(guard::left_on_cancelled(&text, &own), [named], "{planted}");
    }
    match guarded(
        &platform,
        &t,
        &Board {
            revision: "X".into(),
            levels: BTreeMap::new(),
        },
        &[],
    ) {
        Err(TwinError::TviburiPropertyUndeclared { what }) => {
            assert!(what.contains("(C2)"), "{what}")
        }
        other => panic!("{other:?}"),
    }
    let mut other = t.clone();
    other.mcu = "STM32H743ZITx".into();
    match guarded(&platform, &other, &board(&[]), &[]) {
        Err(TwinError::TviburiPropertyUndeclared { what }) => {
            assert!(what.contains("(C5)"), "{what}")
        }
        other => panic!("{other:?}"),
    }
    // C1: a board with an HSE whose platform lost its rcc block.
    let lost = platform.replace("rcc:\n    hseFrequency: 8000000\n", "");
    match guarded(&lost, &t, &board(&[]), &[]) {
        Err(TwinError::TviburiPropertyUndeclared { what }) => {
            assert!(what.contains("(C1)"), "{what}")
        }
        other => panic!("{other:?}"),
    }
    // A release whose files declare other than its MANIFEST's guards: the
    // I2C file cut short at its first cancel, so none of its guards is declared.
    // Refused by the file, each declaring one class (`AET-WO-4420` Amendment 1).
    let (manifest, mut restates) = class_map();
    let i2c = restates
        .iter_mut()
        .find(|(n, _)| n == "stm32h7-i2c-restate.repl")
        .unwrap();
    let cut = i2c.1.find("\ni2c3: @none").unwrap();
    i2c.1.truncate(cut + 1);
    let map = ClassMap {
        manifest: &manifest,
        restates: &restates,
    };
    match guard::guard(&platform, &t, &map, &board(&[]), &BTreeSet::new()) {
        Err(TwinError::TviburiClassMap { what }) => {
            assert_eq!(what, "the `i2c` file declares 0 guard classes, not one")
        }
        other => panic!("{other:?}"),
    }
    // A restate file declaring a second guard class, and a class two files declare: refused by name.
    let (manifest, mut restates) = class_map();
    restates
        .iter_mut()
        .find(|(n, _)| n == "stm32h7-i2c-restate.repl")
        .unwrap()
        .1
        .push_str("\ntviburiExtra: Tviburi.GuardedOther @ sysbus 0x40000000\n    as \"extra\"\n");
    let map = ClassMap {
        manifest: &manifest,
        restates: &restates,
    };
    match guard::guard(&platform, &t, &map, &board(&[]), &BTreeSet::new()) {
        Err(TwinError::TviburiClassMap { what }) => {
            assert_eq!(what, "the `i2c` file declares 2 guard classes, not one")
        }
        other => panic!("{other:?}"),
    }
    let (manifest, mut restates) = class_map();
    let pwr = restates
        .iter_mut()
        .find(|(n, _)| n == "stm32h7-pwr-restate.repl")
        .unwrap();
    pwr.1 = pwr
        .1
        .replace("Tviburi.GuardedSTM32H7_PWR", "Tviburi.GuardedSTM32F7_I2C");
    let map = ClassMap {
        manifest: &manifest,
        restates: &restates,
    };
    match guard::guard(&platform, &t, &map, &board(&[]), &BTreeSet::new()) {
        Err(TwinError::TviburiClassMap { what }) => {
            assert_eq!(what, "`Tviburi.GuardedSTM32F7_I2C` is declared twice")
        }
        other => panic!("{other:?}"),
    }
    // A MANIFEST naming an H7 guard no file declares: refused. The same line on another family's stock file is not
    // the H7's (`AET-WO-4420` Amendment 1, accepted 2026-12-26T08:30Z), and the run is the pinned release's.
    let (manifest, restates) = class_map();
    let with = |stock: &str| format!("{manifest}restate Timers.STM32_Timer timer99 {stock}\n");
    let (h7, f4) = (
        with("platforms/cpus/stm32h7.repl"),
        with("platforms/cpus/stm32f4.repl"),
    );
    let run = |m: &str| {
        let map = ClassMap {
            manifest: m,
            restates: &restates,
        };
        guard::guard(&platform, &t, &map, &board(&[]), &BTreeSet::new())
    };
    match run(&h7) {
        Err(TwinError::TviburiClassMap { what }) => {
            assert!(what.contains("are not the MANIFEST's"), "{what}")
        }
        other => panic!("{other:?}"),
    }
    let pinned = run(&manifest).unwrap();
    let other = run(&f4).unwrap();
    assert_eq!((other.text, other.guarded), (pinned.text, pinned.guarded));
}
