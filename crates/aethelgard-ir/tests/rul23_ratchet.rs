//! `RUL-23`'s ratchet (`AET-WO-5102`, `roadmap.md` 1590), counting items by
//! span (`AET-WO-5101` Q4, F7): no item in a neutral module gains an ST-token
//! line, and no new item holds one, against the committed baseline
//! `tests/rul23-baseline.tsv`. A lower count passes and is printed; the
//! baseline is rewritten only by `AET_RUL23_WRITE=1`, so a reviewer sees every
//! change to it. Reads the repository at run time; excluded from the package.

mod rul23;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use rul23::{compare, count_file, count_tree, holds_token, is_token, parse, render, sources};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn baseline_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/rul23-baseline.tsv")
}

#[test]
fn no_neutral_item_gains_an_st_token() {
    let now = count_tree(&repo());
    if std::env::var("AET_RUL23_WRITE").as_deref() == Ok("1") {
        std::fs::write(baseline_path(), render(&now)).unwrap();
        return;
    }
    let baseline = parse(&std::fs::read_to_string(baseline_path()).unwrap());
    let (rose, fell) = compare(&now, &baseline);
    for f in &fell {
        eprintln!("RUL-23 ratchet, lower than the baseline (rewrite it to lock in): {f}");
    }
    assert!(
        rose.is_empty(),
        "RUL-23: a new ST fact belongs in a family place, never a neutral one \
         (architecture.md RUL-23 (1)-(3)); these rose or are new:\n{}",
        rose.join("\n")
    );
}

/// A copy of the scope's sources under a fresh directory, for plants: the
/// committed tree is never edited.
fn copy_tree(tag: &str) -> PathBuf {
    let to = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("rul23-{tag}"));
    let _ = std::fs::remove_dir_all(&to);
    for p in sources(&repo()) {
        let dst = to.join(&p);
        std::fs::create_dir_all(dst.parent().unwrap()).unwrap();
        std::fs::copy(repo().join(&p), &dst).unwrap();
    }
    to
}

fn rose_after(tag: &str, plant: impl FnOnce(&Path)) -> Vec<String> {
    let root = copy_tree(tag);
    let before = count_tree(&root);
    plant(&root);
    let (rose, _) = compare(&count_tree(&root), &before);
    rose
}

fn append(root: &Path, path: &str, text: &str) {
    let p = root.join(path);
    let mut s = std::fs::read_to_string(&p).unwrap();
    s.push_str(text);
    std::fs::write(p, s).unwrap();
}

#[test]
fn a_planted_token_in_a_new_item_fails() {
    let rose = rose_after("new-item", |r| {
        append(
            r,
            "crates/aethelgard-twin/src/lib.rs",
            "\npub const PLANTED_ADDRESS: u32 = 0x5802_4400; // RCC\n",
        );
    });
    assert!(
        rose.iter()
            .any(|l| l.contains("const PLANTED_ADDRESS") && l.contains("new")),
        "{rose:?}"
    );
}

#[test]
fn a_planted_token_raising_an_existing_item_fails() {
    let rose = rose_after("raise", |r| {
        let p = r.join("crates/aethelgard-ir/src/solve.rs");
        let s = std::fs::read_to_string(&p).unwrap();
        let at = s.find("pub fn reserved_pins(").unwrap();
        let s = format!("{}/// Planted: the RCC's PLL1.\n{}", &s[..at], &s[at..]);
        std::fs::write(p, s).unwrap();
    });
    assert!(
        rose.iter()
            .any(|l| l.contains("solve.rs\tfn reserved_pins\t") && l.contains("->")),
        "{rose:?}"
    );
}

#[test]
fn a_planted_token_in_a_new_file_fails() {
    let rose = rose_after("new-file", |r| {
        std::fs::write(
            r.join("crates/aethelgard-chaos/src/planted.rs"),
            "//! Planted: the H753's GPIOA at 0x58020000.\n",
        )
        .unwrap();
    });
    assert!(
        rose.iter()
            .any(|l| l.starts_with("crates/aethelgard-chaos/src/planted.rs\t<file>")),
        "{rose:?}"
    );
}

