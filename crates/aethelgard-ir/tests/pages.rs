//! `AET-WO-1219` F1's page guard (`AET-WO-5102`, `roadmap.md` 1352): every
//! document citation of the IR's held data names a page, in its own text or
//! in the sidecar `data/pages.tsv` (ruled (R2): never in a `source` string).
//!
//! The finder, by hand (no regex, no `1219` reader):
//! - every JSON object with a string `document` in the held tables whose
//!   text holds no `p. N` / `pp. N`, keyed `row|file|document|section[..60]`;
//! - every IR `const`/`static` whose `///` block names a document (`1219`'s
//!   `DOC` list) with no page, keyed `H:module:NAME`.
//!
//! It cannot see held data cited by no document at all: `1219`'s rows chosen
//! by class are kept by requiring that every sidecar id still exists. A page
//! of `?` with its document named passes, and the `?` rows are ratcheted
//! (ruled 2026-12-25T08:05Z). Reads the repository at run time; excluded
//! from the package.

mod rul23;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// The `?` rows the sidecar may hold; a new unresolved citation fails, a
/// resolved one passes and prints (ruled 08:05Z).
const UNRESOLVED: usize = 7;

/// `5101`'s class V (`spike/5101/overrides.tsv`): an engine name, not held
/// data, so no page.
const NOT_HELD: &str = "not held data (V)";

const TABLES: [&str; 4] = [
    "parts.json",
    "power-parts.json",
    "output-speeds.json",
    "radio-parts.json",
];

fn ir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// `1219`'s `PAGE`: `p.` or `pp.` at a word start, spaces, a digit.
fn has_page(s: &str) -> bool {
    let b = s.as_bytes();
    (0..b.len()).any(|i| {
        let start = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
        let rest = &b[i..];
        let after = if rest.starts_with(b"pp.") {
            3
        } else if rest.starts_with(b"p.") {
            2
        } else {
            return false;
        };
        start && {
            let mut k = i + after;
            while k < b.len() && b[k].is_ascii_whitespace() {
                k += 1;
            }
            k < b.len() && b[k].is_ascii_digit()
        }
    })
}

/// `1219`'s `DOC`: every document name in `s`, in order, once each.
fn documents(s: &str) -> Vec<String> {
    let b = s.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let rest = &b[i..];
        let mut end = None;
        for p in [&b"DS"[..], b"RM", b"AN", b"ES", b"UM", b"DB"] {
            if rest.starts_with(p) {
                let mut k = 2 + usize::from(rest.get(2) == Some(&b'-'));
                let d = rest[k..]
                    .iter()
                    .take(5)
                    .take_while(|c| c.is_ascii_digit())
                    .count();
                if d >= 3 {
                    k += d;
                    end = Some(k);
                }
            }
        }
        for p in [&b"SNVS"[..], b"SBVS", b"SLVS", b"SCES", b"SLLS", b"JESD"] {
            if end.is_none() && rest.starts_with(p) {
                let w = rest[4..].iter().take_while(|c| word(**c)).count();
                if w > 0 {
                    end = Some(4 + w);
                }
            }
        }
        if end.is_none() && rest.starts_with(b"IPC-") {
            let d = rest[4..].iter().take_while(|c| c.is_ascii_digit()).count();
            if d > 0 {
                end = Some(4 + d + rest[4 + d..].iter().take_while(|c| word(**c)).count());
            }
        }
        match end {
            Some(e) => {
                let d = String::from_utf8_lossy(&rest[..e]).into_owned();
                if !out.contains(&d) {
                    out.push(d);
                }
                i += e;
            }
            None => i += 1,
        }
    }
    out
}

