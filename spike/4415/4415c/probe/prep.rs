//! AET-WO-4415c Q2 harness (never committed into a crate): the DRC gate's own
//! prepared directory for a board and a specification, as `check drc --spec`
//! writes it (`cli/src/kicad.rs` `prepare`): the strict-read board, the
//! project, the custom rules and the vendored libraries. Dropped into
//! `crates/aethelgard-cli/tests/` for the run, then removed.
use std::path::Path;

#[test]
fn prep() {
    let spec_path = std::env::var("AET_SPEC").unwrap();
    let board_path = std::env::var("AET_BOARD").unwrap();
    let out = std::env::var("AET_OUT").unwrap();
    let spec: aethelgard_ir::Specification =
        serde_json::from_slice(&std::fs::read(spec_path).unwrap()).unwrap();
    let stack = aethelgard_eda::stack::Stack::of(&spec).unwrap();
    let rules = aethelgard_eda::rules::Rules::from_stack(&stack);
    let text = std::fs::read_to_string(board_path).unwrap();
    let tree = aethelgard_eda::board::read(&text).unwrap();
    let board =
        aethelgard_eda::board::prepare_read(&tree, &text, aethelgard_eda::rules::SETUP).unwrap();
    let dir = Path::new(&out);
    std::fs::create_dir_all(dir.join("lib")).unwrap();
    std::fs::write(dir.join("input.kicad_pcb"), board).unwrap();
    std::fs::write(dir.join("input.kicad_pro"), rules.project("input")).unwrap();
    std::fs::write(dir.join("input.kicad_dru"), rules.custom_rules()).unwrap();
    for (path, bytes) in aethelgard_eda::library::files().unwrap() {
        let p = dir.join("lib").join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, bytes).unwrap();
    }
    // the tables name the library where the container runs each case
    let (sym, fp) = aethelgard_eda::library::tables(std::env::var("AET_LIB").unwrap().as_ref()).unwrap();
    std::fs::write(dir.join("sym-lib-table"), sym).unwrap();
    std::fs::write(dir.join("fp-lib-table"), fp).unwrap();
}
