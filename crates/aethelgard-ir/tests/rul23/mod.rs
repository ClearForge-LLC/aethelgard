#![allow(dead_code)]
//! `RUL-23`'s ratchet (`AET-WO-5102`, `roadmap.md` 1590): ST-token lines
//! counted per item, by span, over every non-test Rust source under
//! `crates/*/src` but `aethelgard-ir`'s `family.rs`, a family place. Read at
//! run time; no regex crate. The token pattern is `spike/5100/places.sh`'s
//! `TOK`, matched by hand; the spans are `spike/5101/items.py`'s.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The one family place in scope, skipped (`RUL-23` (1)).
pub const FAMILY_PLACES: [&str; 1] = ["crates/aethelgard-ir/src/family.rs"];

/// Every Rust source the ratchet reads under `root`, as repository-relative
/// paths with `/`, sorted: `crates/*/src/**/*.rs`, less test files
/// (`tests.rs`, `test.rs`, anything under a `tests/` directory) and
/// [`FAMILY_PLACES`].
pub fn sources(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut crates: Vec<PathBuf> = std::fs::read_dir(root.join("crates"))
        .unwrap()
        .map(|e| e.unwrap().path().join("src"))
        .filter(|p| p.is_dir())
        .collect();
    crates.sort();
    for src in crates {
        walk(root, &src, &mut out);
    }
    out.retain(|p| !FAMILY_PLACES.contains(&p.as_str()));
    out.sort();
    out
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() {
            if name != "tests" {
                walk(root, &p, out);
            }
        } else if name.ends_with(".rs") && name != "tests.rs" && name != "test.rs" {
            let rel = p.strip_prefix(root).unwrap();
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// Whether `w`, one maximal run of `[A-Za-z0-9_]` lowercased, is a token:
/// `places.sh`'s `TOK` is a word-bounded alternation of word characters
/// only, so a match is exactly such a run equal to one alternative.
pub fn is_token(w: &str) -> bool {
    let b = w.as_bytes();
    let digits = |s: &[u8]| s.iter().all(u8::is_ascii_digit);
    let alnum = |s: &[u8]| {
        s.iter()
            .all(|c| c.is_ascii_digit() || c.is_ascii_lowercase())
    };
    let hex = |s: &[u8]| s.iter().all(u8::is_ascii_hexdigit);
    let opt = |s: &[u8], f: &dyn Fn(u8) -> bool| s.is_empty() || (s.len() == 1 && f(s[0]));
    let lower = |c: u8| c.is_ascii_lowercase();
    if [
        "rm0433", "ds12117", "es0392", "rcc", "moder", "ospeedr", "pupdr", "afr", "afrl", "afrh",
        "bsrr", "idr", "odr", "exti", "pwr", "syscfg", "bor_lev", "vos", "timingr", "brr", "hse",
        "hsi", "csi", "lse", "nucleo", "chibios", "hwdef", "cmsis", "svd", "ldo", "smps", "bor",
        "optsr", "ccmr", "ccmr1", "ccmr2", "ccer", "bdtr", "psc",
    ]
    .contains(&w)
    {
        return true;
    }
    if let Some(r) = b.strip_prefix(b"stm32") {
        return alnum(r);
    }
    if let Some(r) = b.strip_prefix(b"h7") {
        return alnum(r);
    }
    if let Some(r) = b.strip_prefix(b"dmamux") {
        return digits(r);
    }
    if let Some(r) = b.strip_prefix(b"vos") {
        return r.len() == 1 && r[0].is_ascii_digit();
    }
    if let Some(r) = b.strip_prefix(b"an")
        && r.len() == 4
        && digits(r)
    {
        return true;
    }
    if let Some(r) = b.strip_prefix(b"af")
        && (1..=2).contains(&r.len())
        && digits(r)
    {
        return true;
    }
    if b.len() >= 3 && b[0] == b'p' && (b'a'..=b'k').contains(&b[1]) {
        let n = &b[2..];
        if (n.len() == 1 && n[0].is_ascii_digit())
            || (n.len() == 2 && n[0] == b'1' && (b'0'..=b'5').contains(&n[1]))
        {
            return true;
        }
    }
    if let Some(r) = b.strip_prefix(b"pll") {
        let rest = match r.first() {
            Some(c) if c.is_ascii_digit() => &r[1..],
            _ => r,
        };
        return opt(rest, &lower);
    }
    for p in [b"ft", b"tt"] {
        if let Some(r) = b.strip_prefix(p) {
            return opt(r, &lower);
        }
    }
    for p in [b"0x5", b"0x4"] {
        if let Some(r) = b.strip_prefix(p) {
            return r.len() == 7 && hex(r);
        }
    }
    false
}

fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Whether `line` holds a token: a word run [`is_token`] admits, or `.repl`
/// followed by a non-word character or the line's end. Case is ignored.
pub fn holds_token(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if word(chars[i]) {
            let j = (i..chars.len())
                .find(|&k| !word(chars[k]))
                .unwrap_or(chars.len());
            let run: String = chars[i..j].iter().collect();
            if is_token(&run) {
                return true;
            }
            i = j;
        } else {
            i += 1;
        }
    }
    let mut from = 0;
    while let Some(k) = lower[from..].find(".repl") {
        let end = from + k + 5;
        if lower[end..].chars().next().is_none_or(|c| !word(c)) {
            return true;
        }
        from = end;
    }
    false
}

/// `text` with every comment, string, raw string and char literal replaced
/// by spaces, newlines kept, so a brace or a keyword inside one never counts.
pub fn strip(text: &str) -> Vec<char> {
    let s: Vec<char> = text.chars().collect();
    let n = s.len();
    let mut out = s.clone();
    let blank = |out: &mut Vec<char>, a: usize, b: usize| {
        for c in &mut out[a..b.min(n)] {
            if *c != '\n' {
                *c = ' ';
            }
        }
    };
    let ident = |i: usize| i > 0 && word(s[i - 1]);
    let mut i = 0;
    while i < n {
        let c = s[i];
        let nx = s.get(i + 1).copied();
        if c == '/' && nx == Some('/') {
            let j = (i..n).find(|&k| s[k] == '\n').unwrap_or(n);
            blank(&mut out, i, j);
            i = j;
        } else if c == '/' && nx == Some('*') {
            let (mut depth, mut j) = (0usize, i);
            while j < n {
                if s[j] == '/' && s.get(j + 1) == Some(&'*') {
                    depth += 1;
                    j += 2;
                } else if s[j] == '*' && s.get(j + 1) == Some(&'/') {
                    depth -= 1;
                    j += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    j += 1;
                }
            }
            blank(&mut out, i, j);
            i = j;
        } else if (c == 'r' || (c == 'b' && nx == Some('r'))) && !ident(i) && {
            let k = if c == 'b' { i + 2 } else { i + 1 };
            let h = (k..n).take_while(|&m| s[m] == '#').count();
            s.get(k + h) == Some(&'"') && (c == 'b' || h > 0 || s.get(k) == Some(&'"'))
        } {
            let k = if c == 'b' { i + 2 } else { i + 1 };
            let h = (k..n).take_while(|&m| s[m] == '#').count();
            let mut j = k + h + 1;
            while j < n && !(s[j] == '"' && (1..=h).all(|m| s.get(j + m) == Some(&'#'))) {
                j += 1;
            }
            let end = (j + 1 + h).min(n);
            blank(&mut out, i, end);
            i = end;
        } else if c == '"' {
            let mut j = i + 1;
            while j < n && s[j] != '"' {
                j += if s[j] == '\\' { 2 } else { 1 };
            }
            blank(&mut out, i, j + 1);
            i = j + 1;
        } else if c == '\'' {
            // A char literal, never a lifetime: `'x'`, `'\n'`, `'\u{…}'`.
            let end = if nx == Some('\\') {
                (i + 2..n.min(i + 14)).find(|&k| s[k] == '\'' && k > i + 2)
            } else if nx.is_some_and(|c| c != '\n') && s.get(i + 2) == Some(&'\'') {
                Some(i + 2)
            } else {
                None
            };
            match end {
                Some(e) => {
                    blank(&mut out, i, e + 1);
                    i = e + 1;
                }
                None => i += 1,
            }
        } else {
            i += 1;
        }
    }
    out
}

const KINDS: [&str; 11] = [
    "fn",
    "struct",
    "enum",
    "union",
    "trait",
    "type",
    "const",
    "static",
    "macro_rules!",
    "impl",
    "mod",
];

/// One item: its kind, its name (an `impl`'s header), its span's first and
/// last char offsets, its parent, and whether it is a `#[cfg(test)]` module.
#[derive(Debug, Clone)]
pub struct Item {
    pub kind: String,
    pub name: String,
    pub start: usize,
    pub end: usize,
    pub parent: Option<usize>,
    pub test: bool,
}

/// The item head at the line starting at `at`, if any: its kind's offset,
/// its kind, its name, and the offset after the head.
fn head(c: &[char], at: usize, hi: usize) -> Option<(usize, String, String, usize)> {
    let mut i = at;
    let skip_ws = |i: &mut usize| {
        while *i < hi && (c[*i] == ' ' || c[*i] == '\t') {
            *i += 1;
        }
    };
    skip_ws(&mut i);
    // attributes on the same line
    while i + 1 < hi && c[i] == '#' && c[i + 1] == '[' {
        let mut d = 0;
        while i < hi {
            if c[i] == '[' {
                d += 1;
            } else if c[i] == ']' {
                d -= 1;
                if d == 0 {
                    i += 1;
                    break;
                }
            } else if c[i] == '\n' {
                return None;
            }
            i += 1;
        }
        skip_ws(&mut i);
    }
    let word_at = |i: usize| -> String {
        let mut j = i;
        while j < hi && (word(c[j]) || (c[j] == '!' && j > i)) {
            if c[j] == '!' {
                j += 1;
                break;
            }
            j += 1;
        }
        c[i..j].iter().collect()
    };
    let is_ws = |i: usize| i < hi && (c[i] == ' ' || c[i] == '\t' || c[i] == '\n');
    if word_at(i) == "pub" {
        i += 3;
        if i < hi && c[i] == '(' {
            while i < hi && c[i] != ')' {
                i += 1;
            }
            i += 1;
        }
        if !is_ws(i) {
            return None;
        }
        while is_ws(i) {
            i += 1;
        }
    }
    loop {
        let w = word_at(i);
        let after = i + w.chars().count();
        let qualifier = matches!(w.as_str(), "const" | "async" | "unsafe" | "extern");
        if qualifier && is_ws(after) {
            let mut k = after;
            while is_ws(k) {
                k += 1;
            }
            // `extern "C"`: the ABI string is blanks after `strip`.
            let next = word_at(k);
            // `const fn`, `unsafe impl`, `pub async fn`: a qualifier before a
            // kind; `const X` is itself the kind.
            let before_kind = KINDS.contains(&next.as_str())
                || matches!(next.as_str(), "async" | "unsafe" | "extern");
            let const_item =
                w == "const" && !matches!(next.as_str(), "fn" | "unsafe" | "async" | "extern");
            if before_kind && !const_item {
                i = k;
                continue;
            }
        }
        if !KINDS.contains(&w.as_str()) {
            return None;
        }
        let kind_at = i;
        let mut j = after;
        if j < hi && word(c[j]) {
            return None;
        }
        while j < hi && (c[j] == ' ' || c[j] == '\t') {
            j += 1;
        }
        // optional generics before the name (`impl<T>`)
        if j < hi && c[j] == '<' {
            let mut d = 0;
            while j < hi && c[j] != '{' && c[j] != ';' {
                if c[j] == '<' {
                    d += 1;
                } else if c[j] == '>' && c[j - 1] != '-' {
                    // `->` in a bound (`impl<F: Fn() -> u8>`) closes nothing
                    d -= 1;
                    if d == 0 {
                        j += 1;
                        break;
                    }
                }
                j += 1;
            }
            while j < hi && (c[j] == ' ' || c[j] == '\t') {
                j += 1;
            }
        }
        let mut k = j;
        while k < hi && word(c[k]) {
            k += 1;
        }
        let name: String = if k > j && !c[j].is_ascii_digit() {
            c[j..k].iter().collect()
        } else {
            String::new()
        };
        return Some((kind_at, w, name, k.max(after)));
    }
}

/// The offset just past the item whose head ends at `from`: its `{ … }`
/// block, or its `;` when one comes first at depth 0; `None` if unbalanced.
fn end_of(c: &[char], from: usize) -> Option<(usize, Option<(usize, usize)>)> {
    let mut depth = 0i64;
    let mut j = from;
    while j < c.len() {
        match c[j] {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ';' if depth == 0 => return Some((j + 1, None)),
            '{' if depth == 0 => {
                let mut d = 0i64;
                for (k, ch) in c.iter().enumerate().skip(j) {
                    if *ch == '{' {
                        d += 1;
                    } else if *ch == '}' {
                        d -= 1;
                        if d == 0 {
                            return Some((k + 1, Some((j + 1, k))));
                        }
                    }
                }
                return None;
            }
            _ => {}
        }
        j += 1;
    }
    None
}

/// Whether the stripped text before `start` ends in `#[cfg(test)]`, other
/// attributes and a `pub` aside.
fn under_cfg_test(c: &[char], start: usize) -> bool {
    let mut t: String = c[start.saturating_sub(300)..start].iter().collect();
    loop {
        t = t.trim_end().to_owned();
        if let Some(p) = t.strip_suffix("pub") {
            t = p.to_owned();
            continue;
        }
        if t.ends_with(')') && t.contains("pub(") {
            let k = t.rfind("pub(").unwrap();
            if !t[k..].contains(']') {
                t.truncate(k);
                continue;
            }
        }
        if t.ends_with("#[cfg(test)]") {
            return true;
        }
        if t.ends_with(']')
            && let Some(k) = t.rfind("#[")
        {
            t.truncate(k);
            continue;
        }
        return false;
    }
}

fn items_in(
    c: &[char],
    lo: usize,
    hi: usize,
    inner: bool,
    parent: Option<usize>,
    out: &mut Vec<Item>,
) {
    let mut j = lo;
    while j < hi {
        let line_start = j == 0 || c[j - 1] == '\n';
        if !line_start {
            j = (j..hi).find(|&k| c[k] == '\n').map_or(hi, |k| k + 1);
            continue;
        }
        let Some((kind_at, kind, mut name, after)) = head(c, j, hi) else {
            j = (j..hi).find(|&k| c[k] == '\n').map_or(hi, |k| k + 1);
            continue;
        };
        if inner && !matches!(kind.as_str(), "fn" | "const" | "type") {
            j = after.max(j + 1);
            continue;
        }
        if kind == "impl" {
            let hdr_end = (kind_at..hi).find(|&k| c[k] == '{').unwrap_or(after);
            let hdr: String = c[kind_at + 4..hdr_end].iter().collect();
            name = hdr.split_whitespace().collect::<Vec<_>>().join(" ");
        }
        let Some((end, body)) = end_of(c, after) else {
            j = after.max(j + 1);
            continue;
        };
        let test = kind == "mod" && under_cfg_test(c, kind_at);
        let me = out.len();
        out.push(Item {
            kind: kind.clone(),
            name,
            start: kind_at,
            end: end - 1,
            parent,
            test,
        });
        if let Some((a, b)) = body
            && !test
        {
            match kind.as_str() {
                "impl" | "trait" => items_in(c, a, b, true, Some(me), out),
                "mod" => items_in(c, a, b, false, Some(me), out),
                _ => {}
            }
        }
        j = end;
    }
}

/// Every item of a stripped file.
pub fn items(c: &[char]) -> Vec<Item> {
    let mut out = Vec::new();
    items_in(c, 0, c.len(), false, None, &mut out);
    out
}

/// One file's token-line count per item key. A key is the item's parents'
/// and its own `kind name`, joined by ` :: `, with `#n` where the same key
/// repeats; `<file>` takes the lines in no item. A `#[cfg(test)]` module's
/// lines count nowhere. Leading `///`, `//` and `#[…]` lines go to the item
/// below them; a file's `//!` and `#![…]` lines are the file's.
pub fn count_file(text: &str) -> BTreeMap<String, usize> {
    let clean = strip(text);
    let its = items(&clean);
    let mut line_of = Vec::with_capacity(clean.len() + 1);
    let mut l = 1usize;
    for ch in &clean {
        line_of.push(l);
        if *ch == '\n' {
            l += 1;
        }
    }
    line_of.push(l);
    let raw: Vec<&str> = text.split('\n').collect();
    let lead = |s: &str| {
        let t = s.trim_start();
        (t.starts_with("//") && !t.starts_with("//!"))
            || (t.starts_with("#[") && !t.starts_with("#!["))
    };
    // spans in lines, with leading lines credited
    let spans: Vec<(usize, usize)> = its
        .iter()
        .map(|it| {
            let mut a = line_of[it.start];
            while a > 1 && lead(raw[a - 2]) {
                a -= 1;
            }
            (a, line_of[it.end])
        })
        .collect();
    let mut keys: Vec<String> = Vec::with_capacity(its.len());
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for (i, it) in its.iter().enumerate() {
        let own = format!("{} {}", it.kind, it.name);
        let base = match it.parent {
            Some(p) => format!("{} :: {own}", keys[p]),
            None => own,
        };
        let n = seen.entry(base.clone()).or_insert(0);
        *n += 1;
        keys.push(if *n == 1 {
            base
        } else {
            format!("{base} #{n}")
        });
        let _ = i;
    }
    let mut out = BTreeMap::new();
    for (ln, line) in raw.iter().enumerate().map(|(k, s)| (k + 1, s)) {
        if !holds_token(line) {
            continue;
        }
        let inner = spans
            .iter()
            .enumerate()
            .filter(|(_, (a, b))| *a <= ln && ln <= *b)
            .min_by_key(|(_, (a, b))| b - a);
        let key = match inner {
            Some((k, _)) if its[k].test || ancestors_test(&its, k) => continue,
            Some((k, _)) => keys[k].clone(),
            None => "<file>".to_owned(),
        };
        *out.entry(key).or_insert(0) += 1;
    }
    out
}

fn ancestors_test(its: &[Item], mut k: usize) -> bool {
    while let Some(p) = its[k].parent {
        if its[p].test {
            return true;
        }
        k = p;
    }
    false
}

/// The tree's counts under `root`: `path<TAB>key` to its token-line count,
/// for every key holding at least one.
pub fn count_tree(root: &Path) -> BTreeMap<(String, String), usize> {
    let mut out = BTreeMap::new();
    for p in sources(root) {
        let text = std::fs::read_to_string(root.join(&p)).unwrap();
        for (k, n) in count_file(&text) {
            out.insert((p.clone(), k), n);
        }
    }
    out
}

/// What the tree holds against a baseline: each key whose count rose or is
/// new (failures), and each whose count fell or vanished (also failures, F21).
pub fn compare(
    now: &BTreeMap<(String, String), usize>,
    baseline: &BTreeMap<(String, String), usize>,
) -> (Vec<String>, Vec<String>) {
    let mut rose = Vec::new();
    let mut fell = Vec::new();
    for (k, n) in now {
        match baseline.get(k) {
            None => rose.push(format!("{}\t{}\tnew, {n} token lines", k.0, k.1)),
            Some(b) if n > b => rose.push(format!("{}\t{}\t{b} -> {n}", k.0, k.1)),
            Some(b) if n < b => fell.push(format!("{}\t{}\t{b} -> {n}", k.0, k.1)),
            Some(_) => {}
        }
    }
    for (k, b) in baseline {
        if !now.contains_key(k) {
            fell.push(format!("{}\t{}\t{b} -> 0", k.0, k.1));
        }
    }
    (rose, fell)
}

/// The baseline file: `path<TAB>key<TAB>count`, one per line, sorted.
pub fn render(counts: &BTreeMap<(String, String), usize>) -> String {
    let mut s = String::from(
        "# RUL-23 ratchet baseline (AET-WO-5102). Rewrite only with AET_RUL23_WRITE=1.\n",
    );
    for ((p, k), n) in counts {
        s.push_str(&format!("{p}\t{k}\t{n}\n"));
    }
    s
}

pub fn parse(text: &str) -> BTreeMap<(String, String), usize> {
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 3, "a baseline line: {l}");
            ((f[0].to_owned(), f[1].to_owned()), f[2].parse().unwrap())
        })
        .collect()
}