/// Every citation object in a held table: its `row|…` key, its own text (no
/// nested citation's), and its `sha256` (the object's, or the table's
/// `documents` entry's).
fn rows(ir: &Path) -> Vec<(String, String, Option<String>)> {
    fn walk(v: &Value, f: &str, docs: &Value, out: &mut Vec<(String, String, Option<String>)>) {
        match v {
            Value::Object(m) => {
                if let Some(d) = m.get("document").filter(|d| !d.is_string()) {
                    out.push((format!("row|{f}|{d}|<not a string>"), String::new(), None));
                }
                if let Some(Value::String(d)) = m.get("document") {
                    let section: String = m
                        .get("section")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .chars()
                        .take(60)
                        .collect::<String>()
                        .replace('\t', " ");
                    let sha = m
                        .get("sha256")
                        .or_else(|| docs.get(d).and_then(|e| e.get("sha256")))
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                    out.push((
                        format!("row|{f}|{d}|{section}"),
                        // its own text, never a nested citation's
                        m.values()
                            .filter(|x| !x.is_object() && !x.is_array())
                            .map(Value::to_string)
                            .collect::<Vec<_>>()
                            .join(" "),
                        sha,
                    ));
                }
                for x in m.values() {
                    walk(x, f, docs, out);
                }
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, f, docs, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for f in TABLES {
        let v: Value =
            serde_json::from_str(&std::fs::read_to_string(ir.join("data").join(f)).unwrap())
                .unwrap();
        walk(&v, f, v.get("documents").unwrap_or(&Value::Null), &mut out);
    }
    out
}

/// One IR source item: its `H:` id, whether its `///` block and its own
/// lines name a page, and the documents they name.
struct SourceItem {
    id: String,
    text: String,
    paged: bool,
    documents: Vec<String>,
}

/// Every non-test `const`/`static` of the IR's sources, by module.
fn source_items(ir: &Path) -> Vec<SourceItem> {
    let mut out = Vec::new();
    let mut files: Vec<PathBuf> = std::fs::read_dir(ir.join("src"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    for p in files {
        let stem = p.file_stem().unwrap().to_string_lossy().into_owned();
        if stem == "tests" || stem == "test" {
            continue;
        }
        let text = std::fs::read_to_string(&p).unwrap();
        let clean = rul23::strip(&text);
        let tests: Vec<(usize, usize)> = rul23::items(&clean)
            .into_iter()
            .filter(|i| i.test)
            .map(|i| (i.start, i.end))
            .collect();
        let lines: Vec<&str> = text.split('\n').collect();
        let mut offset = 0;
        for (n, line) in lines.iter().enumerate() {
            let here = offset;
            offset += line.chars().count() + 1;
            if tests.iter().any(|(a, b)| *a <= here && here <= *b) {
                continue;
            }
            let Some(name) = const_name(line) else {
                continue;
            };
            let mut block = Vec::new();
            let mut j = n;
            while j > 0 && {
                let t = lines[j - 1].trim_start();
                (t.starts_with("//") && !t.starts_with("//!")) || t.starts_with("#[")
            } {
                block.push(lines[j - 1]);
                j -= 1;
            }
            let mut k = n;
            while k < lines.len()
                && !lines[k]
                    .split(" //")
                    .next()
                    .unwrap_or("")
                    .trim_end()
                    .ends_with(';')
            {
                k += 1;
            }
            block.extend(&lines[n..=k.min(lines.len() - 1)]);
            let blob = block.join(" ");
            out.push(SourceItem {
                id: format!("H:{stem}:{name}"),
                paged: has_page(&blob),
                documents: documents(&blob),
                text: blob,
            });
        }
    }
    out
}

/// `NAME` of a line `[pub[(…)]] const|static NAME:`.
fn const_name(line: &str) -> Option<&str> {
    let mut t = line.trim_start();
    if let Some(r) = t.strip_prefix("pub") {
        t = r
            .strip_prefix(|c| c == ' ')
            .map_or_else(|| r.split_once(") ").map_or(r, |(_, x)| x), |x| x);
    }
    let t = t
        .strip_prefix("const ")
        .or_else(|| t.strip_prefix("static mut "))
        .or_else(|| t.strip_prefix("static "))?
        .trim_start();
    let end = t.find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))?;
    (end > 0 && t[end..].trim_start().starts_with(':')).then(|| &t[..end])
}

#[derive(Debug, Clone, PartialEq)]
struct Row {
    id: String,
    document: String,
    sha256: String,
    page: String,
}

fn sidecar(text: &str) -> Vec<Row> {
    let mut lines = text.lines();
    assert_eq!(
        lines.next(),
        Some("id\tdocument\tsha256\tpage\tmethod"),
        "data/pages.tsv's header"
    );
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 5, "a pages.tsv row of five columns: {l}");
            Row {
                id: f[0].into(),
                document: f[1].into(),
                sha256: f[2].into(),
                page: f[3].into(),
            }
        })
        .collect()
}

