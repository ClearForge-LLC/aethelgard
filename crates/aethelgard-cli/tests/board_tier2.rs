//! Gate clause 5 (`AET-WO-1400`), tier 2: `aethelgard prove` on the generated
//! reference board, inside the tools image. The harness was generated with
//! the crate from the specification side, and the regeneration test guards it
//! (`INV-07`). Three seeded generator bugs, each a one-line edit to a copy of
//! the crate, must each fail on the rule they break, and a seeded `assume`
//! that cuts every path must fail as `cover_unsatisfied`. Each call writes an `ANSWER 1400-C5`
//! line (`common::answer`). The proofs run one at a time: each peaks at about
//! 3.5 GB (measured on Furnace), and the `tools` runner has 15 GiB.

#![cfg(feature = "with-tools")]

mod common;
#[path = "common/ready.rs"]
mod ready;

use common::verify::{
    SPEC, aethelgard, board, build, copy_tree, gate_reads, generated, one, package_files, root,
    sha, write_files,
};

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::Instant;

use ready::READY;
use serde_json::Value;

/// The schedule's I2C1 part: the whole-schedule harness is proved in parts on
/// every board with two or more (`AET-WO-3303b` §1.2), and on the reference
/// I2C1's pins and its `write_byte` are this part's.
const HARNESS: &str = "proofs::every_valid_sequence_i2c1";
/// The cheapest harness that runs SPI1's whole bring-up (the reset clock,
/// GPIOA, the kernel selects, `enable_spi1`, `init`) through the image, so a
/// seed there fails it in seconds where the whole schedule harness took minutes
/// (`AET-WO-4230` Q-K, measured in the image: the missing clock enable fails in
/// 3 s here, 228 s there; since `AET-WO-3303b` the schedule's SPI1 part takes
/// about a minute).
const SPI_SETUP: &str = "proofs::spi1_transfer_refuses_too_many_frames";

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn prove(label: &str, crate_dir: &Path, harness: &str, code: i32) -> Value {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let start = Instant::now();
    let out = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
        .args([
            "prove",
            "--crate",
            crate_dir.to_str().unwrap(),
            "--harness",
            harness,
        ])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let line = format!(
        "ANSWER 1400-C5: {label}: exit={:?} wall_s={:.2} verdict={}",
        out.status.code(),
        start.elapsed().as_secs_f64(),
        stdout.trim()
    );
    common::answer(&line);
    assert_eq!(stdout.lines().count(), 1, "stdout: {stdout}");
    let v: Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(out.status.code(), Some(code), "{v}");
    assert_eq!(v["check"], "prove");
    assert_eq!(v["harness"], harness);
    assert_eq!(
        v["tool"]["version"],
        "Kani Rust Verifier 0.68.0 (cargo plugin)"
    );
    v
}

/// A copy of the board with `from` replaced by `to` in `src/board.rs`, once.
fn seeded(label: &str, from: &str, to: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("aet-1400-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    for file in [
        "Cargo.toml",
        "Cargo.lock",
        "src/lib.rs",
        "src/board.rs",
        "src/proofs.rs",
    ] {
        fs::copy(board().join(file), dir.join(file)).unwrap();
    }
    let lib = dir.join("src/board.rs");
    let text = fs::read_to_string(&lib).unwrap();
    assert_eq!(
        text.matches(from).count(),
        1,
        "seed site `{from}` is not unique"
    );
    fs::write(&lib, text.replacen(from, to, 1)).unwrap();
    dir
}

fn fails_on(label: &str, harness: &str, from: &str, to: &str, kind: &str, message: &str) {
    let dir = seeded(label, from, to);
    let v = prove(label, &dir, harness, 1);
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(v["verdict"], "fail");
    let messages: Vec<&str> = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .inspect(|f| assert_eq!(f["kind"], kind))
        .map(|f| f["message"].as_str().unwrap())
        .collect();
    assert!(messages.contains(&message), "{messages:?}");
}

/// Every part of the reference's schedule proves (`AET-WO-3303b` §1.2): the
/// board crate names exactly these schedule harnesses, and no whole one.
#[test]
fn the_generated_board_proves() {
    let proofs = fs::read_to_string(board().join("src/proofs.rs")).unwrap();
    let parts: Vec<&str> = proofs
        .lines()
        .filter_map(|l| l.strip_prefix("fn every_valid_sequence"))
        .map(|l| l.split('(').next().unwrap())
        .collect();
    assert_eq!(parts, ["_i2c1", "_spi1"]);
    for part in parts {
        let harness = format!("proofs::every_valid_sequence{part}");
        let v = prove(&format!("board{part}"), &board(), &harness, 0);
        assert_eq!(v["verdict"], "pass", "{harness}");
        assert_eq!(v["findings"], serde_json::json!([]), "{harness}");
    }
}

