//! `AET-WO-4417b`: the Tviburi pin has one value. `aethelgard-twin`'s
//! constants, `container/TVIBURI` (which `tools-image.yml` hands to
//! `check-tviburi.sh`), and the tools image's Dockerfile name the same
//! release, ledger, tarball and commit.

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
    use aethelgard_twin::tviburi::{COMMIT, LEDGER_SHA256, RELEASE_SHA256, TARBALL_SHA256};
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
    assert_eq!(value("tarball"), TARBALL_SHA256);
    assert_eq!(value("commit"), COMMIT);
    let docker = repo("container/Dockerfile");
    let tarball = TARBALL_SHA256.strip_prefix("sha256:").unwrap();
    assert!(docker.contains(&format!(
        "echo \"{tarball}  /opt/renode/tviburi/tviburi-release.tar\" | sha256sum -c -"
    )));
    assert!(docker.contains(
        "https://github.com/ClearForge-LLC/tviburi/releases/download/v0.1.0/tviburi-release.tar"
    ));
    // The ten restate files, each from the release commit and each checked.
    let restates: Vec<&str> = docker
        .lines()
        .filter_map(|l| {
            l.split(&format!("/ClearForge-LLC/tviburi/{COMMIT}/model/"))
                .nth(1)
        })
        .collect();
    assert_eq!(restates.len(), 10, "{restates:?}");
    for r in restates {
        let name = r.trim_end_matches(" \\");
        assert!(
            name.starts_with("stm32h7-") && name.ends_with("-restate.repl"),
            "{name}"
        );
        assert!(
            docker.contains(&format!(
                "  /opt/renode/tviburi/model/{name}\" | sha256sum -c -"
            )),
            "{name}"
        );
    }
    assert_eq!(
        docker.matches("ClearForge-LLC/tviburi/").count(),
        11,
        "the tarball and the ten restate files, nothing else from Tviburi"
    );
}