/// Every way the IR at `ir` and the sidecar `side` disagree, and the number
/// of `?` rows.
fn judge(ir: &Path, side: &[Row]) -> (Vec<String>, usize) {
    let mut fail = Vec::new();
    let by_id: BTreeMap<&str, &Row> = side.iter().map(|r| (r.id.as_str(), r)).collect();
    if by_id.len() != side.len() {
        fail.push("a sidecar id is listed twice".to_owned());
    }
    let table = rows(ir);
    let items = source_items(ir);
    // the finder: each page-less citation has a sidecar row, and its own id
    // (one citation repeated on several rows is one id; two texts are not)
    let mut text_of: BTreeMap<&str, &str> = BTreeMap::new();
    for (id, text, _) in table.iter().filter(|(_, t, _)| !has_page(t)) {
        if text_of
            .insert(id.as_str(), text.as_str())
            .is_some_and(|t| t != text)
        {
            fail.push(format!("two page-less citations share one id: {id}"));
        }
    }
    // a citation that names its own page and keeps a sidecar row: the row
    // names that page (the W25Q64JV 9.2 row, ruled 08:05Z)
    let own: BTreeMap<&str, &str> = table
        .iter()
        .map(|(i, t, _)| (i.as_str(), t.as_str()))
        .chain(items.iter().map(|i| (i.id.as_str(), i.text.as_str())))
        .filter(|(_, t)| has_page(t))
        .collect();
    for r in side {
        if own.get(r.id.as_str()).is_some_and(|t| !t.contains(&r.page)) {
            fail.push(format!(
                "a sidecar row whose page is not the one its citation now names: {}",
                r.id
            ));
        }
    }
    for (id, text, _) in &table {
        let paged = has_page(text);
        if !paged && !by_id.contains_key(id.as_str()) {
            fail.push(format!(
                "a page-less row citation with no sidecar row: {id}"
            ));
        }
    }
    for it in &items {
        if !it.documents.is_empty() && !it.paged && !by_id.contains_key(it.id.as_str()) {
            fail.push(format!(
                "a source item citing {} with no page and no sidecar row: {}",
                it.documents.join(", "),
                it.id
            ));
        }
    }
    // each sidecar row still names a citation, and names a page
    let row_ids: BTreeMap<&str, &Option<String>> =
        table.iter().map(|(i, _, s)| (i.as_str(), s)).collect();
    let item_docs: BTreeMap<&str, &[String]> = items
        .iter()
        .map(|i| (i.id.as_str(), i.documents.as_slice()))
        .collect();
    let mut unresolved = 0;
    let mut sha_of: BTreeMap<&str, &str> = BTreeMap::new();
    for r in side {
        let exists = if r.id.starts_with("row|") {
            row_ids.contains_key(r.id.as_str())
        } else {
            item_docs.contains_key(r.id.as_str())
        };
        if !exists {
            fail.push(format!("a sidecar row whose id no longer exists: {}", r.id));
        }
        // a row is resolved in a document its citation names (#531): a table
        // row's own document; for an item whose block cites documents, one or
        // more of them and no other (the 22 class-chosen ids cite none)
        let named = match r.id.strip_prefix("row|") {
            Some(_) => r.id.split('|').nth(2) == Some(r.document.as_str()),
            None => item_docs.get(r.id.as_str()).is_none_or(|ds| {
                let named = documents(&r.document);
                ds.is_empty() || (!named.is_empty() && named.iter().all(|d| ds.contains(d)))
            }),
        };
        if !named {
            fail.push(format!(
                "a sidecar row resolved in a document its citation does not name: {} ({})",
                r.id, r.document
            ));
        }
        if r.page.trim().is_empty() {
            fail.push(format!("a sidecar row with no page: {}", r.id));
        } else if !(r.page == "?" || r.page == NOT_HELD || has_page(&r.page)) {
            fail.push(format!(
                "a sidecar page that is neither a page, `?` nor `{NOT_HELD}`: {}",
                r.id
            ));
        }
        if r.page == "?" {
            unresolved += 1;
            if r.document.trim().is_empty() || r.document == "?" {
                fail.push(format!("a `?` page with no document named: {}", r.id));
            }
        }
        let hex = r.sha256.len() == 64 && r.sha256.bytes().all(|c| c.is_ascii_hexdigit());
        if !(hex || r.sha256 == "?") {
            fail.push(format!(
                "a sha256 that is neither 64 hex digits nor `?`: {}",
                r.id
            ));
        }
        // the same document, the same bytes; and a row resolved in its own
        // table's document carries that document's sha256
        if hex {
            match sha_of.insert(r.document.as_str(), r.sha256.as_str()) {
                Some(s) if s != r.sha256 => fail.push(format!(
                    "two sha256s for `{}`: {s} and {} ({})",
                    r.document, r.sha256, r.id
                )),
                _ => {}
            }
        }
        if let Some(Some(own)) = row_ids.get(r.id.as_str()) {
            let doc = r.id.split('|').nth(2).unwrap_or("");
            if r.document == doc && r.sha256 != *own {
                fail.push(format!(
                    "a row resolved in its own document with another document's sha256: {} ({} is not the table's {own})",
                    r.id, r.sha256
                ));
            }
        }
    }
    if unresolved > UNRESOLVED {
        fail.push(format!(
            "{unresolved} `?` pages, more than the {UNRESOLVED} held: resolve a page, never from memory"
        ));
    }
    (fail, unresolved)
}