#[test]
fn a_token_in_a_string_a_comment_or_a_nested_fn_counts() {
    let c = count_file(
        "fn outer() {\n    let s = \"MODER\";\n    // ospeedr\n    fn inner() { let _ = 3; } // PA13\n}\n",
    );
    assert_eq!(c, BTreeMap::from([("fn outer".to_owned(), 3)]));
}

#[test]
fn a_token_in_a_cfg_test_module_does_not_count() {
    let c = count_file(
        "pub fn a() {}\n\n#[cfg(test)]\nmod tests {\n    const X: &str = \"STM32H753ZITx\";\n    fn t() { let _ = \"PA13\"; }\n}\n",
    );
    assert!(c.is_empty(), "{c:?}");
    let c = count_file("#[cfg(test)]\n#[allow(unused)]\npub(crate) mod t {\n    // RCC\n}\n");
    assert!(c.is_empty(), "{c:?}");
}

#[test]
fn keys_hold_no_line_numbers_and_number_repeats() {
    let text = "impl A {\n    fn f() {} // rcc\n}\n\nimpl A {\n    fn f() {} // rcc\n}\n";
    let c = count_file(text);
    assert_eq!(
        c,
        BTreeMap::from([
            ("impl A :: fn f".to_owned(), 1),
            ("impl A #2 :: fn f".to_owned(), 1),
        ])
    );
    let moved = count_file(&format!("\n\n\n{text}"));
    assert_eq!(c, moved);
}

#[test]
fn leading_docs_go_to_their_item_and_file_docs_to_the_file() {
    let c = count_file("//! The H7's file.\n\n/// RM0433 p. 1.\n#[derive(Debug)]\npub struct S;\n");
    assert_eq!(
        c,
        BTreeMap::from([("<file>".to_owned(), 1), ("struct S".to_owned(), 1)])
    );
}

/// `places.sh`'s `TOK`, alternative by alternative: whole runs only, any case.
#[test]
fn the_token_matcher_is_places_sh_s_pattern() {
    for t in [
        "stm32h753zitx",
        "stm32",
        "h7",
        "h753",
        "rm0433",
        "ds12117",
        "es0392",
        "an5293",
        "rcc",
        "moder",
        "ospeedr",
        "pupdr",
        "afr",
        "afrl",
        "afrh",
        "bsrr",
        "idr",
        "odr",
        "dmamux",
        "dmamux1",
        "exti",
        "pwr",
        "syscfg",
        "bor_lev",
        "vos",
        "vos1",
        "timingr",
        "brr",
        "af0",
        "af15",
        "pa0",
        "pa15",
        "pk9",
        "hse",
        "hsi",
        "csi",
        "lse",
        "pll",
        "pll1",
        "pll1q",
        "pllq",
        "nucleo",
        "chibios",
        "hwdef",
        "cmsis",
        "svd",
        "ldo",
        "smps",
        "bor",
        "ft",
        "fta",
        "tt",
        "ttb",
        "optsr",
        "ccmr",
        "ccmr1",
        "ccmr2",
        "ccer",
        "bdtr",
        "psc",
        "0x58024400",
        "0x40013000",
    ] {
        assert!(is_token(t), "{t}");
    }
    for t in [
        "stm32_x",
        "h7_",
        "an529",
        "an52931",
        "af123",
        "pa16",
        "pl0",
        "pa",
        "pll12",
        "pllqq",
        "vos12",
        "ftab",
        "0x5802440",
        "0x580244000",
        "0x6000_0000",
        "rccx",
        "border",
        "svdhal",
        "x_rcc",
        "hsex",
    ] {
        assert!(!is_token(t), "{t}");
    }
    assert!(holds_token("let x = RCC.cr;"));
    assert!(holds_token("    // see PA13 and"));
    assert!(holds_token("\"stm32h7.repl\""));
    assert!(holds_token("load nucleo_h753zi.repl"));
    assert!(!holds_token("let b = border_width; // svd_hal"));
    assert!(!holds_token("x.replace(y)"));
}
