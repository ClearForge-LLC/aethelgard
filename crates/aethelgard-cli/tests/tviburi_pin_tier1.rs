//! `AET-WO-4417b`: the Tviburi pin has one value. `aethelgard-twin`'s
//! release and ledger hashes are `container/TVIBURI`'s (which
//! `tools-image.yml` hands to `check-tviburi.sh`), and the tools image's
//! Dockerfile fetches that file's tarball, which ships the restate files
//! (`AET-WO-4420`: v0.3.0), and lays them into `model/`.

use std::path::Path;

fn repo(path: &str) -> String {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path),
    )
    .unwrap()
}

#[test]
fn the_twin_container_tviburi_and_the_dockerfile_name_one_release() {
    use aethelgard_twin::tviburi::{LEDGER_SHA256, RELEASE_SHA256};
    let pins = repo("container/TVIBURI");
    let value = |key: &str| {
        let found: Vec<&str> = pins
            .lines()
            .filter_map(|l| l.strip_prefix(&format!("{key} ")))
            .collect();
        assert_eq!(found.len(), 1, "container/TVIBURI's {key}");
        found[0].to_owned()
    };
    assert_eq!(value("release"), RELEASE_SHA256);
    assert_eq!(value("ledger"), LEDGER_SHA256);
    assert_eq!(
        value("commit").len(),
        40,
        "container/TVIBURI's commit, whole"
    );
    let tarball = value("tarball");
    let docker = repo("container/Dockerfile");
    let tarball = tarball.strip_prefix("sha256:").unwrap();
    assert!(docker.contains(&format!(
        "echo \"{tarball}  /opt/renode/tviburi/tviburi-release.tar\" | sha256sum -c -"
    )));
    assert!(docker.contains(
        "https://github.com/ClearForge-LLC/tviburi/releases/download/v0.3.0/tviburi-release.tar"
    ));
    // The restate files are the tarball's, moved into `model/` where the
    // CLI reads them; nothing else is fetched from Tviburi.
    assert!(docker.contains(
        " && mv /opt/renode/tviburi/stm32h7-*-restate.repl /opt/renode/tviburi/model/ \\"
    ));
    assert_eq!(
        docker.matches("ClearForge-LLC/tviburi/").count(),
        1,
        "the tarball, nothing else from Tviburi"
    );
}