#[test]
fn every_held_citation_names_a_page() {
    let side = sidecar(&std::fs::read_to_string(ir().join("data/pages.tsv")).unwrap());
    let (fail, unresolved) = judge(&ir(), &side);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
    if unresolved < UNRESOLVED {
        eprintln!(
            "pages.tsv: {unresolved} `?` pages, below {UNRESOLVED}; lower UNRESOLVED to lock it in"
        );
    }
}

fn committed() -> Vec<Row> {
    sidecar(&std::fs::read_to_string(ir().join("data/pages.tsv")).unwrap())
}

#[test]
fn a_removed_sidecar_row_fails() {
    let mut side = committed();
    let at = side.iter().position(|r| r.id.starts_with("row|")).unwrap();
    let gone = side.remove(at);
    let (fail, _) = judge(&ir(), &side);
    assert!(fail.iter().any(|f| f.contains(&gone.id)), "{fail:?}");
    let mut side = committed();
    let at = side.iter().position(|r| r.page == "?").unwrap();
    let gone = side.remove(at);
    let (fail, _) = judge(&ir(), &side);
    assert!(fail.iter().any(|f| f.contains(&gone.id)), "{fail:?}");
}

#[test]
fn a_row_whose_id_no_longer_exists_fails() {
    for id in [
        "H:solve:NO_SUCH_ITEM",
        "row|parts.json|No Such Document|1.1",
    ] {
        let mut side = committed();
        side[0].id = id.into();
        let (fail, _) = judge(&ir(), &side);
        assert!(
            fail.iter().any(|f| f.starts_with("a sidecar row whose id no longer exists") && f.contains(id)),
            "{fail:?}"
        );
    }
}

#[test]
fn a_row_with_no_page_fails() {
    let mut side = committed();
    side[0].page = String::new();
    let (fail, _) = judge(&ir(), &side);
    assert!(
        fail.iter()
            .any(|f| f.starts_with("a sidecar row with no page")),
        "{fail:?}"
    );
    let mut side = committed();
    let q = side.iter().position(|r| r.page == "?").unwrap();
    side[q].document = "?".into();
    let (fail, _) = judge(&ir(), &side);
    assert!(
        fail.iter()
            .any(|f| f.starts_with("a `?` page with no document")),
        "{fail:?}"
    );
}

#[test]
fn a_new_unresolved_row_is_counted() {
    let mut side = committed();
    let at = side.iter().position(|r| r.page.starts_with("p")).unwrap();
    side[at].page = "?".into();
    let (fail, unresolved) = judge(&ir(), &side);
    assert_eq!(unresolved, UNRESOLVED + 1);
    assert!(fail.iter().any(|f| f.contains("more than the")), "{fail:?}");
}