/// `AET-WO-4210` §2.2: the 1.8 V IMU and barometer fixture's board crate
/// (generated as the CLI generates it; KiCad cannot draw the stand-ins). Its
/// transfer proofs are bounded by the largest step of each bus's scripts
/// (the IMU's data read: one byte out, six in; the ICP-10111's 16-bit
/// commands), so every transfer the firmware makes is inside what Kani
/// proves bounded and ordered.
#[test]
fn the_imu_fixture_s_transfers_prove_within_its_scripts() {
    let spec_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/imu-baro-1v8.json");
    let bytes = fs::read(&spec_path).unwrap();
    let spec: aethelgard_ir::Specification = serde_json::from_slice(&bytes).unwrap();
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
    let solved = aethelgard_ir::solve(&spec, &table, &sha(&bytes)).unwrap();
    let answers = |part: &str| matches!(aethelgard_twin::model::model(part), Ok(Some(_)));
    let files =
        aethelgard_svd_hal::board::generate_with("imu-baro-board", &solved, &table, &answers)
            .unwrap();
    let dir = std::env::temp_dir().join(format!("aet-4210-prove-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    for (rel, text) in &files {
        let to = dir.join(rel);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::write(&to, text).unwrap();
    }
    let proofs = &files["src/proofs.rs"];
    assert!(
        proofs.contains("kani::assume(wl <= 2 && rl <= 6);"),
        "{proofs}"
    );
    assert!(
        proofs.contains("Spi1 made a data step's frames"),
        "{proofs}"
    );
    for harness in [
        "proofs::spi1_transfer_is_bounded_and_ordered",
        "proofs::i2c1_transfer_is_bounded_and_ordered",
    ] {
        let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        let start = Instant::now();
        let out = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
            .args([
                "prove",
                "--crate",
                dir.to_str().unwrap(),
                "--harness",
                harness,
            ])
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let stdout = String::from_utf8(out.stdout).unwrap();
        common::answer(&format!(
            "ANSWER 4210-PB10: {harness}: exit={:?} wall_s={:.2} verdict={}",
            out.status.code(),
            start.elapsed().as_secs_f64(),
            stdout.trim()
        ));
        let v: Value = serde_json::from_str(stdout.trim()).unwrap();
        assert_eq!(out.status.code(), Some(0), "{v}");
        assert_eq!(v["verdict"], "pass", "{v}");
    }
}

/// `AET-WO-4220` PB10: the Sentinel-02 fixture with the parts of our own.
/// The ICM-42688-P's data read (one byte out, six in) and the BMP581's
/// configuration (three out) bound their buses' transfer proofs, so every
/// transfer its firmware makes is inside what Kani proves.
#[test]
fn the_own_parts_fixture_s_transfers_prove_within_its_scripts() {
    let spec_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sentinel-02-own.json");
    let (solved, files) = generated(&spec_path, "own-parts-board");
    let dir = std::env::temp_dir().join(format!("aet-4220-prove-{}", std::process::id()));
    write_files(&dir, &files);
    let proofs = &files["src/proofs.rs"];
    let imu = solved.spi_devices["U5"].peripheral.to_ascii_lowercase();
    let harnesses: Vec<String> = proofs
        .lines()
        .filter_map(|l| l.trim().strip_prefix("fn "))
        .filter_map(|l| l.split_once('(').map(|(n, _)| n.to_owned()))
        .filter(|n| n.ends_with("_transfer_is_bounded_and_ordered"))
        .collect();
    assert!(
        harnesses.contains(&format!("{imu}_transfer_is_bounded_and_ordered")),
        "{harnesses:?}"
    );
    for harness in harnesses {
        let harness = format!("proofs::{harness}");
        let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        let start = Instant::now();
        let out = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
            .args([
                "prove",
                "--crate",
                dir.to_str().unwrap(),
                "--harness",
                &harness,
            ])
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let stdout = String::from_utf8(out.stdout).unwrap();
        common::answer(&format!(
            "ANSWER 4220-PB10: {harness}: exit={:?} wall_s={:.2} verdict={}",
            out.status.code(),
            start.elapsed().as_secs_f64(),
            stdout.trim()
        ));
        let v: Value = serde_json::from_str(stdout.trim()).unwrap();
        assert_eq!(out.status.code(), Some(0), "{v}");
        assert_eq!(v["verdict"], "pass", "{v}");
    }
}

#[test]
fn a_wrong_alternate_function_fails() {
    fails_on(
        "seed-wrong-af",
        HARNESS,
        "(v & !0x0f000000) | 0x04000000",
        "(v & !0x0f000000) | 0x05000000",
        "proof_failed",
        "GpioB word 8: a solved pin's field is not what the specification fixes",
    );
}

#[test]
fn a_missing_clock_enable_fails() {
    fails_on(
        "seed-no-clock",
        SPI_SETUP,
        "r.modify(TOKEN, Block::Rcc, 0x0f0, |v| v | 0x00001000);",
        "",
        "proof_failed",
        "Spi1 accessed before RCC_APB2ENR bit 12 is set",
    );
}

#[test]
fn a_write_past_the_block_fails() {
    fails_on(
        "seed-past-block",
        HARNESS,
        // `write_byte`'s write, named by its signature: `transfer` (AET-WO-2202)
        // also writes TXDR with the same expression.
        "r: &mut R, byte: u8) {\n        r.write(TOKEN, Block::I2c1, 0x28, u32::from(byte));",
        "r: &mut R, byte: u8) {\n        r.write(TOKEN, Block::I2c1, 0x2c, u32::from(byte));",
        "proof_failed",
        "register access past the end of its block",
    );
}

/// Adversarial E1: an `assume` that cuts every path in SPI1's start makes
/// every assertion hold and Kani exit 0; only the harness's covers show it.
#[test]
fn a_vacuous_harness_fails() {
    let dir = seeded(
        "seed-vacuous",
        "r.write(TOKEN, Block::Spi1, 0x0c, 0x84400000);",
        "#[cfg(kani)]\n        kani::assume(false);\n        r.write(TOKEN, Block::Spi1, 0x0c, 0x84400000);",
    );
    let v = prove("seed-vacuous", &dir, SPI_SETUP, 1);
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(v["verdict"], "fail");
    assert_eq!(v["tool"]["exit_code"], 0, "{v}");
    assert_eq!(v["findings"][0]["kind"], "cover_unsatisfied", "{v}");
}

// ---------------------------------------------------------------------------
// `AET-WO-3301`: `build`, `prove --spec` and `verify`, with the real tools.

/// `AET-WO-1606`: `build` names the rustc cargo ran, as cargo recorded it,
/// beside cargo's own version. The pinned toolchain's release and commit on a
/// build that passes; under a caller's `RUSTUP_TOOLCHAIN`, the other
/// toolchain's (the image's Kani nightly, which cannot build the target, so
/// the build fails and still names it).
#[test]
fn build_names_the_rustc_cargo_ran() {
    let base = std::env::temp_dir().join(format!("aet-1606-rustc-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    copy_tree(&board(), &base.join("board"));
    let vv = |toolchain: &str| {
        let out = Command::new("rustc")
            .arg("-vV")
            .env("RUSTUP_TOOLCHAIN", toolchain)
            .output()
            .unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        let field = |k: &str| {
            text.lines()
                .find_map(|l| l.strip_prefix(k))
                .unwrap()
                .to_owned()
        };
        (field("release: "), field("commit-hash: "))
    };
    let pinned = fs::read_to_string(root().join("rust-toolchain.toml")).unwrap();
    let channel = pinned
        .lines()
        .find_map(|l| l.strip_prefix("channel = "))
        .unwrap()
        .trim_matches('"');
    let (v, _) = build(&base.join("board"), &base.join("a.elf"));
    let (release, commit) = vv(channel);
    assert_eq!(v["tool"]["rustc"]["release"], channel, "{v}");
    assert_eq!(v["tool"]["rustc"]["release"], release, "{v}");
    assert_eq!(v["tool"]["rustc"]["commit_hash"], commit, "{v}");
    assert!(
        v["tool"]["version"].as_str().unwrap().starts_with("cargo "),
        "{v}"
    );

    let home = PathBuf::from(std::env::var_os("RUSTUP_HOME").expect("RUSTUP_HOME"));
    let nightly: Vec<String> = fs::read_dir(home.join("toolchains"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.starts_with("nightly-"))
        .collect();
    let [nightly] = nightly.as_slice() else {
        panic!("the image has one nightly toolchain, Kani's: {nightly:?}");
    };
    let elf = base.join("b.elf");
    let out = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
        .args(["build", "--crate"])
        .arg(base.join("board"))
        .arg("--out")
        .arg(&elf)
        .env("RUSTUP_TOOLCHAIN", nightly)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let v = one(&String::from_utf8(out.stdout).unwrap());
    assert_eq!(out.status.code(), Some(1), "{v}");
    assert_eq!(v["findings"][0]["kind"], "build_failed", "{v}");
    let (release, commit) = vv(nightly);
    assert_ne!(release, channel);
    assert_eq!(v["tool"]["rustc"]["release"], release, "{v}");
    assert_eq!(v["tool"]["rustc"]["commit_hash"], commit, "{v}");
    assert!(!elf.exists());
    fs::remove_dir_all(&base).unwrap();
}

/// `AET-WO-3200` F11, closed: the same crate built at two paths of different
/// lengths gives one sha256, and the verdict names it. Then what `build`
/// refuses, end to end.
#[test]
fn build_gives_one_sha256_at_two_paths() {
    let base = std::env::temp_dir().join(format!("aet-3301-paths-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let (a, b) = (
        base.join("a"),
        base.join("a-much-longer-name/and/deeper/board"),
    );
    copy_tree(&board(), &a);
    copy_tree(&board(), &b);
    let (va, ea) = build(&a, &base.join("a.elf"));
    let (vb, eb) = build(&b, &base.join("b.elf"));

    // End to end, what `build` refuses (adversarial B5, B7): a build script,
    // a source read from outside the crate, each exit 3 with no ELF; and a
    // cargo configuration other than the generated one, exit 3 before cargo
    // runs (`AET-WO-1603` §1.2), never a design fail.
    let refused = |label: &str, edit: &dyn Fn(&Path), code: i32, kind: &str| {
        let dir = base.join(label);
        copy_tree(&board(), &dir);
        edit(&dir);
        let elf = base.join(format!("{label}.elf"));
        let (got, stdout) = aethelgard(&[
            "build",
            "--crate",
            dir.to_str().unwrap(),
            "--out",
            elf.to_str().unwrap(),
        ]);
        let v = one(&stdout);
        assert_eq!(got, Some(code), "{label}: {v}");
        assert_eq!(v["error"]["kind"], kind, "{label}: {v}");
        assert!(!elf.exists(), "{label}: an ELF was written");
        v
    };
    let append = |file: &Path, text: &str| {
        let mut f = OpenOptions::new().append(true).open(file).unwrap();
        f.write_all(text.as_bytes()).unwrap();
    };
    refused(
        "build-script",
        &|d| {
            fs::write(d.join("build.rs"), "fn main() {}\n").unwrap();
            let manifest = d.join("Cargo.toml");
            let text = fs::read_to_string(&manifest).unwrap();
            fs::write(
                &manifest,
                text.replacen(
                    "publish = false",
                    "publish = false\nbuild = \"build.rs\"",
                    1,
                ),
            )
            .unwrap();
        },
        3,
        // The pre-flight, before cargo runs (`AET-WO-1603` §1.2).
        "CrateHasBuildScript",
    );
    let v = refused(
        "outside-source",
        &|d| {
            append(
                &d.join("src/lib.rs"),
                "\npub static OUTSIDE: &[u8] = include_bytes!(\"/etc/passwd\");\n",
            )
        },
        3,
        "CrateHasDependency",
    );
    assert!(
        v["error"]["message"]
            .as_str()
            .unwrap()
            .contains("/etc/passwd"),
        "{v}"
    );
    // Refused by name before cargo runs (`AET-WO-1603` §1.2); it was
    // cargo's `ToolError` before.
    refused(
        "bad-config",
        &|d| append(&d.join("firmware/.cargo/config.toml"), "\nnot toml [[\n"),
        3,
        "CargoConfigRefused",
    );
    fs::remove_dir_all(&base).unwrap();
    assert_eq!(sha(&ea), sha(&eb));
    assert_eq!(va["elf"]["sha256"], sha(&ea));
    assert_eq!(va["elf"]["sha256"], vb["elf"]["sha256"]);
    assert_eq!(va["input"]["sha256"], vb["input"]["sha256"]);
    assert_eq!(va["verdict"], "pass");
    assert_eq!(&ea[..4], b"\x7fELF");
}

/// §1.4 and §3.3: the review's vacuous hand-written harness still passes
/// Kani, and `prove --spec` now says it is `supplied`, with no cover; the
/// committed crate is `generated`, with its covers counted.
#[test]
fn prove_with_spec_tells_a_hand_written_harness_from_the_generated_one() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("aet-3301-vacuous-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    copy_tree(&board(), &dir);
    fs::write(
        dir.join("src/proofs.rs"),
        "#[kani::proof]\nfn every_valid_sequence() {\n    let x: u8 = kani::any();\n    kani::assume(x != x);\n    assert!(1 == 2);\n}\n",
    )
    .unwrap();
    let args = |c: &Path| {
        [
            "prove".to_owned(),
            "--crate".to_owned(),
            c.to_str().unwrap().to_owned(),
            "--harness".to_owned(),
            "proofs::every_valid_sequence".to_owned(),
            "--spec".to_owned(),
            SPEC.to_owned(),
        ]
    };
    let a = args(&dir);
    let (code, stdout) = aethelgard(&a.iter().map(String::as_str).collect::<Vec<_>>());
    fs::remove_dir_all(&dir).unwrap();
    let v = one(&stdout);
    assert_eq!(code, Some(0), "{v}");
    assert_eq!(v["verdict"], "pass", "the vacuous harness passes Kani: {v}");
    assert_eq!(v["harness_provenance"], "supplied", "{v}");
    assert_eq!(v["cover_count"], 0, "{v}");

    let mut a = args(&board());
    a[4] = "proofs::i2c1_transfer_is_bounded_and_ordered".to_owned();
    let (code, stdout) = aethelgard(&a.iter().map(String::as_str).collect::<Vec<_>>());
    let v = one(&stdout);
    assert_eq!(code, Some(0), "{v}");
    assert_eq!(v["harness_provenance"], "generated", "{v}");
    assert_eq!(v["cover_count"], 7, "{v}");
}

/// The generated board's ELF, built by `aethelgard build` from a fresh copy.
fn reference_elf(label: &str) -> String {
    let base = std::env::temp_dir().join(format!("aet-1601-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    copy_tree(&board(), &base.join("board"));
    let (_, bytes) = build(&base.join("board"), &base.join("reference.elf"));
    fs::remove_dir_all(&base).unwrap();
    sha(&bytes)
}

/// `AET-WO-1601` §3 (B1, B2 automated): as root, `build` runs cargo under the
/// tool uid on a root-owned copy. While it runs, a third uid (4242) tries, as
/// soon as the copy is hashed (`status-version` appears), to overwrite the
/// firmware's source in the copy and to plant a cargo configuration in the
/// tool's `HOME`, again and again until `build` ends. Every attempt is
/// refused, and the ELF is the reference's. Root only: a user cannot be
/// another uid.
#[test]
fn as_root_a_third_uid_cannot_change_what_build_reads() {
    use std::os::unix::process::CommandExt;
    assert!(
        rustix::process::geteuid().is_root(),
        "tier 2 runs as root in the image (ci.yml `tools`)"
    );
    let want = reference_elf("third-uid-ref");
    let base = std::env::temp_dir().join(format!("aet-1601-third-uid-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    copy_tree(&board(), &base.join("board"));
    let elf = base.join("raced.elf");
    let cli = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
        .args(["build", "--crate"])
        .arg(base.join("board"))
        .arg("--out")
        .arg(&elf)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let scratch = format!("/var/lib/aethelgard/aethelgard-{}-", cli.id());
    let attempt = |script: &str| {
        Command::new("/bin/sh")
            .args(["-c", script])
            .uid(4242)
            .gid(4242)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    };
    let (mut tries, mut refused) = (0, 0);
    let mut cli = Some(cli);
    let mut out = None;
    while let Some(mut child) = cli.take() {
        if let Some(status) = child.try_wait().unwrap() {
            let mut stdout = String::new();
            std::io::Read::read_to_string(&mut child.stdout.take().unwrap(), &mut stdout).unwrap();
            out = Some((status.code(), stdout));
            break;
        }
        let roots: Vec<PathBuf> = fs::read_dir("/var/lib/aethelgard")
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.to_str().is_some_and(|s| s.starts_with(&scratch)))
            .collect();
        for root in roots.iter().filter(|r| r.join("status-version").exists()) {
            let main = root.join("tool/crate/firmware/src/main.rs");
            let home = root.join("tool");
            for script in [
                format!("echo 'compile_error!(\"raced\");' > '{}'", main.display()),
                format!(
                    "mkdir -p '{h}/.cargo' && echo '[build]' > '{h}/.cargo/config.toml'",
                    h = home.display()
                ),
                format!("mv '{m}' '{m}.aside'", m = main.display()),
            ] {
                let o = attempt(&script);
                assert!(!o.status.success(), "uid 4242 succeeded: {script}");
                let stderr = String::from_utf8_lossy(&o.stderr);
                if stderr.contains("Permission denied") {
                    refused += 1;
                } else {
                    // Only the CLI's own clean-up may beat an attempt.
                    assert!(!root.exists(), "not refused, not gone: {script}: {stderr}");
                    continue;
                }
                tries += 1;
            }
        }
        cli = Some(child);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let (code, stdout) = out.unwrap();
    let v = one(&stdout);
    assert_eq!(code, Some(0), "{v}");
    let (holds, unmet) = common::expected_boundary(&gate_reads("build"));
    assert_eq!(v["sandbox"]["uid_boundary"], holds, "{v}");
    assert_eq!(v["sandbox"]["uid_boundary_unmet"].as_str(), unmet, "{v}");
    assert_eq!(v["elf"]["sha256"], want, "{v}");
    assert_eq!(sha(&fs::read(&elf).unwrap()), want);
    assert!(
        tries > 0 && refused == tries,
        "{refused} of {tries} attempts refused"
    );
    fs::remove_dir_all(&base).unwrap();
}

/// `AET-WO-3301` F13, closed: a cargo configuration another uid plants in
/// `/tmp` is no longer an ancestor of any tool's working directory, so
/// `build` neither reads it nor fails on it. The planted file would break the
/// link if cargo read it. Root only, to plant it as another uid.
#[test]
fn a_cargo_configuration_another_uid_plants_in_tmp_is_not_read() {
    assert!(
        rustix::process::geteuid().is_root(),
        "tier 2 runs as root in the image (ci.yml `tools`)"
    );
    let want = reference_elf("planted-ref");
    let planted = Path::new("/tmp/.cargo");
    fs::create_dir(planted).expect("no /tmp/.cargo before the test");
    struct Remove<'a>(&'a Path);
    impl Drop for Remove<'_> {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(self.0);
        }
    }
    let _remove = Remove(planted);
    let config = planted.join("config.toml");
    fs::write(
        &config,
        "[target.thumbv7em-none-eabihf]\nrustflags = [\"-C\", \"link-arg=--planted-by-another-uid\"]\n",
    )
    .unwrap();
    std::os::unix::fs::chown(planted, Some(4242), Some(4242)).unwrap();
    std::os::unix::fs::chown(&config, Some(4242), Some(4242)).unwrap();
    assert_eq!(reference_elf("planted"), want);
}

/// `AET-WO-1305` §3.5: a board swapped in `verify`'s own scratch after DRC
/// and the support gate copied it, and before `extract` reads it, is refused
/// by the extract gate: `BindingMismatch`, exit 5, naming `extract`. The swap
/// is timed by the support gate's own copy of the board (`AET-WO-4300g`: it
/// runs after DRC and reads the board too) reaching the board's length; both
/// earlier gates judge the generated bytes, so `extract` is the first to see
/// the swap.
#[test]
fn verify_refuses_a_board_swapped_before_extract() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    // A scratch base the CLI accepts (`AET-WO-1601` §1.4), removed on drop.
    let private = common::private_tmp("1305-swap");
    let tmp = private.0.clone();
    let mut child = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
        .args(["verify", "--spec", SPEC])
        .current_dir(root())
        .env("TMPDIR", &tmp)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let start = Instant::now();
    let mut swapped = false;
    while !swapped && child.try_wait().unwrap().is_none() {
        assert!(start.elapsed().as_secs() < 600, "verify ran 10 minutes");
        let roots: Vec<PathBuf> = fs::read_dir(&tmp)
            .map(|r| r.filter_map(|e| Some(e.ok()?.path())).collect())
            .unwrap_or_default();
        let dirs: Vec<PathBuf> = roots.iter().map(|r| r.join("tool")).collect();
        let ours = dirs
            .iter()
            .map(|d| d.join("tree/kicad/sentinel-01.kicad_pcb"))
            .find(|p| p.is_file());
        let support = roots
            .iter()
            .map(|d| d.join("board.kicad_pcb"))
            .find(|p| p.is_file());
        if let (Some(ours), Some(support)) = (ours, support) {
            let bytes = fs::read(&ours).unwrap();
            // The support gate copies the board byte for byte, so at the
            // board's length it has read it all.
            if fs::metadata(&support).is_ok_and(|m| m.len() >= bytes.len() as u64) {
                let next = ours.with_extension("swap");
                let mut other = bytes;
                other.push(b'\n');
                fs::write(&next, other).unwrap();
                fs::rename(&next, &ours).unwrap();
                swapped = true;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let v = one(&stdout);
    assert!(
        swapped,
        "verify ended before the support gate copied the board: {v}"
    );
    assert_eq!(out.status.code(), Some(5), "{v}");
    assert_eq!(v["error"]["kind"], "BindingMismatch", "{v}");
    assert_eq!(v["error"]["id"], "extract", "{v}");
}

/// `AET-WO-1919` (X), the architect's 07:01Z finding: `extract` runs ahead
/// in its lane, so a board swapped after it has read the board, and after it
/// has ended, is not seen by `extract`'s own binding. `verify` still refuses
/// it: the board is hashed again at `extract`'s turn and once more after the
/// last gate, and either way it is `BindingMismatch` naming `extract`, the
/// last gate that judged the board. The swap waits for the support gate's
/// process to have ended, and 0.5 s more, so it lands after `extract`'s turn
/// too: the check after the last gate is the one that sees it (the test
/// before this one swaps before that turn). Until (X), a board changed after
/// `extract` read it was never read again.
#[test]
fn verify_refuses_a_board_swapped_after_extract_ran_ahead() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let private = common::private_tmp("1919-swap-after");
    let tmp = private.0.clone();
    let mut child = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
        .args(["verify", "--spec", SPEC])
        .current_dir(root())
        .env("TMPDIR", &tmp)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    // A gate of this call running: a live process whose command line holds
    // `what` and this call's scratch.
    let running = |what: &str| {
        fs::read_dir("/proc").unwrap().flatten().any(|e| {
            let raw = fs::read(e.path().join("cmdline")).unwrap_or_default();
            let cmd = String::from_utf8_lossy(&raw).replace('\0', " ");
            cmd.contains(what) && common::names(&raw, tmp.as_os_str().as_encoded_bytes())
        })
    };
    let start = Instant::now();
    let (mut support_seen, mut past) = (false, None::<Instant>);
    let mut swapped = false;
    while !swapped && child.try_wait().unwrap().is_none() {
        assert!(start.elapsed().as_secs() < 900, "verify ran 15 minutes");
        let support = running(" check support ");
        support_seen |= support;
        // The support gate has ended, so its turn and `extract`'s, which comes
        // next with nothing left to wait for, are past; the swap lands 0.5 s
        // after, with `extract`'s process long gone.
        if support_seen && !support && !running(" extract --board ") {
            let since = *past.get_or_insert_with(Instant::now);
            if since.elapsed().as_millis() >= 500 {
                let ours = fs::read_dir(&tmp)
                    .unwrap()
                    .flatten()
                    .map(|e| e.path().join("tool/tree/kicad/sentinel-01.kicad_pcb"))
                    .find(|p| p.is_file())
                    .expect("verify's generated board");
                let mut bytes = fs::read(&ours).unwrap();
                bytes.push(b'\n');
                let next = ours.with_extension("swap");
                fs::write(&next, bytes).unwrap();
                fs::rename(&next, &ours).unwrap();
                swapped = true;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let v = one(&stdout);
    assert!(swapped, "verify ended before extract had run: {v}");
    assert_eq!(out.status.code(), Some(5), "{v}");
    assert_eq!(v["error"]["kind"], "BindingMismatch", "{v}");
    assert_eq!(v["error"]["id"], "extract", "{v}");
    assert!(
        v["error"]["message"]
            .as_str()
            .unwrap()
            .contains("sentinel-01.kicad_pcb"),
        "{v}"
    );
}

/// `AET-WO-1306` §3, with KiCad: every corpus file the strict reader
/// accepts gets, from `check drc`, `check drc --spec --schematic` and
/// `check erc`, exactly the verdict its file states (measured against main's
/// binary in the pinned image; the file's `main:` line). Refusals are tier 1
/// (`strict_tier1.rs`). A board KiCad and the gate read alike keeps its
/// verdict: the gaps against §3's "refused by every gate" are in FEEDBACK.
#[test]
fn every_corpus_file_the_reader_accepts_gets_its_stated_kicad_verdict() {
    use common::corpus;
    let scratch = common::private_tmp("1306-corpus");
    let (board, schematic) = corpus::reference(&scratch.0);
    let mut ran = 0;
    for case in corpus::cases(&board, &schematic) {
        for e in case
            .expect
            .iter()
            .filter(|e| e.code != 3 && e.gate != "extract")
        {
            let (code, v) = corpus::gate(&case, &e.gate, &scratch.0, (&board, &schematic), None);
            let (what, id) = corpus::outcome(&v);
            assert_eq!(
                (code, what, id),
                (e.code, e.what.clone(), e.id.clone()),
                "{}/{} {}: {v}",
                case.class,
                case.name,
                e.gate
            );
            ran += 1;
        }
    }
    eprintln!("ANSWER 1306: {ran} KiCad verdicts as stated");
    assert!(ran > 0);
}

/// Replaces every string value equal to `from` in `v` with `to`.
fn rename_value(v: &mut Value, from: &str, to: &str) {
    match v {
        Value::String(s) if s == from => *s = to.to_owned(),
        Value::Array(a) => a.iter_mut().for_each(|x| rename_value(x, from, to)),
        Value::Object(m) => m.values_mut().for_each(|x| rename_value(x, from, to)),
        _ => {}
    }
}

/// `AET-WO-1102` §1.3, and the image half of the §1.1 spike (the architect's
/// ruling on PR #106): one specification carries every character `RUL-14`
/// admits in the positions of every kind, and `verify --scenarios --fab-out`
/// passes it. It is the ready fixture renamed (`AET-WO-4300k` (T), ruled
/// 11:25Z: `--fab-out` refuses a specification that is not ready), so the
/// reset supervisor's three parts are renamed too, each condition
/// acknowledgement following its reference. Then every output the run
/// writes carries each identifier byte for byte: the schematic and board
/// (read back by the gates), the BOM, the placement file, each Gerber's net
/// attributes, the drill file, the file names, the manifest, and the
/// verdict. A character an output damages makes
/// this test fail at that assertion, and is then added to the base set's
/// refusals with the failing output named in the work order's FEEDBACK.
///
/// The base set is 83 characters (`0x21`-`0x7E` but `/ { } $ [ ] " % * , \`). A net
/// carries 13 or 14 of them in ASCII order, so each starts and ends with a
/// punctuation character or a digit of its own, and the six sort in the
/// order the router needs; the six cover all 83. The domain id, each bus
/// id and the scenario name carry as many as fit in 64 bytes. A reference is
/// a Renode identifier: three of four bytes, each holding `_`, and every
/// letter and digit is in the nets. The project name is a crate name, with
/// all of `a-z0-9-`.
#[test]
fn every_admitted_identifier_character_survives_every_output() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let admitted: Vec<char> = (0x21u8..=0x7e)
        .filter(|b| !aethelgard_ir::REFUSED_IN_IDENTIFIERS.contains(b))
        .map(char::from)
        .collect();
    assert_eq!(admitted.len(), 83);
    let slice = |from: usize, to: usize| admitted[from..to].iter().collect::<String>();
    let nets: Vec<String> = admitted
        .chunks(14)
        .enumerate()
        .map(|(i, c)| {
            // Net names are unique after case folding, and chunks 2 and 4 are
            // the upper and lower case of one run of letters: end chunk 4 on a digit.
            let tail = if i == 4 { "0" } else { "" };
            format!("{}{tail}", c.iter().collect::<String>())
        })
        .collect();
    assert_eq!(nets.len(), 6);
    let domain = format!("V{}", slice(0, 62));
    let sensors = format!("B1{}", slice(10, 60));
    let flash = format!("B2{}", slice(30, 80));
    let scenario_name = format!("S{}", slice(0, 60));
    // A reference's text is drawn on the silkscreen, and a 22-byte one overlaps
    // its own part's outline (DRC `silk_overlap`, CI run 43510641685), so the
    // references are short. Their letters and digits are the nets' too; `_` is
    // the one character only a reference admits beyond them.
    // The last three are the ready fixture's reset supervisor, its pull-up
    // and its bypass capacitor.
    let refs: Vec<String> = ["Ua_9", "Vb_8", "Wc_7", "Xd_6", "Ye_5", "Zf_4"]
        .map(String::from)
        .to_vec();
    let project = "abcdefghijklmnopqrstuvwxyz0123456789-x";

    let mut spec: Value = serde_json::from_slice(&fs::read(root().join(READY)).unwrap()).unwrap();
    for (from, to) in [
        ("sentinel-01-ready", project),
        ("VDD_3V3", &domain),
        ("SENSORS", &sensors),
        ("FLASH", &flash),
        // The router completes nets in name order and cannot complete this
        // board in every order (`Unroutable` for a plain `N0`..`N5` in the
        // reference's own pairing), so the new names keep the reference's
        // order: FLASH_CS < I2C_SCL < I2C_SDA < SPI_MISO < SPI_MOSI < SPI_SCK.
        ("FLASH_CS", &nets[0]),
        ("I2C_SCL", &nets[1]),
        ("I2C_SDA", &nets[2]),
        ("SPI_MISO", &nets[3]),
        ("SPI_MOSI", &nets[4]),
        ("SPI_SCK", &nets[5]),
        ("U2", &refs[0]),
        ("U3", &refs[1]),
        ("U4", &refs[2]),
        ("U12", &refs[3]),
        ("R61", &refs[4]),
        ("C62", &refs[5]),
    ] {
        rename_value(&mut spec, from, to);
        // A condition acknowledgement names its reference after the kind.
        for a in spec["acknowledge_conditions"].as_array_mut().unwrap() {
            let id = a["id"].as_str().unwrap().to_owned();
            if let Some((kind, reference)) = id.split_once(':')
                && reference == from
            {
                a["id"] = format!("{kind}:{to}").into();
            }
        }
    }
    // `AET-WO-4418` I4: a condition's text names its references, so each
    // renamed one is acknowledged again at its new text's hash.
    let typed: aethelgard_ir::Specification = serde_json::from_value(spec.clone()).unwrap();
    let texts = aethelgard_cli::readiness::conditions(&typed).unwrap();
    for a in spec["acknowledge_conditions"].as_array_mut().unwrap() {
        let text = &texts[a["id"].as_str().unwrap()];
        a["condition_sha256"] = aethelgard_cli::readiness::condition_sha256(text).into();
    }
    let base = std::env::temp_dir().join(format!("aet-1102-names-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let spec_path = base.join("spec.json");
    fs::write(&spec_path, serde_json::to_vec(&spec).unwrap()).unwrap();
    // The seeded set, renamed (`AET-WO-3303` D1, ruled): the first scenario
    // carries the admitted characters into the manifest.
    // Planted from the undisturbed boot word (`AET-WO-2310`): sentinel-01-minimal's,
    // 3,627,610 ns, measured (`spike/2310/results.md`), so it lands at 1 ms.
    let droop = serde_json::json!({"droop": {"domain": domain, "floor_millivolts": 2400,
        "from_boot_word_ns": -2_627_610, "fall_ns": 20000, "hold_ns": 200000, "rise_ns": 20000,
        "source_milliohms": {"value": 500, "source": {"stimulus": "a test sag"}}, "load_milliamps": {"value": 100, "source": {"stimulus": "a test sag"}}}});
    let seeded = [
        (
            "scenario.json",
            scenario_name.as_str(),
            "pass",
            serde_json::json!([]),
            serde_json::json!([{ "bus": sensors, "pull_up_ohms": 3300 }]),
        ),
        (
            "droop.json",
            "droop",
            "pass",
            serde_json::json!([]),
            serde_json::json!([droop]),
        ),
        (
            "absent.json",
            "absent",
            "fail",
            serde_json::json!(["spi_identity_mismatch", "spi_transaction_unwitnessed"]),
            serde_json::json!([{ "spi_device_absent": refs[2] }]),
        ),
        (
            "baseline.json",
            "baseline",
            "pass",
            serde_json::json!([]),
            serde_json::json!([{ "bus": sensors, "pull_up_ohms": 2200 }]),
        ),
        // The console's open RX line, detected (`AET-WO-2302` D5).
        (
            "open.json",
            "open",
            "fail",
            serde_json::json!(["serial_echo_missing"]),
            serde_json::json!([{ "serial_rx_open": "CONSOLE" }]),
        ),
        // The sensor bus's held-low SDA, detected: a raised pull-up covers
        // no bus (`AET-WO-4310` (5), ruled D7 (i)).
        (
            "held.json",
            "held",
            "fail",
            serde_json::json!(["i2c_line_held_low", "i2c_timeout"]),
            serde_json::json!([{ "bus": sensors, "line_held_low": "sda" }]),
        ),
    ];
    for (file, name, expect, findings, overrides) in &seeded {
        let scenario = serde_json::json!({
            // 6: the droop is planted from the boot word (`AET-WO-2310`).
            "schema_version": 7,
            "name": name,
            // Only a relative `base` inside the current directory is accepted
            // (`BaseOutsideRoot`): here, next to the scenario.
            "base": "spec.json",
            "expect": expect,
            "expect_findings": findings,
            "overrides": overrides,
        });
        fs::write(base.join(file), serde_json::to_vec(&scenario).unwrap()).unwrap();
    }
    let pkg = base.join("pkg");

    // A scenario's `base` is confined to the current directory, so this run
    // starts in the directory that holds the specification (`aethelgard()`
    // starts in the repository root).
    let out = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
        .args([
            "verify",
            "--spec",
            "spec.json",
            "--scenarios",
            "scenario.json",
            "droop.json",
            "absent.json",
            "baseline.json",
            "open.json",
            "held.json",
            "--fab-out",
            pkg.to_str().unwrap(),
        ])
        .current_dir(&base)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let (code, stdout) = (out.status.code(), String::from_utf8(out.stdout).unwrap());
    let v = one(&stdout);
    assert_eq!(code, Some(0), "{v}");
    assert_eq!(v["verdict"], "pass", "{v}");
    assert_eq!(v["fab"]["status"], "written", "{v}");
    assert_eq!(v["campaign"][0]["verdict"], "pass", "{v}");

    let files = package_files(&pkg);
    // File names: every file but the two notes starts with the project name.
    for name in files.keys() {
        assert!(
            name == "FAB-NOTES.md" || name == "MANIFEST.json" || name.starts_with(project),
            "{name}"
        );
    }
    let text = |name: &str| String::from_utf8(files[&format!("{project}{name}")].clone()).unwrap();
    // Every difference is collected, so one run names every damaged output
    // and character (the spike's table, measured in CI), and then fails.
    let mut damage: Vec<String> = vec![];
    // The BOM: one CRLF row per part, the reference its first field. No
    // admitted reference holds `,` or `"`, so a plain split reads it.
    let bom = text(".bom.csv");
    let col0: Vec<&str> = bom
        .split("\r\n")
        .filter(|l| !l.is_empty())
        .map(|l| l.split(',').next().unwrap())
        .collect();
    for r in &refs {
        if !col0.contains(&r.as_str()) {
            damage.push(format!("{r} is not in the BOM: {col0:?}"));
        }
    }
    // The placement file: KiCad quotes the reference.
    let pos = text("-pos.csv");
    for r in &refs {
        if !pos.lines().any(|l| l.starts_with(&format!("\"{r}\","))) {
            damage.push(format!("{r} is not in the placement file:\n{pos}"));
        }
    }
    // The Gerbers: every net's attribute, byte for byte; every reference
    // somewhere. What KiCad wrote is printed, whatever the outcome.
    let gerbers: Vec<String> = files
        .iter()
        .filter(|(n, _)| n.rsplit('.').next().is_some_and(|e| e.starts_with('g')))
        .map(|(_, b)| String::from_utf8_lossy(b).into_owned())
        .collect();
    assert!(!gerbers.is_empty());
    let written: std::collections::BTreeSet<&str> = gerbers
        .iter()
        .flat_map(|g| g.lines())
        .filter(|l| l.starts_with("%TO.N,"))
        .collect();
    eprintln!("AET-WO-1102 gerber net attributes: {written:?}");
    // KiCad writes a signal net as `/<net>`; a rail and GND are global, bare.
    let wanted = nets
        .iter()
        .map(|n| format!("/{n}"))
        .chain([domain.clone(), "GND".to_owned()]);
    for net in wanted {
        let want = format!("%TO.N,{net}*%");
        if !gerbers.iter().any(|g| g.contains(&want)) {
            damage.push(format!("no Gerber carries {want}"));
        }
    }
    for r in &refs {
        if !gerbers.iter().any(|g| g.contains(r.as_str())) {
            damage.push(format!("no Gerber carries {r}"));
        }
    }
    // The drill file: every net it names is one of ours, whole.
    let known: Vec<&str> = nets
        .iter()
        .chain([&domain])
        .map(String::as_str)
        .chain(["GND"])
        .collect();
    for line in text(".drl").lines() {
        if let Some(at) = line.find("TO.N,") {
            eprintln!("AET-WO-1102 drill net attribute: {line:?}");
            let name = line[at + 5..].trim_end_matches(['*', '%']);
            if !known.contains(&name) {
                damage.push(format!("the drill file names `{name}`"));
            }
        }
    }
    // The manifest and the verdict name the project and the scenario.
    let manifest: Value = serde_json::from_slice(&files["MANIFEST.json"]).unwrap();
    if manifest["project"] != project {
        damage.push(format!("the manifest names {}", manifest["project"]));
    }
    if manifest["scenarios"][0]["scenario"] != scenario_name.as_str() {
        damage.push("the manifest names another scenario".into());
    }
    if v["campaign"][0]["scenario"] != scenario_name.as_str() {
        damage.push("the verdict names another scenario".into());
    }
    assert!(damage.is_empty(), "{}", damage.join("\n"));
    // `AET-WO-2302` D5: the console's open RX line, detected beside the
    // baseline, covers its port; every precondition is met, in the verdict
    // and the manifest alike.
    let met = serde_json::json!([
        {"precondition": "every_harness_proved", "state": "met"},
        {"precondition": "campaign_faults_every_bus_and_rail", "state": "met"},
        {"precondition": "mcu_support_network_judged", "state": "met"},
        {"precondition": "every_gate_passed", "state": "met"},
        // `AET-WO-4418` V4: readiness, judged before any gate under --fab-out.
        {"precondition": "fabrication_ready", "state": "met"},
    ]);
    assert_eq!(v["fab"]["preconditions"], met, "{v}");
    assert_eq!(manifest["preconditions"], met, "{manifest}");
    fs::remove_dir_all(&base).unwrap();
}

const FOUR: &str = "crates/aethelgard-cli/tests/fixtures/four-layer.json";
const CONNECTORS: &str = "crates/aethelgard-cli/tests/fixtures/connectors.json";

/// `AET-WO-4300f`: the connectors fixture (JST GH headers at the bottom
/// edge, an unconnected pin, mounting pins on GND) emits a schematic that
/// passes ERC and a board that passes DRC by the specification's rules with
/// schematic parity, with no finding of any kind, on two copper layers and
/// on four (the 4-layer fixture's board, with its planes).
#[test]
fn connectors_pass_erc_and_drc_with_parity_at_two_and_four_layers() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let base = std::env::temp_dir().join(format!("aet-4300f-gate-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let read =
        |p: &str| -> Value { serde_json::from_slice(&fs::read(root().join(p)).unwrap()).unwrap() };
    let mut four = read(CONNECTORS);
    four["board"] = read(FOUR)["board"].clone();
    let four_path = base.join("connectors-4l.json");
    fs::write(&four_path, serde_json::to_vec_pretty(&four).unwrap()).unwrap();
    for (label, spec, layers) in [("2l", root().join(CONNECTORS), 2), ("4l", four_path, 4)] {
        let out = base.join(label);
        let (code, text) = aethelgard(&[
            "emit",
            "--file",
            spec.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ]);
        let r = one(&text);
        assert_eq!(code, Some(0), "{label}: emit: {r}");
        let board = r["board"]["path"].as_str().unwrap().to_owned();
        let sch = r["schematic"]["path"].as_str().unwrap().to_owned();
        let board_text = fs::read_to_string(&board).unwrap();
        assert_eq!(
            board_text.matches(" signal)").count(),
            layers,
            "{label}: the emitted board does not have {layers} copper layers"
        );

        let (code, text) = aethelgard(&["check", "erc", "--schematic", &sch]);
        let erc = one(&text);
        assert_eq!(code, Some(0), "{label}: erc: {erc}");
        assert_eq!(erc["verdict"], "pass", "{label}: erc: {erc}");
        assert_eq!(
            erc["findings"],
            Value::Array(vec![]),
            "{label}: erc has findings"
        );

        let (code, text) = aethelgard(&[
            "check",
            "drc",
            "--board",
            &board,
            "--spec",
            spec.to_str().unwrap(),
            "--schematic",
            &sch,
        ]);
        let drc = one(&text);
        assert_eq!(code, Some(0), "{label}: drc: {drc}");
        assert_eq!(drc["verdict"], "pass", "{label}: drc: {drc}");
        assert_eq!(drc["rules"], "specification", "{label}: drc: {drc}");
        assert_eq!(
            drc["findings"],
            Value::Array(vec![]),
            "{label}: drc has findings, unconnected items included"
        );
    }
    fs::remove_dir_all(&base).unwrap();
}

/// `AET-WO-4300d2` §1.9: the Sentinel-02 power fixture (slice A's copy without
/// its crossing, which waits for the ICM-20948's footprint, FEEDBACK
/// D2) emits a schematic that passes ERC and a board that passes DRC by the
/// specification's rules with schematic parity, with no finding of any kind,
/// its loop rules measured from the board, every class named with its width,
/// and `extract` passing on every line. Then one loop part moved off its pin
/// (§5.1) fails the same gate, by its rule, and by nothing else.
#[test]
fn the_power_fixture_passes_erc_drc_its_loop_rules_and_extract() {
    use aethelgard_eda::schematic;
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let base = std::env::temp_dir().join(format!("aet-4300d2-gate-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let v = common::power::power_tree();
    let spec_path = base.join("sentinel-02-power.json");
    fs::write(&spec_path, serde_json::to_vec_pretty(&v).unwrap()).unwrap();
    let spec_arg = spec_path.to_str().unwrap();
    let out = base.join("emitted");
    let (code, text) = aethelgard(&["emit", "--file", spec_arg, "--out", out.to_str().unwrap()]);
    let r = one(&text);
    assert_eq!(code, Some(0), "emit: {r}");
    let board = r["board"]["path"].as_str().unwrap().to_owned();
    let sch = r["schematic"]["path"].as_str().unwrap().to_owned();

    let (code, text) = aethelgard(&["check", "erc", "--schematic", &sch]);
    let erc = one(&text);
    assert_eq!(code, Some(0), "erc: {erc}");
    assert_eq!(erc["findings"], Value::Array(vec![]), "erc has findings");

    let drc = |board: &str| {
        let (code, text) = aethelgard(&[
            "check",
            "drc",
            "--board",
            board,
            "--spec",
            spec_arg,
            "--schematic",
            &sch,
        ]);
        (code, one(&text))
    };
    let (code, v) = drc(&board);
    assert_eq!(code, Some(0), "drc: {v}");
    assert_eq!(v["verdict"], "pass", "drc: {v}");
    assert_eq!(v["findings"], Value::Array(vec![]), "drc has findings");
    let loops = v["power"]["loops"].as_array().unwrap();
    // 17, and the hot-plug bulk capacitor's since `AET-WO-1315`; and each
    // buck's second input ceramic, C60 and C61, since `AET-WO-4300k` D8.
    assert_eq!(loops.len(), 20, "{v}");
    assert!(loops.iter().all(|l| l["verdict"] == "pass"), "{v}");
    let classes: Vec<(&str, i64)> = v["power"]["classes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["name"].as_str().unwrap(), c["width_um"].as_i64().unwrap()))
        .collect();
    assert_eq!(classes, [("POWER", 500), ("SUPPLY_MCU", 200)], "{v}");
    let conditions = v["power"]["conditions"].as_array().unwrap();
    assert!(
        conditions
            .iter()
            .any(|c| c.as_str().unwrap().contains("item 5")),
        "{v}"
    );

    // Since `AET-WO-4300k` D14 the fixture declares its MCU supply's drop
    // limit, so `extract`'s supply gate runs, with its inputs declared here:
    // on this two-layer board every line passes, and the gate fails the
    // ground return through the GND zone the emitted board leaves unfilled
    // (`supply_tier1`, `power_board_tier1`), each finding the gate's.
    let mut gated = common::power::power_tree();
    for (key, value) in [
        ("outer_copper_min_um", 30),
        ("plane_copper_min_um", 15),
        ("plating_min_um", 18),
        ("copper_temperature_max_c", 125),
    ] {
        gated["board"]["stackup"][key] =
            serde_json::json!({"value": value, "source": "test: the supply gate's input"});
    }
    let gated_path = base.join("sentinel-02-power-gated.json");
    fs::write(&gated_path, serde_json::to_vec_pretty(&gated).unwrap()).unwrap();
    let (code, text) = aethelgard(&[
        "extract",
        "--board",
        &board,
        "--spec",
        gated_path.to_str().unwrap(),
    ]);
    let x = one(&text);
    assert_eq!(code, Some(1), "extract: {x}");
    let lines = x["lines"].as_array().unwrap();
    assert!(!lines.is_empty(), "extract: {x}");
    assert!(lines.iter().all(|l| l["verdict"] == "pass"), "extract: {x}");
    assert_eq!(x["supplies"][0]["verdict"], "fail", "extract: {x}");
    assert!(
        x["findings"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| f["kind"] == "supply_pin_unbounded"),
        "extract: {x}"
    );

    // §5.1: the high-frequency input capacitor of U10 moved 25 mm off.
    let spec: aethelgard_ir::Specification =
        serde_json::from_value(common::power::power_tree()).unwrap();
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
    let solved = aethelgard_ir::solve(&spec, &table, &"0".repeat(64)).unwrap();
    let tree = aethelgard_eda::strict::board(&fs::read_to_string(&board).unwrap()).unwrap();
    let (b, _) =
        aethelgard_eda::route::read(&tree, &aethelgard_eda::stack::Stack::of(&spec).unwrap())
            .unwrap();
    let moves = vec![(
        "C11".to_owned(),
        (b.outline.x1 + 25_000_000, b.outline.y0),
        0,
    )];
    let moved = schematic::emit_moved(&spec, &solved, &table, &moves).unwrap();
    let moved_path = base.join("moved.kicad_pcb");
    fs::write(&moved_path, moved.board).unwrap();
    let (code, v) = drc(moved_path.to_str().unwrap());
    assert_eq!(code, Some(1), "moved drc: {v}");
    let kinds: Vec<&str> = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["loop_rule"], "{v}");
    assert!(
        v["findings"][0]["message"]
            .as_str()
            .unwrap()
            .starts_with("C11 "),
        "{v}"
    );
    fs::remove_dir_all(&base).unwrap();
}

/// `AET-WO-1310` §2: the committed Sentinel-02 power fixture, its crossing
/// and the ICM-20948 included, routes (U5's 0.2 mm pads at 0.4 mm pitch leave
/// by escapes off the grid) and passes every gate it reaches: ERC with no
/// finding; DRC by the specification's rules with schematic parity, with no
/// finding of any kind (U5's keepout in board coordinates, so no
/// `lib_footprint_mismatch`: D4) and every loop rule passing; the support
/// gate. `extract` then refuses it by name (`4300d2` D6 (b)): the
/// translator's data pins have no stated maximum capacitance.
#[test]
fn the_full_power_fixture_routes_and_passes_every_gate_it_reaches() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let base = std::env::temp_dir().join(format!("aet-1310-power-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let spec = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../aethelgard-ir/tests/fixtures/sentinel-02-power.json");
    let spec_arg = spec.to_str().unwrap();
    let out = base.join("emitted");
    let (code, text) = aethelgard(&["emit", "--file", spec_arg, "--out", out.to_str().unwrap()]);
    let r = one(&text);
    assert_eq!(code, Some(0), "emit: {r}");
    let board = r["board"]["path"].as_str().unwrap().to_owned();
    let sch = r["schematic"]["path"].as_str().unwrap().to_owned();

    let (code, text) = aethelgard(&["check", "erc", "--schematic", &sch]);
    let erc = one(&text);
    assert_eq!(code, Some(0), "erc: {erc}");
    assert_eq!(erc["findings"], Value::Array(vec![]), "erc has findings");

    let (code, text) = aethelgard(&[
        "check",
        "drc",
        "--board",
        &board,
        "--spec",
        spec_arg,
        "--schematic",
        &sch,
    ]);
    let v = one(&text);
    assert_eq!(code, Some(0), "drc: {v}");
    assert_eq!(v["verdict"], "pass", "drc: {v}");
    assert_eq!(v["findings"], Value::Array(vec![]), "drc has findings: {v}");
    let loops = v["power"]["loops"].as_array().unwrap();
    assert!(
        !loops.is_empty() && loops.iter().all(|l| l["verdict"] == "pass"),
        "{v}"
    );

    let (code, text) = aethelgard(&[
        "check",
        "support",
        "--schematic",
        &sch,
        "--board",
        &board,
        "--spec",
        spec_arg,
    ]);
    let support = one(&text);
    assert_eq!(code, Some(0), "support: {support}");
    assert_eq!(support["verdict"], "pass", "support: {support}");

    let (code, text) = aethelgard(&["extract", "--board", &board, "--spec", spec_arg]);
    let x = one(&text);
    assert_ne!(code, Some(0), "extract: {x}");
    assert_eq!(x["error"]["kind"], "TranslatorPinUnbounded", "extract: {x}");
    fs::remove_dir_all(&base).unwrap();
}

/// `AET-WO-4300g` §1.5, on KiCad's own netlist: the reference's schematic,
/// exported by `kicad-cli sch export netlist` in the sandbox, passes the
/// support gate with every role in its bound, J2 the programming path and J3
/// the source. Then the board with one VDD capacitor moved 25 mm off its pin
/// (the schematic unchanged) fails it, by that role and by nothing else.
#[test]
fn the_reference_passes_the_support_gate_and_a_capacitor_moved_off_fails() {
    use aethelgard_eda::schematic;
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let base = std::env::temp_dir().join(format!("aet-4300g-support-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let spec_path = root().join("examples/sentinel-01-minimal.json");
    let spec_arg = spec_path.to_str().unwrap();
    let out = base.join("emitted");
    let (code, text) = aethelgard(&["emit", "--file", spec_arg, "--out", out.to_str().unwrap()]);
    let r = one(&text);
    assert_eq!(code, Some(0), "emit: {r}");
    let board = r["board"]["path"].as_str().unwrap().to_owned();
    let sch = r["schematic"]["path"].as_str().unwrap().to_owned();
    let support = |board: &str| {
        let (code, text) = aethelgard(&[
            "check",
            "support",
            "--schematic",
            &sch,
            "--board",
            board,
            "--spec",
            spec_arg,
        ]);
        (code, one(&text))
    };
    let (code, v) = support(&board);
    assert_eq!(code, Some(0), "support: {v}");
    assert_eq!(v["verdict"], "pass", "{v}");
    assert_eq!(v["findings"], Value::Array(vec![]), "{v}");
    let s = &v["support"];
    let roles = s["roles"].as_array().unwrap();
    assert_eq!(roles.len(), 19, "{v}");
    assert!(roles.iter().all(|x| x["verdict"] == "pass"), "{v}");
    assert_eq!(s["programming"]["connector"], "J2", "{v}");
    assert_eq!(s["supply_source"], "J3 pin 1", "{v}");
    let moved_part = roles
        .iter()
        .find(|x| x["role"] == "vdd_bypass" && x["pin"] == "52")
        .unwrap()["part"]
        .as_str()
        .unwrap()
        .to_owned();

    let spec: aethelgard_ir::Specification =
        serde_json::from_slice(&fs::read(&spec_path).unwrap()).unwrap();
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
    let solved = aethelgard_ir::solve(&spec, &table, &"0".repeat(64)).unwrap();
    let tree = aethelgard_eda::strict::board(&fs::read_to_string(&board).unwrap()).unwrap();
    let (b, _) =
        aethelgard_eda::route::read(&tree, &aethelgard_eda::stack::Stack::of(&spec).unwrap())
            .unwrap();
    let moves = vec![(
        moved_part.clone(),
        (b.outline.x1 + 25_000_000, b.outline.y0),
        0,
    )];
    let moved = schematic::emit_moved(&spec, &solved, &table, &moves).unwrap();
    let moved_path = base.join("moved.kicad_pcb");
    fs::write(&moved_path, moved.board).unwrap();
    let (code, v) = support(moved_path.to_str().unwrap());
    assert_eq!(code, Some(1), "moved: {v}");
    let kinds: Vec<&str> = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["support_capacitor_missing"], "{v}");
    assert!(
        v["findings"][0]["message"]
            .as_str()
            .unwrap()
            .contains("VDD 52"),
        "{v}"
    );
    fs::remove_dir_all(&base).unwrap();
}

const BENCH: &str = "crates/aethelgard-cli/tests/fixtures/sentinel-01-bench.json";

/// `AET-WO-1312` §2: Sentinel-01 with a test point on every net §1.1 lists,
/// BOOT0 and NRST on its SWD connector, and a reset switch passes `validate`,
/// `generate`, `emit`, `check erc` and `check drc --spec` with no finding,
/// parity included, at two layers and at four (the 4-layer fixture's board).
/// The support gate judges BOOT0's pull-down and the switch from KiCad's own
/// netlist, and `extract` bounds every line with its test pad on it.
#[test]
fn the_bench_board_passes_every_gate_at_two_and_four_layers() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let base = std::env::temp_dir().join(format!("aet-1312-bench-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let read =
        |p: &str| -> Value { serde_json::from_slice(&fs::read(root().join(p)).unwrap()).unwrap() };
    let mut four = read(BENCH);
    four["board"] = read(FOUR)["board"].clone();
    let four_path = base.join("bench-4l.json");
    fs::write(&four_path, serde_json::to_vec_pretty(&four).unwrap()).unwrap();
    for (label, spec, layers) in [("2l", root().join(BENCH), 2), ("4l", four_path, 4)] {
        let spec_arg = spec.to_str().unwrap();
        let (code, text) = aethelgard(&["validate", "--file", spec_arg]);
        assert_eq!(code, Some(0), "{label}: validate: {text}");
        let generated = base.join(format!("{label}-gen"));
        let (code, text) = aethelgard(&[
            "generate",
            "--spec",
            spec_arg,
            "--out",
            generated.to_str().unwrap(),
        ]);
        assert_eq!(code, Some(0), "{label}: generate: {text}");
        let out = base.join(label);
        let (code, text) =
            aethelgard(&["emit", "--file", spec_arg, "--out", out.to_str().unwrap()]);
        let r = one(&text);
        assert_eq!(code, Some(0), "{label}: emit: {r}");
        let board = r["board"]["path"].as_str().unwrap().to_owned();
        let sch = r["schematic"]["path"].as_str().unwrap().to_owned();
        let board_text = fs::read_to_string(&board).unwrap();
        assert_eq!(board_text.matches(" signal)").count(), layers, "{label}");
        for tp in 1..=12 {
            assert!(
                board_text.contains(&format!("\"Reference\" \"TP{tp}\"")),
                "{label}: TP{tp} is not on the board"
            );
        }
        assert!(board_text.contains("\"Reference\" \"SW1\""), "{label}");

        let (code, text) = aethelgard(&["check", "erc", "--schematic", &sch]);
        let erc = one(&text);
        assert_eq!(code, Some(0), "{label}: erc: {erc}");
        assert_eq!(erc["verdict"], "pass", "{label}: erc: {erc}");
        assert_eq!(erc["findings"], Value::Array(vec![]), "{label}: erc");

        for parity in [false, true] {
            let mut args = vec!["check", "drc", "--board", &board, "--spec", spec_arg];
            if parity {
                args.extend(["--schematic", &sch]);
            }
            let (code, text) = aethelgard(&args);
            let drc = one(&text);
            assert_eq!(code, Some(0), "{label} parity={parity}: drc: {drc}");
            assert_eq!(drc["verdict"], "pass", "{label}: drc: {drc}");
            assert_eq!(drc["rules"], "specification", "{label}: drc: {drc}");
            assert_eq!(drc["findings"], Value::Array(vec![]), "{label}: drc");
        }

        let (code, text) = aethelgard(&[
            "check",
            "support",
            "--schematic",
            &sch,
            "--board",
            &board,
            "--spec",
            spec_arg,
        ]);
        let v = one(&text);
        assert_eq!(code, Some(0), "{label}: support: {v}");
        assert_eq!(v["findings"], Value::Array(vec![]), "{label}: {v}");
        let straps = v["support"]["straps"].to_string();
        assert!(
            straps.contains("BOOT0 (pin 138) on `/BOOT0`, pulled to `GND` by")
                && straps.contains("(10k)"),
            "{label}: {straps}"
        );

        let (code, text) = aethelgard(&["extract", "--board", &board, "--spec", spec_arg]);
        let x = one(&text);
        assert_eq!(code, Some(0), "{label}: extract: {x}");
        assert_eq!(x["verdict"], "pass", "{label}: extract: {x}");
        for line in x["lines"].as_array().unwrap() {
            let pins = line["pins"].to_string();
            assert!(
                !pins.contains("TP"),
                "{label}: a test pad counted as a pin: {line}"
            );
        }
    }
    fs::remove_dir_all(&base).unwrap();
}

/// `AET-WO-4220b` §2: the Sentinel-02-shaped fixture, its ICM-42688-P and
/// BMP581 drawn from our own library (`Aethelgard_Sensor`), passes ERC with
/// no finding, DRC by the specification's rules with schematic parity and no
/// finding of any kind (each footprint's keepouts judged, no
/// `lib_footprint_mismatch`), and `extract`, each sensor's pins counted at
/// its declared value and named as declared. A track drawn across the
/// BMP581's keepout, on either layer, fails DRC (§5.3).
#[test]
fn the_own_parts_fixture_passes_erc_drc_with_parity_and_extract() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let base = std::env::temp_dir().join(format!("aet-4220b-gate-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let spec_path = root().join("crates/aethelgard-cli/tests/fixtures/sentinel-02-own.json");
    let spec_arg = spec_path.to_str().unwrap();
    let out = base.join("emitted");
    let (code, text) = aethelgard(&["emit", "--file", spec_arg, "--out", out.to_str().unwrap()]);
    let r = one(&text);
    assert_eq!(code, Some(0), "emit: {r}");
    let board = r["board"]["path"].as_str().unwrap().to_owned();
    let sch = r["schematic"]["path"].as_str().unwrap().to_owned();
    let pcb = fs::read_to_string(&board).unwrap();
    for (reference, footprint) in [
        ("U5", "Aethelgard_Sensor:TDK_LGA-14_3x2.5mm_P0.5mm"),
        ("U7", "Aethelgard_Sensor:Bosch_LGA-10_2x2mm_P0.5mm"),
    ] {
        let at = pcb
            .find(&format!("(property \"Reference\" \"{reference}\""))
            .unwrap();
        let start = pcb[..at].rfind("(footprint ").unwrap();
        assert!(
            pcb[start..].starts_with(&format!("(footprint \"{footprint}\"")),
            "{reference}"
        );
    }

    let (code, text) = aethelgard(&["check", "erc", "--schematic", &sch]);
    let erc = one(&text);
    assert_eq!(code, Some(0), "erc: {erc}");
    assert_eq!(erc["findings"], Value::Array(vec![]), "erc has findings");

    let drc = |board: &str| {
        let (code, text) = aethelgard(&[
            "check",
            "drc",
            "--board",
            board,
            "--spec",
            spec_arg,
            "--schematic",
            &sch,
        ]);
        (code, one(&text))
    };
    let (code, v) = drc(&board);
    assert_eq!(code, Some(0), "drc: {v}");
    assert_eq!(v["verdict"], "pass", "drc: {v}");
    assert_eq!(v["findings"], Value::Array(vec![]), "drc has findings");

    let (code, text) = aethelgard(&["extract", "--board", &board, "--spec", spec_arg]);
    let x = one(&text);
    assert_eq!(code, Some(0), "extract: {x}");
    assert_eq!(x["verdict"], "pass", "extract: {x}");
    let declared: Vec<&str> = x["lines"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|l| l["declared_pins"].as_array().into_iter().flatten())
        .map(|p| p.as_str().unwrap())
        .collect();
    assert_eq!(declared, ["U7.4", "U7.2", "U5.13", "U5.14"], "{x}");

    // §5.3: a 0.2 mm track of U7's own SDA net straight across U7's centre,
    // on F.Cu and then on B.Cu, is a track inside its keepout.
    let (u7x, u7y) = {
        let at = pcb.find("(property \"Reference\" \"U7\"").unwrap();
        let start = pcb[..at].rfind("(footprint ").unwrap();
        let at = &pcb[start..][pcb[start..].find("(at ").unwrap() + 4..];
        let mut it = at[..at.find(')').unwrap()].split_whitespace();
        let x: f64 = it.next().unwrap().parse().unwrap();
        let y: f64 = it.next().unwrap().parse().unwrap();
        (x, y)
    };
    for layer in ["F.Cu", "B.Cu"] {
        let track = format!(
            "\t(segment\n\t\t(start {:.4} {:.4})\n\t\t(end {:.4} {:.4})\n\t\t(width 0.2)\n\t\t(layer \"{layer}\")\n\t\t(net \"/I2C_SDA\")\n\t\t(uuid \"4220b000-0000-4000-8000-00000000000{}\")\n\t)\n",
            u7x - 0.3,
            u7y,
            u7x + 0.3,
            u7y,
            if layer == "F.Cu" { 1 } else { 2 },
        );
        let end = pcb.rfind(')').unwrap();
        let seeded = format!("{}{track}{}", &pcb[..end], &pcb[end..]);
        let path = base.join(format!("under-{layer}.kicad_pcb"));
        fs::write(&path, seeded).unwrap();
        let (code, v) = drc(path.to_str().unwrap());
        assert_eq!(code, Some(1), "a track under U7 on {layer}: {v}");
        // KiCad names a track inside a keepout `items_not_allowed`; the
        // seeded track's loose ends add `track_dangling` and
        // `unconnected_items`, which are not the claim.
        let uuid = format!(
            "4220b000-0000-4000-8000-00000000000{}",
            if layer == "F.Cu" { 1 } else { 2 }
        );
        let in_keepout = v["findings"].as_array().unwrap().iter().any(|f| {
            f["kind"] == "items_not_allowed"
                && f["where"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|w| w["uuid"] == uuid.as_str())
        });
        assert!(in_keepout, "{layer}: {v}");
    }
    fs::remove_dir_all(&base).unwrap();
}

/// `AET-WO-3401` §1: Sentinel-01 as ordered (`examples/sentinel-01.json`,
/// V0 plus NRST on J2 and the EXT bus) passes every board gate at two
/// layers, with no finding of any kind: ERC; DRC by the specification's
/// rules with schematic parity; the support gate; `extract` on every line.
/// CI runs it per pull request, so the board that is ordered is judged by
/// tier 2, not only on Furnace. Its full `verify --fab-out` (prove, build,
/// simulate, the campaign) is not here: it costs one verify (FEEDBACK §3).
#[test]
fn the_ordered_board_passes_every_board_gate_with_no_finding() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let base = std::env::temp_dir().join(format!("aet-3401-ordered-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let spec = root().join("examples/sentinel-01.json");
    let spec_arg = spec.to_str().unwrap();
    let out = base.join("emitted");
    let (code, text) = aethelgard(&["emit", "--file", spec_arg, "--out", out.to_str().unwrap()]);
    let r = one(&text);
    assert_eq!(code, Some(0), "emit: {r}");
    let board = r["board"]["path"].as_str().unwrap().to_owned();
    let sch = r["schematic"]["path"].as_str().unwrap().to_owned();

    let (code, text) = aethelgard(&["check", "erc", "--schematic", &sch]);
    let erc = one(&text);
    assert_eq!(code, Some(0), "erc: {erc}");
    assert_eq!(erc["findings"], Value::Array(vec![]), "erc: {erc}");

    let (code, text) = aethelgard(&[
        "check",
        "drc",
        "--board",
        &board,
        "--spec",
        spec_arg,
        "--schematic",
        &sch,
    ]);
    let drc = one(&text);
    assert_eq!(code, Some(0), "drc: {drc}");
    assert_eq!(drc["rules"], "specification", "drc: {drc}");
    assert_eq!(drc["findings"], Value::Array(vec![]), "drc: {drc}");

    let (code, text) = aethelgard(&[
        "check",
        "support",
        "--schematic",
        &sch,
        "--board",
        &board,
        "--spec",
        spec_arg,
    ]);
    let support = one(&text);
    assert_eq!(code, Some(0), "support: {support}");
    assert_eq!(support["verdict"], "pass", "support: {support}");

    let (code, text) = aethelgard(&["extract", "--board", &board, "--spec", spec_arg]);
    let x = one(&text);
    assert_eq!(code, Some(0), "extract: {x}");
    let lines: Vec<&str> = x["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["net"].as_str().unwrap())
        .collect();
    for net in [
        "I2C_SDA", "I2C_SCL", "EXT_SDA", "EXT_SCL", "SPI_SCK", "SPI_MOSI",
    ] {
        assert!(lines.contains(&net), "extract does not bound {net}: {x}");
    }
    fs::remove_dir_all(&base).unwrap();
}

/// A board's outline (mm), and `extract`'s exit code and report.
type Gated = ((f64, f64), Option<i32>, Value);

/// Every gate on a specification that declares `board.max_outline_um`
/// (`AET-WO-1313` §3, `AET-WO-1313c` §2), each sample in its own directory
/// under `base`. `Err` is the refusal's kind when the specification is
/// refused by name before a board exists: by `validate` (`OutlineTooSmall`),
/// or by `generate` and `emit` alike (`OutlineUnreachable`), `emit` writing
/// nothing. Otherwise the board is inside its bound at four layers and
/// passes ERC, DRC by the specification's rules with and without schematic
/// parity, and `check support`, each with no finding; the board's outline
/// (mm) and `extract`'s exit code and report are returned for the caller to
/// judge.
fn bounded_gates(spec_path: &Path, base: &Path) -> Result<Gated, String> {
    let spec_arg = spec_path.to_str().unwrap();
    let (code, text) = aethelgard(&["validate", "--file", spec_arg]);
    let v = one(&text);
    if code == Some(2) && v["error"]["kind"] == "OutlineTooSmall" {
        return Err("OutlineTooSmall".into());
    }
    assert_eq!(code, Some(0), "validate: {text}");
    let generated = base.join("gen");
    let (gen_code, gen_text) = aethelgard(&[
        "generate",
        "--spec",
        spec_arg,
        "--out",
        generated.to_str().unwrap(),
    ]);
    let out = base.join("emitted");
    let (code, text) = aethelgard(&["emit", "--file", spec_arg, "--out", out.to_str().unwrap()]);
    let r = one(&text);
    if code == Some(2) {
        let kind = r["error"]["kind"].as_str().unwrap().to_owned();
        // the placer's bound, or, on a board with the fabricator's
        // tolerances, the capacitance ladder finding no rung within every
        // bound (`AET-WO-1314` D3): each a refusal by name before any board
        assert!(
            kind == "OutlineUnreachable" || kind == "CapacitanceOverBound",
            "emit: {r}"
        );
        assert!(!out.exists(), "emit wrote into {}", out.display());
        assert_eq!(gen_code, Some(2), "generate: {gen_text}");
        assert_eq!(
            one(&gen_text)["error"]["kind"],
            kind.as_str(),
            "generate: {gen_text}"
        );
        return Err(kind);
    }
    assert_eq!(gen_code, Some(0), "generate: {gen_text}");
    assert_eq!(code, Some(0), "emit: {r}");
    let board = r["board"]["path"].as_str().unwrap().to_owned();
    let sch = r["schematic"]["path"].as_str().unwrap().to_owned();
    let board_text = fs::read_to_string(&board).unwrap();
    assert_eq!(board_text.matches(" signal)").count(), 4);
    // The outline, from the board's one Edge.Cuts rectangle.
    let rect = &board_text[board_text.find("(gr_rect").unwrap()..];
    let num = |key: &str| -> (f64, f64) {
        let s = &rect[rect.find(key).unwrap() + key.len()..];
        let mut it = s.split([' ', ')']).filter(|t| !t.is_empty());
        (
            it.next().unwrap().parse().unwrap(),
            it.next().unwrap().parse().unwrap(),
        )
    };
    let ((x0, y0), (x1, y1)) = (num("(start "), num("(end "));
    let outline = (x1 - x0, y1 - y0);
    assert!(outline.0 <= 100.0 && outline.1 <= 100.0, "{outline:?}");

    let (code, text) = aethelgard(&["check", "erc", "--schematic", &sch]);
    let erc = one(&text);
    assert_eq!(code, Some(0), "erc: {erc}");
    assert_eq!(erc["findings"], Value::Array(vec![]), "erc: {erc}");
    for parity in [false, true] {
        let mut args = vec!["check", "drc", "--board", &board, "--spec", spec_arg];
        if parity {
            args.extend(["--schematic", &sch]);
        }
        let (code, text) = aethelgard(&args);
        let drc = one(&text);
        // `AET-WO-4423` A1b (F17): no reference text over its own part's
        // silkscreen, named before the verdict.
        let own: Vec<&Value> = drc["findings"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|f| f["kind"] == "silk_overlap" && over_its_own_silk(f))
            .collect();
        assert!(
            own.is_empty(),
            "a reference over its own silkscreen: {own:?}"
        );
        assert_eq!(code, Some(0), "parity={parity}: drc: {drc}");
        assert_eq!(drc["verdict"], "pass", "drc: {drc}");
        assert_eq!(drc["rules"], "specification", "drc: {drc}");
        assert_eq!(drc["findings"], Value::Array(vec![]), "drc: {drc}");
    }
    let (code, text) = aethelgard(&[
        "check",
        "support",
        "--schematic",
        &sch,
        "--board",
        &board,
        "--spec",
        spec_arg,
    ]);
    let v = one(&text);
    assert_eq!(code, Some(0), "support: {v}");
    assert_eq!(v["findings"], Value::Array(vec![]), "support: {v}");
    let (code, text) = aethelgard(&["extract", "--board", &board, "--spec", spec_arg]);
    Ok((outline, code, one(&text)))
}

/// Whether a `silk_overlap` finding is a part's reference text against that
/// part's own silkscreen: its two items are one part's (KiCad names each
/// "<item> of <reference>", a graphic with " on <layer>" after it) and one is
/// the reference field.
fn over_its_own_silk(f: &Value) -> bool {
    let items: Vec<&str> = f["where"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|w| w["description"].as_str())
        .collect();
    let owner = |d: &str| {
        d.split_once(" of ")
            .map(|(_, r)| r.split(" on ").next().unwrap_or(r).to_owned())
    };
    items.len() == 2
        && items.iter().any(|d| d.starts_with("Reference field of "))
        && owner(items[0]).is_some()
        && owner(items[0]) == owner(items[1])
}

/// `extract`'s least slack, the declared bound less the computed one, over
/// every line, in picofarads.
fn least_slack_pf(x: &Value) -> f64 {
    x["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            let d = l["declared_femtofarads"].as_i64().unwrap();
            let c = l["c_bound_femtofarads"].as_i64().unwrap();
            (d - c) as f64 / 1000.0
        })
        .fold(f64::INFINITY, f64::min)
}

/// `AET-WO-1313` §3: the Sentinel-03 fixture, inside its declared
/// `board.max_outline_um` (100 x 100 mm) at four layers, with its connectors
/// on the left and right edges, passes `validate`, `generate`, `emit`, ERC,
/// DRC by the specification's rules with and without schematic parity and
/// `check support`, each with no finding. `extract` refuses it by its two
/// supply drop limits alone (`AET-WO-4310` (3), ruled D5): the ground split
/// that would pass them is the follow-up to `AET-WO-4413` (ruled D6), and
/// this test is renamed to what it pins until then.
///
/// `AET-WO-4423` A1: Sentinel-03 adopts that split and passes, so the refusal
/// is pinned on its board as it was before, frozen as
/// `fixtures/sentinel-03-unsplit.json`. The adopted board's every gate is
/// held by CI's `bench-package-s03` (`verify`) and its `extract` by
/// `via_ring_tier1`, against `ci/expect/sentinel-03.json`.
#[test]
fn the_sentinel_03_fixture_is_refused_by_its_two_drop_limits() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let base = std::env::temp_dir().join(format!("aet-1313-outline-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let spec_path = root().join(common::supply::UNSPLIT);
    let (outline, code, x) = bounded_gates(&spec_path, &base).unwrap();
    // `AET-WO-4310` (3), ruled D5 and 08:55Z: with the other domains'
    // currents in the ground copper charged, `extract` fails Sentinel-03's
    // two supply drop limits (a board question for Scotty), and nothing
    // else; every gate before it passes as before.
    assert_eq!(code, Some(1), "extract: {x}");
    assert_eq!(x["verdict"], "fail", "extract: {x}");
    let kinds: Vec<&str> = x["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["supply_drop_over_limit"; 2], "extract: {x}");
    eprintln!(
        "ANSWER 1313c-fixture outline {:.2} x {:.2} mm, least extract slack {:.1} pF",
        outline.0,
        outline.1,
        least_slack_pf(&x)
    );
    fs::remove_dir_all(&base).unwrap();
}

/// `AET-WO-1313c` §2, size samples: every reference of the Sentinel-03
/// fixture prefixed by 2, 6 or 8 characters (`common::rename::sized`, from
/// `1313b`'s `rename_len.py`). The `extract` margin is the geometry's, not
/// the method's (`1313b` §2.5), so no size is promised and no margin is
/// claimed: each sample either passes every gate, or is refused by name, by
/// `validate`, `generate` and `emit` before any board ([`bounded_gates`]),
/// or by `extract`, whose every finding names a line over its declared
/// bound; every other gate passes. Each sample's outcome, outline and least
/// slack go to stderr (`ANSWER 1313c-size`) for FEEDBACK.
///
/// `AET-WO-4423` A1 (Q1, ruled): on the adopted board no size of the fixture
/// places (1 to 12, its FEEDBACK), so the pass branch is carried by size 2
/// of the forward turn with the sense off ADC1 (`outline_tier1`'s variant),
/// which must pass every gate, DRC included, and `extract` with no finding.
///
/// `AET-WO-4423` A1b (Q2, ruled): size 1 of the same turn, which places and
/// put `Q_U4`'s reference over its own pin-1 mark until the emitter judged a
/// reference's descenders (F17), is a carrier too: every gate, DRC included
/// ([`bounded_gates`] names a reference over its own silkscreen first).
///
/// `AET-WO-4424` stage 2 (R92 and U32's sense net drawn): size 2 of the turn
/// no longer places (98.650 x 101.400 mm, `outline_tier1`), so size 1
/// carries the pass branch alone; size 2 is refused by name.
#[test]
fn each_size_sample_passes_every_gate_or_is_refused_by_name() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let base = std::env::temp_dir().join(format!("aet-1313c-size-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let fixture: Value = serde_json::from_str(
        &fs::read_to_string(root().join("examples/sentinel-03.json")).unwrap(),
    )
    .unwrap();
    // `outline_tier1`'s `turned(fixture, "forward")` with the sense off ADC1
    let mut forward = fixture.clone();
    forward["board"]["forward"] = serde_json::json!("top");
    for key in ["spi_devices", "i2c_devices"] {
        for d in forward[key].as_array_mut().unwrap() {
            if d["reference"] == "U5" {
                d["orientation"] = serde_json::json!({"x": "forward", "z": "up"});
            }
        }
    }
    let forward = common::sense::keep_off_adc1(forward);
    let samples = [
        ("1-forward", common::rename::sized(&forward, 1), true),
        ("2", common::rename::sized(&fixture, 2), false),
        ("6", common::rename::sized(&fixture, 6), false),
        ("8", common::rename::sized(&fixture, 8), false),
        ("2-forward", common::rename::sized(&forward, 2), false),
    ];
    for (len, v, carrier) in samples {
        let dir = base.join(format!("len-{len}"));
        fs::create_dir_all(&dir).unwrap();
        let spec_path = dir.join("sentinel-03.json");
        fs::write(&spec_path, serde_json::to_string_pretty(&v).unwrap()).unwrap();
        let gated = bounded_gates(&spec_path, &dir);
        if carrier {
            let x = &gated.as_ref().expect("the carrier passes every gate").2;
            assert_eq!(x["verdict"], "pass", "{len}: extract: {x}");
        }
        match gated {
            Err(kind) => eprintln!("ANSWER 1313c-size {len} refused {kind}"),
            Ok((outline, code, x)) => {
                let findings = x["findings"].as_array().unwrap();
                if x["verdict"] == "pass" {
                    assert_eq!(code, Some(0), "{len}: extract: {x}");
                    assert!(findings.is_empty(), "{len}: extract: {x}");
                } else {
                    assert_eq!(x["verdict"], "fail", "{len}: extract: {x}");
                    assert_eq!(code, Some(1), "{len}: extract: {x}");
                    assert!(!findings.is_empty(), "{len}: extract: {x}");
                    for f in findings {
                        assert_eq!(f["kind"], "capacitance_over_declared_bound", "{len}: {f}");
                    }
                }
                eprintln!(
                    "ANSWER 1313c-size {len} {} outline {:.2} x {:.2} mm, least extract slack {:.1} pF",
                    if findings.is_empty() {
                        "passes"
                    } else {
                        "refused by extract"
                    },
                    outline.0,
                    outline.1,
                    least_slack_pf(&x)
                );
            }
        }
    }
    fs::remove_dir_all(&base).unwrap();
}

/// `AET-WO-2306` §1.5: `verify` on `AET-WO-4600`'s motor driver (no I2C bus,
/// no SPI bus, no supply drop limit, so no identity read on the boot) with
/// its droop past BOR level 3. It passes, as before, and now says what judged
/// nothing: `extract`'s entry has `judged: 0` and `nothing_in_scope` with
/// `extract`'s reason; the droop's run has `observation_witness` with no
/// witnessed device; the table's `judged 0` rows are exactly `extract` and
/// its lines (`AET-WO-1610` (2), which removed `judged_nothing`). Every other
/// gate judged at least one item and says nothing more.
#[test]
fn verify_names_what_judged_nothing_on_the_motor_driver() {
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let base = common::verify::scratch("2306-driver");
    fs::copy(
        root().join("crates/aethelgard-cli/tests/fixtures/driver-judges-nothing.json"),
        base.join("spec.json"),
    )
    .unwrap();
    // `AET-WO-4600`'s `scenarios/driver/droop-bor3.json`, its `base` beside it.
    let droop = serde_json::json!({
        "schema_version": 7,
        "name": "droop-bor3",
        "base": "spec.json",
        "expect": "pass",
        "expect_findings": [],
        "expect_counts": {"brownout_reset": 1, "brownout_unrecovered": 0, "rail_below_tolerance": 1},
        // Planted from the undisturbed boot word (`AET-WO-2310`): this board's,
        // 17,150 ns, measured, so it lands at 1 ms as before.
        "overrides": [{"droop": {
            "domain": "VDD_3V3", "floor_millivolts": 2400, "from_boot_word_ns": 982_850,
            "fall_ns": 20000, "hold_ns": 200_000, "rise_ns": 20000,
            "source_milliohms": {"value": 500, "source": {"stimulus": "a test sag"}}, "load_milliamps": {"value": 100, "source": {"stimulus": "a test sag"}}
        }}],
    });
    fs::write(base.join("droop.json"), serde_json::to_vec(&droop).unwrap()).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
        .args(["verify", "--spec", "spec.json", "--scenarios", "droop.json"])
        .current_dir(&base)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let (code, stdout) = (out.status.code(), String::from_utf8(out.stdout).unwrap());
    let v = one(&stdout);
    let _ = fs::remove_dir_all(&base);
    assert_eq!(code, Some(0), "{v}");
    assert_eq!(
        v["verdict"], "pass",
        "a pass with nothing in scope stays a pass: {v}"
    );
    let gates = v["gates"].as_array().unwrap();
    for g in gates {
        assert_eq!(g["verdict"], "pass", "{g}");
        if g["gate"] == "extract" {
            assert_eq!(g["judged"], 0, "{g}");
            assert_eq!(g["nothing_in_scope"], true, "{g}");
            assert_eq!(
                g["nothing_in_scope_reason"],
                "no bounded line: the specification declares no I2C bus, no SPI bus and no supply domain with a drop limit",
                "{g}"
            );
        } else {
            assert!(g["judged"].as_u64() >= Some(1), "{g}");
            assert!(g.get("nothing_in_scope").is_none(), "{g}");
        }
    }
    assert_eq!(
        gates.iter().find(|g| g["gate"] == "campaign").unwrap()["judged"],
        1,
        "{v}"
    );
    let run = &v["campaign"][0];
    assert_eq!(
        (run["scenario"].as_str(), run["verdict"].as_str()),
        (Some("droop-bor3"), Some("pass")),
        "{run}"
    );
    assert_eq!(
        run["observation_witness"],
        serde_json::json!({
            "judged": 0,
            "nothing_in_scope": true,
            "nothing_in_scope_reason": "no witnessed device: the boot reads no modelled device's identity (an unmodelled one's is not witnessable), so each recovery is judged by the boot word alone"
        }),
        "{run}"
    );
    // `AET-WO-1610` (2): `judged_nothing` is gone. What judged nothing is
    // read from the table (`extract` and its lines, each `judged 0`, and
    // nothing else) and, for the droop, from the run's own
    // `observation_witness` above, which the table does not carry (D5).
    // `AET-WO-1609`: a gate that judged nothing is `judged 0` in the table,
    // listed, never omitted; its parts say why.
    assert!(v.get("judged_nothing").is_none(), "{v}");
    let rows = common::verify::ran(&v);
    let zero: Vec<&str> = rows
        .iter()
        .filter(|(_, s)| s == "judged 0")
        .map(|(n, _)| n.as_str())
        .collect();
    assert_eq!(zero, ["extract", "extract.lines"], "{rows:?}");
    assert_eq!(
        common::verify::row(&rows, "extract"),
        "judged 0",
        "{rows:?}"
    );
    assert_eq!(common::verify::row(&rows, "extract.lines"), "judged 0");
    assert_eq!(common::verify::row(&rows, "campaign"), "judged 1");
}

/// `AET-WO-1211b` §1.4: D1 (`AET-WO-1211a`'s DRV8876 fixture: PH/EN on TIM1,
/// nSLEEP, nFAULT, IPROPI on ADC3) generates, its firmware builds, and the
/// harnesses of what this work order adds prove: TIM1's part (the bridge's
/// inputs and its enable after `CEN`), the GPIO part (nFAULT's pull), and
/// ADC3's bring-up. Then the enable written before TIM1's `CEN` (a seeded
/// `BSRR` set of PA1, waking nSLEEP, in TIM1's start) fails the image's rule:
/// the oracle's, not the typestate's.
#[test]
fn d1_s_pin_device_generates_builds_and_proves() {
    let spec = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../aethelgard-ir/tests/fixtures/d1-drv8876.json");
    let (_, files) = generated(&spec, "drv8876-ph-en-board");
    let dir = std::env::temp_dir().join(format!("aet-1211b-d1-{}", std::process::id()));
    write_files(&dir, &files);
    let elf = dir.join("fw.elf");
    let (v, _) = build(&dir, &elf);
    assert_eq!(v["verdict"], "pass", "{v}");
    for harness in [
        "proofs::every_valid_sequence_tim1",
        "proofs::every_valid_sequence_gpio",
        "proofs::adc3_bring_up_is_in_order_and_bounded",
    ] {
        let v = prove(harness, &dir, harness, 0);
        assert_eq!(v["verdict"], "pass", "{v}");
    }
    let lib = dir.join("src/board.rs");
    let text = fs::read_to_string(&lib).unwrap();
    let cen = "        r.write(TOKEN, Block::Tim1, 0x00, 0x00000081); // CR1";
    assert_eq!(text.matches(cen).count(), 1);
    fs::write(
        &lib,
        text.replacen(
            cen,
            &format!("        r.write(TOKEN, Block::GpioA, 0x18, 0x00000002);\n{cen}"),
            1,
        ),
    )
    .unwrap();
    let v = prove(
        "d1 enable before CEN",
        &dir,
        "proofs::every_valid_sequence_tim1",
        1,
    );
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(v["verdict"], "fail");
    let messages: Vec<&str> = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["message"].as_str().unwrap())
        .collect();
    assert!(
        messages.contains(&"PA1, a bridge's enable, written before its inputs sat at their idle"),
        "{messages:?}"
    );
}

// ---------------------------------------------------------------- AET-WO-4411

/// The radio fixture: Sentinel-03 with an ESP32-C3-WROOM-02 on a UART of its
/// own.
const RADIO_SPEC: &str = "crates/aethelgard-cli/tests/fixtures/sentinel-03-radio.json";

/// `aethelgard <args>` from the repository root: its exit code and its one
/// line of JSON.
fn radio_run(args: &[&str]) -> (i32, Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_aethelgard"))
        .args(args)
        .current_dir(root())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    (
        out.status.code().unwrap(),
        serde_json::from_str(stdout.lines().last().unwrap_or("{}")).unwrap(),
    )
}

/// The fixture emitted into a fresh directory: (dir, board text).
fn radio_emitted(label: &str) -> (PathBuf, String) {
    let dir = std::env::temp_dir().join(format!("aet-4411-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let (code, v) = radio_run(&["emit", "--file", RADIO_SPEC, "--out", dir.to_str().unwrap()]);
    assert_eq!(code, 0, "{v}");
    let text = fs::read_to_string(dir.join("sentinel-03-radio.kicad_pcb")).unwrap();
    (dir, text)
}

/// `check drc` on `text` written beside the emitted schematic, with the
/// specification and schematic when `spec` is set.
fn radio_drc(dir: &Path, name: &str, text: &str, spec: bool) -> (i32, Value) {
    let board = dir.join(format!("{name}.kicad_pcb"));
    fs::write(&board, text).unwrap();
    let sch = dir.join("sentinel-03-radio.kicad_sch");
    let mut args = vec!["check", "drc", "--board", board.to_str().unwrap()];
    if spec {
        args.extend(["--spec", RADIO_SPEC, "--schematic", sch.to_str().unwrap()]);
    }
    radio_run(&args)
}

/// The module's footprint block in `text`, as (start, end) byte offsets.
fn radio_module(text: &str) -> (usize, usize) {
    let i = text
        .find("(footprint \"Aethelgard_RF:ESP32-C3-WROOM-02\"")
        .unwrap();
    let j = text[i + 1..]
        .find("\n\t(footprint ")
        .map_or(text.len(), |k| i + 1 + k);
    (i, j)
}

/// The board's outline moved `dy` mm at its top edge, written as KiCad
/// writes a number.
fn radio_outline_up(text: &str, dy: f64) -> String {
    let i = text.find("(gr_rect").unwrap();
    let s = text[i..].find("(start ").unwrap() + i + "(start ".len();
    let e = text[s..].find(')').unwrap() + s;
    let mut xy = text[s..e].split(' ');
    let (x, y): (f64, f64) = (
        xy.next().unwrap().parse().unwrap(),
        xy.next().unwrap().parse().unwrap(),
    );
    let moved = format!("{x} {}", ((y - dy) * 1e6).round() / 1e6);
    format!("{}{moved}{}", &text[..s], &text[e..])
}

/// The board's outline moved `dx` mm at its right edge.
fn radio_outline_right(text: &str, dx: f64) -> String {
    let i = text.find("(gr_rect").unwrap();
    let s = text[i..].find("(end ").unwrap() + i + "(end ".len();
    let e = text[s..].find(')').unwrap() + s;
    let mut xy = text[s..e].split(' ');
    let (x, y): (f64, f64) = (
        xy.next().unwrap().parse().unwrap(),
        xy.next().unwrap().parse().unwrap(),
    );
    let moved = format!("{} {y}", ((x + dx) * 1e6).round() / 1e6);
    format!("{}{moved}{}", &text[..s], &text[e..])
}

#[test]
fn the_radio_fixture_passes_erc_and_drc_and_judges_its_module() {
    let (dir, _) = radio_emitted("pass");
    let (code, erc) = radio_run(&[
        "check",
        "erc",
        "--schematic",
        dir.join("sentinel-03-radio.kicad_sch").to_str().unwrap(),
    ]);
    assert_eq!((code, &erc["verdict"]), (0, &Value::from("pass")), "{erc}");
    let board = fs::read_to_string(dir.join("sentinel-03-radio.kicad_pcb")).unwrap();
    let (code, drc) = radio_drc(&dir, "pass", &board, true);
    assert_eq!((code, &drc["verdict"]), (0, &Value::from("pass")), "{drc}");
    let ran = drc["ran"].as_array().unwrap();
    assert!(
        ran.iter()
            .any(|r| r["gate"] == "drc.radio" && r["judged"] == 1),
        "{ran:?}"
    );
}

/// Each planted board is refused by `check drc --spec`, by name, from the
/// module's row (never its footprint's own zones): the module moved off the
/// edge, the board grown past the antenna, its UART pads swapped, its
/// footprint turned.
#[test]
fn radio_planted_boards_are_refused_by_name() {
    let (dir, text) = radio_emitted("planted");
    let (i, j) = radio_module(&text);
    let fp = &text[i..j];
    let at = fp.find("(at ").unwrap();
    let close = fp[at..].find(')').unwrap() + at;
    let xy: Vec<f64> = fp[at + 4..close]
        .split(' ')
        .map(|v| v.parse().unwrap())
        .collect();
    let with_at = |s: String| {
        format!(
            "{}{}{}",
            &text[..i],
            fp[..at].to_owned() + &s + &fp[close + 1..],
            &text[j..]
        )
    };
    let cases = [
        (
            "inward",
            with_at(format!("(at {} {})", xy[0], xy[1] + 10.0)),
            "RadioAntennaOnBoard",
        ),
        // The top edge 3 mm up: half the 6 mm antenna area on the board,
        // inside the declared bound (Sentinel-03 is 96.6 mm tall with the
        // module, `AET-WO-4411`; 10 mm would trip `OutlineExceedsBound` first).
        (
            "outline-up",
            radio_outline_up(&text, 3.0),
            "RadioAntennaOnBoard",
        ),
        // Review M2: the board widened 1 mm right, so the feed side is past
        // the row's 3 mm from the edge (inside the declared bound).
        (
            "mid-edge",
            radio_outline_right(&text, 1.0),
            "RadioNotAtCorner",
        ),
        (
            "turned",
            with_at(format!("(at {} {} 180)", xy[0], xy[1])),
            "RadioFootprintWrong",
        ),
        (
            "swapped",
            {
                let p11 = fp.find("(pad \"11\"").unwrap();
                let p12 = fp.find("(pad \"12\"").unwrap();
                let swapped = fp[..p11].to_owned()
                    + &fp[p11..p12].replace("/WIFI_TX", "/WIFI_RX")
                    + &fp[p12..].replacen("/WIFI_RX", "/WIFI_TX", 1);
                format!("{}{swapped}{}", &text[..i], &text[j..])
            },
            "RadioUartMiswired",
        ),
    ];
    for (name, board, kind) in cases {
        let (code, v) = radio_drc(&dir, name, &board, true);
        assert_eq!(code, 3, "{name}: {v}");
        assert_eq!(v["error"]["kind"], kind, "{name}: {v}");
        assert_eq!(v["error"]["id"], "U30", "{name}: {v}");
    }
}

/// D4: with the board grown past the antenna and no `--spec` (so the radio
/// judge does not stop first), KiCad finds a track in the module's keepout
/// on each of the four copper layers: the footprint carries one zone per
/// layer.
#[test]
fn a_track_in_the_antenna_keepout_is_found_on_every_copper_layer() {
    let (dir, text) = radio_emitted("keepout");
    let (i, j) = radio_module(&text);
    let fp = &text[i..j];
    let at = fp.find("(at ").unwrap();
    let close = fp[at..].find(')').unwrap() + at;
    let xy: Vec<f64> = fp[at + 4..close]
        .split(' ')
        .map(|v| v.parse().unwrap())
        .collect();
    // Across the antenna area, 3 mm inside it from the antenna edge; each
    // coordinate at KiCad's six decimals (a float's shortest form can carry
    // more, which the strict reader refuses)
    let y = format!("{:.6}", xy[1] - 10.1);
    let tracks: String = ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"]
        .iter()
        .enumerate()
        .map(|(n, l)| {
            format!(
                "\t(segment (start {:.6} {y}) (end {:.6} {y}) (width 0.25) (layer \"{l}\") (net \"GND\") (uuid \"4411aaaa-0000-4000-8000-00000000000{n}\"))\n",
                xy[0] - 5.0,
                xy[0] + 5.0
            )
        })
        .collect();
    let grown = radio_outline_up(&text, 10.0);
    let end = grown.rfind(')').unwrap();
    let board = format!("{}{tracks}{}", &grown[..end], &grown[end..]);
    let (code, v) = radio_drc(&dir, "keepout", &board, false);
    assert_eq!(code, 1, "{v}");
    let mut layers: Vec<String> = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["kind"] == "items_not_allowed")
        .flat_map(|f| f["where"].as_array().unwrap().iter())
        .filter_map(|w| w["description"].as_str())
        .filter_map(|d| {
            d.split(" on ")
                .nth(1)
                .map(|l| l.split(',').next().unwrap().to_owned())
        })
        .collect();
    layers.sort();
    layers.dedup();
    assert_eq!(layers, ["B.Cu", "F.Cu", "In1.Cu", "In2.Cu"], "{v}");
}
