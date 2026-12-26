//! AET-WO-5105 step 0 THROWAWAY: the three plants at each library entry, on an unpatched tree. Copied to
//! crates/aethelgard-cli/tests/zz_5105_probe.rs only while it runs (`spike/5105/lib-probe.sh`), never committed there.
//! Each plant is a held specification with only `mcu.part` changed. A gate that takes a pin table gets the H7's table
//! relabelled to the plant part: synthetic, no chip fact (5104 did the same). Prints one line per (base, plant, gate):
//! `ok` or the refusal's Debug, cut to one line.

use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn line<T, E: std::fmt::Debug>(r: &Result<T, E>) -> String {
    match r {
        Ok(_) => "ok".into(),
        Err(e) => {
            let s = format!("{e:?}").replace('\n', " ");
            s.chars().take(160).collect()
        }
    }
}

#[test]
fn zz_5105_library_gates() {
    for base in ["examples/sentinel-01-minimal.json", "examples/sentinel-02-bench.json"] {
        for part in ["STM32H753ZITx", "STM32F405RGTx", "RP2350A", "NOPE123"] {
            let mut spec: aethelgard_ir::Specification =
                serde_json::from_slice(&fs::read(root().join(base)).unwrap()).unwrap();
            spec.mcu.part = part.into();
            let mut table = aethelgard_svd_hal::pin_table("STM32H753ZITx").unwrap();
            table.part = part.into();
            let tag = format!("{base} {part}");
            println!("PROBE {tag} | Specification::validate | {}", line(&spec.validate()));
            let solved = aethelgard_ir::solve(&spec, &table, &"0".repeat(64));
            println!("PROBE {tag} | ir::solve (relabelled table) | {}", line(&solved));
            println!("PROBE {tag} | svd_hal::pin_table(part) | {}", line(&aethelgard_svd_hal::pin_table(part)));
            let Ok(t) = solved else { continue };
            println!("PROBE {tag} | solved mcu, clock | {} {:?}", t.mcu, serde_json::to_value(&t).unwrap().get("clock").map(|c| c.to_string().chars().take(100).collect::<String>()));
            println!("PROBE {tag} | eda::schematic::emit | {}", line(&aethelgard_eda::schematic::emit(&spec, &t, &table)));
            println!("PROBE {tag} | cli::generate::board_tree | {}", line(&aethelgard_cli::generate::board_tree(&spec, &t, &table)));
            println!("PROBE {tag} | cli::generate::tree | {}", line(&aethelgard_cli::generate::tree(&spec, &t, &table)));
            println!("PROBE {tag} | svd_hal::board::generate | {}", line(&aethelgard_svd_hal::board::generate("probe", &t, &table)));
            println!("PROBE {tag} | hwdef::generate | {}", line(&aethelgard_hwdef::generate(&t)));
            println!("PROBE {tag} | twin::platform::emit | {}", line(&aethelgard_twin::platform::emit(&t)));
        }
    }
}