#[test]
fn a_row_moved_to_another_document_fails() {
    // the #531 review's probe: the W25Q64JV row moved to RM0433, with
    // RM0433's sha256, so no sha256 check sees it
    let mut side = committed();
    let rm = side
        .iter()
        .find(|r| r.document == "STMicroelectronics RM0433 Rev 9" && r.sha256 != "?")
        .unwrap()
        .clone();
    let w = side
        .iter()
        .position(|r| r.id.starts_with("row|parts.json|Winbond W25Q64JV|6.1"))
        .unwrap();
    side[w].document = rm.document.clone();
    side[w].sha256 = rm.sha256.clone();
    let (fail, _) = judge(&ir(), &side);
    assert_eq!(
        fail,
        [format!(
            "a sidecar row resolved in a document its citation does not name: {} ({})",
            side[w].id, rm.document
        )]
    );
    // an item that cites DS12117 alone, moved to RM0433
    let mut side = committed();
    let b = side
        .iter()
        .position(|r| r.id == "H:solve:I2C_AF_MIN_NS")
        .unwrap();
    side[b].document = rm.document.clone();
    side[b].sha256 = rm.sha256.clone();
    let (fail, _) = judge(&ir(), &side);
    assert_eq!(
        fail,
        [format!(
            "a sidecar row resolved in a document its citation does not name: {} ({})",
            side[b].id, rm.document
        )]
    );
    // an item that cites a document, resolved in none
    side[b].document = "none: planted".to_owned();
    side[b].sha256 = "?".to_owned();
    let (fail, _) = judge(&ir(), &side);
    assert!(
        fail.iter().any(|f| f.starts_with(
            "a sidecar row resolved in a document its citation does not name: H:solve:I2C_AF_MIN_NS"
        )),
        "{fail:?}"
    );
}

#[test]
fn a_row_with_a_page_for_the_wrong_document_fails() {
    // an RM0433 row carrying DS12117's bytes
    let mut side = committed();
    let ds = side
        .iter()
        .find(|r| r.document.contains("DS12117 Rev 10"))
        .unwrap()
        .sha256
        .clone();
    let rm = side
        .iter()
        .position(|r| r.document.contains("RM0433 Rev 9"))
        .unwrap();
    side[rm].sha256 = ds;
    let (fail, _) = judge(&ir(), &side);
    assert!(
        fail.iter().any(|f| f.starts_with("two sha256s")),
        "{fail:?}"
    );
    // a row resolved in its own table's document, with another sha256
    let mut side = committed();
    let own = side
        .iter()
        .position(|r| {
            r.id.starts_with("row|parts.json|")
                && r.sha256 != "?"
                && r.id.split('|').nth(2) == Some(r.document.as_str())
        })
        .unwrap();
    side[own].sha256 = "0".repeat(64);
    let (fail, _) = judge(&ir(), &side);
    assert!(
        fail.iter()
            .any(|f| f.starts_with("a row resolved in its own document")),
        "{fail:?}"
    );
}

/// A copy of the IR's `src` and `data`, for plants.
fn copy_ir(tag: &str) -> PathBuf {
    let to = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("pages-{tag}"));
    let _ = std::fs::remove_dir_all(&to);
    for d in ["src", "data"] {
        std::fs::create_dir_all(to.join(d)).unwrap();
        for e in std::fs::read_dir(ir().join(d)).unwrap() {
            let p = e.unwrap().path();
            if p.is_file() {
                std::fs::copy(&p, to.join(d).join(p.file_name().unwrap())).unwrap();
            }
        }
    }
    to
}

#[test]
fn a_planted_citation_with_no_page_is_found() {
    let root = copy_ir("plant-item");
    let p = root.join("src/solve.rs");
    let mut s = std::fs::read_to_string(&p).unwrap();
    s.push_str("\n/// The planted floor (RM0433 §6.4).\npub const PLANTED_FLOOR: u32 = 1;\n");
    std::fs::write(&p, s).unwrap();
    let (fail, _) = judge(&root, &committed());
    assert!(
        fail.iter()
            .any(|f| f.contains("H:solve:PLANTED_FLOOR") && f.contains("RM0433")),
        "{fail:?}"
    );
    // with a page, it needs no row
    let mut s = std::fs::read_to_string(&p).unwrap();
    s = s.replace("(RM0433 §6.4)", "(RM0433 §6.4, p. 241)");
    std::fs::write(&p, s).unwrap();
    let (fail, _) = judge(&root, &committed());
    assert!(fail.is_empty(), "{fail:?}");

    let root = copy_ir("plant-row");
    let p = root.join("data/parts.json");
    let s = std::fs::read_to_string(&p).unwrap().replacen(
        "\"section\": \"6.2 (SDO to GND 0x76, to VDDIO 0x77)\"",
        "\"section\": \"6.3 planted, no page\"",
        1,
    );
    std::fs::write(&p, s).unwrap();
    let (fail, _) = judge(&root, &committed());
    assert!(
        fail.iter().any(
            |f| f.starts_with("a page-less row citation with no sidecar row")
                && f.contains("6.3 planted")
        ),
        "{fail:?}"
    );
}

