// AET-WO-4425: the probe used to find the enumeration test's plants, kept as a record.
// It lived in crates/aethelgard-cli/tests/enumeration/mod.rs as an #[ignore]d test;
// ci/shard.sh:333 refuses any ignored test, so it moved here, uncompiled, as spike/2309's
// and spike/4416's probes are. To use it, paste it back into that module and run
// AET_4425_PROBE='<plant line>' cargo test -p aethelgard-cli --test validate_cli enumeration::probe.

/// `AET_4425_PROBE='<plant line>'`: a candidate plant's in-process refusal and
/// both commands' answers, for finding a plant. Not a test of anything.
#[test]
fn probe() {
    let row: Value = serde_json::from_str(&std::env::var("AET_4425_PROBE").unwrap()).unwrap();
    let b = bytes(&row).unwrap();
    let spec: Result<Specification, _> = serde_json::from_slice(&b);
    match spec {
        Ok(s) => match s.validate() {
            Err(e) => println!("PROBE in-process {:?} kind {}", ir::key(&e), e.kind()),
            Ok(()) => println!("PROBE in-process Ok"),
        },
        Err(e) => println!("PROBE parse error {e}"),
    }
    let dir = std::env::temp_dir().join(format!("aet-4425-probe-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("plant.json");
    std::fs::write(&p, &b).unwrap();
    for cmd in [["validate", "--file"], ["verify", "--spec"]] {
        let (code, v) = aethelgard(&[cmd[0], cmd[1], p.to_str().unwrap()]);
        println!("PROBE {} {code:?} {}", cmd[0], v["error"]);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