#[test]
fn the_finder_reads_1219s_patterns() {
    assert!(has_page("RM0433 p. 214"));
    assert!(has_page("pp.64-88"));
    assert!(!has_page("step 4, sec. 3"));
    assert!(!has_page("app. 2"));
    assert_eq!(
        documents("DS12117 Rev 10 and RM0433, UM10204"),
        ["DS12117", "RM0433", "UM10204"]
    );
    assert_eq!(
        documents("DS-009 and IPC-4101B, SNVSAN3F"),
        ["DS-009", "IPC-4101B", "SNVSAN3F"]
    );
    assert!(documents("the AN12 and DS12 docs").is_empty());
    assert_eq!(
        const_name("pub(crate) const RESERVED_PINS: [&str; 4] = ["),
        Some("RESERVED_PINS")
    );
    assert_eq!(const_name("    static X1: u8 = 1;"), Some("X1"));
    assert_eq!(const_name("const fn f() {}"), None);
}

/// The adversarial pass's plants (`AET-WO-5102`), each a gap the first guard
/// left open.
#[test]
fn the_adversarial_plants_fail() {
    let plant = |tag: &str, file: &str, from: &str, to: &str| {
        let root = copy_ir(tag);
        let p = root.join(file);
        let s = std::fs::read_to_string(&p).unwrap();
        assert!(s.contains(from), "{tag}: {from}");
        std::fs::write(&p, s.replacen(from, to, 1)).unwrap();
        judge(&root, &committed()).0
    };
    let has = |fail: &[String], want: &str, what: &str| {
        assert!(
            fail.iter().any(|f| f.starts_with(want) && f.contains(what)),
            "{want} {what}: {fail:?}"
        );
    };
    let bme = "\"document\": \"Bosch Sensortec BST-BME280-DS001-24\"";
    // a `document` that is not a string
    has(
        &plant(
            "doc-array",
            "data/parts.json",
            bme,
            "\"document\": [\"Bosch\"]",
        ),
        "a page-less row citation with no sidecar row",
        "<not a string>",
    );
    // a page-less citation whose nested child names a page
    has(
        &plant(
            "nested",
            "data/parts.json",
            "\"section\": \"6.2 (SDO to GND 0x76, to VDDIO 0x77)\"",
            "\"section\": \"6.3 planted\", \"note\": {\"document\": \"X\", \"section\": \"p. 4\"}",
        ),
        "a page-less row citation with no sidecar row",
        "6.3 planted",
    );
    // a new citation sharing a repeated one's first 60 characters
    has(
        &plant(
            "collide",
            "data/power-parts.json",
            "64 MHz / 4 x 50 / 10 = 80 MHz",
            "64 MHz / 4 x 50 / 10 = 81 MHz",
        ),
        "two page-less citations share one id",
        "CHIBIOS_HAL_LLD_TYPE1",
    );
    // `static mut`, a plain `//` citation, and a const whose line ends in a comment
    let fail = plant(
        "items",
        "src/solve.rs",
        "\nuse std::collections",
        "\n/// planted (RM0433 §1)\npub static mut PLANTED_M: u8 = 0;\n\
         // planted (RM0433 §2)\nconst PLANTED_C: u8 = 0;\n\
         /// planted (RM0433 §3)\nconst PLANTED_T: u8 = 0; // x\n\
         /// planted (RM0433 p. 5)\nconst PLANTED_N: u8 = 0;\nuse std::collections",
    );
    for id in [
        "H:solve:PLANTED_M",
        "H:solve:PLANTED_C",
        "H:solve:PLANTED_T",
    ] {
        has(&fail, "a source item citing RM0433 with no page", id);
    }
    assert!(!fail.iter().any(|f| f.contains("PLANTED_N")), "{fail:?}");
    // a kept row whose page is not its citation's own; a page that is no page
    let mut side = committed();
    let w = side
        .iter()
        .position(|r| r.id.starts_with("row|parts.json|Winbond W25Q64JV|9.2"))
        .unwrap();
    side[w].page = "p. 60".into();
    has(
        &judge(&ir(), &side).0,
        "a sidecar row whose page is not the one",
        "W25Q64JV",
    );
    let mut side = committed();
    side[0].page = "tbd".into();
    has(
        &judge(&ir(), &side).0,
        "a sidecar page that is neither",
        &side[0].id.clone(),
    );
}
