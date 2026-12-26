//! The Tviburi release the guarded twin is judged against, pinned by its hash
//! (`AET-WO-4417b`, ruled 2026-11-29T18:59Z), and the binding check of its
//! bytes.
//!
//! Tviburi v0.3.0's release hash (`AET-WO-4420`, ruled 2026-12-24T14:48Z)
//! is the sha256 of its `MANIFEST`, and every guard's witness names it as its
//! `model_version`. The pin is that hash and
//! the ledger's, never a name or a path (Tviburi `RUL-10` (c)).
//! `container/TVIBURI` holds the same values for the image, and a tier-1
//! test holds the two equal.
//!
//! [`bind`] holds a release's bytes to the pin, from the `MANIFEST`'s own
//! lines, as Tviburi's `spike/2100/consumer-verify.sh` holds a tarball
//! (`RUL-10` (f)):
//! - the `MANIFEST`'s format, 3;
//! - the template's bytes;
//! - the overlay's first bytes, and its tail, which is the template filled
//!   with the `MANIFEST`'s sha256 (`RUL-10` (e));
//! - the ledger's first line (schema 3), its rows and its whole sha256;
//! - Renode's two assemblies, by the `build` lines.
//!
//! It also holds the restate files, each to the `file` line that names it:
//! the tarball ships them, in those lines' order, which is the order a
//! platform loads them ([`restates`]). It is pure: the caller reads the
//! files.

use sha2::{Digest, Sha256};

use crate::TwinError;

/// The release hash: the sha256 of Tviburi v0.3.0's `MANIFEST`.
pub const RELEASE_SHA256: &str =
    "sha256:2a604cfd0edb35db944746b50614b2770fc8aabbbd65f82d579b1dd52e8358f7";
/// The sha256 of its `LEDGER.jsonl`.
pub const LEDGER_SHA256: &str =
    "sha256:30b0c11fe57e182536eb463e6176ace1817f0b2439ea72935828ea37cfe38d14";
/// Where the release lives: this directory under Renode's root, beside the
/// build its `MANIFEST`'s `build` lines name. The restate files are in its
/// `model/`.
pub const DIR: &str = "tviburi";

/// The hashes one release is held to.
#[derive(Debug, Clone, Copy)]
pub struct Pins<'a> {
    pub release: &'a str,
    pub ledger: &'a str,
}

/// The pin this engine carries.
pub const PINS: Pins<'static> = Pins {
    release: RELEASE_SHA256,
    ledger: LEDGER_SHA256,
};

/// A release's bytes, as the caller read them.
pub struct Release<'a> {
    pub manifest: &'a [u8],
    /// `Tviburi.cs`, the overlay a run includes.
    pub overlay: &'a [u8],
    pub template: &'a [u8],
    pub ledger: &'a [u8],
    /// Each file of the release's `model/`, by its name there.
    pub restates: Vec<(String, &'a [u8])>,
    /// Renode's `Renode.dll` and `Infrastructure.dll`.
    pub assemblies: [&'a [u8]; 2],
}

/// What a bound release is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bound {
    pub release: String,
    pub ledger: String,
    pub restates: usize,
}

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn unbound(what: impl Into<String>) -> TwinError {
    TwinError::TviburiUnbound { what: what.into() }
}

/// The `MANIFEST`'s first line: the format this engine reads.
pub const FORMAT: &str = "tviburi-release-manifest 3";

/// The restate files a `MANIFEST`'s `file` lines name, each with its sha256,
/// in those lines' order: the order a platform loads them (its
/// `restatements` line). Every family's (`AET-WO-4420` Amendment 1): the H7
/// guard takes its own, `stm32h7-*`, from them.
pub fn restates(manifest: &str) -> Vec<(&str, &str)> {
    manifest
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split(' ').collect();
            (f.len() == 3 && f[0] == "file" && f[2].ends_with("-restate.repl"))
                .then(|| (f[2], f[1]))
        })
        .collect()
}

/// The `MANIFEST`'s first line of `kind` that ends with `file`, split on spaces.
pub fn manifest_line<'m>(manifest: &'m str, kind: &str, file: &str) -> Option<Vec<&'m str>> {
    manifest
        .lines()
        .map(|l| l.split(' ').collect::<Vec<_>>())
        .find(|f| f.first() == Some(&kind) && f.last() == Some(&file))
}

/// Holds `r` to this engine's pin, [`PINS`].
pub fn bind(r: &Release<'_>) -> Result<Bound, TwinError> {
    bind_with(r, PINS)
}

/// Holds `r` to `pins`: the first part that fails is named.
pub fn bind_with(r: &Release<'_>, pins: Pins<'_>) -> Result<Bound, TwinError> {
    let m = sha(r.manifest);
    if format!("sha256:{m}") != pins.release {
        return Err(unbound(format!(
            "the MANIFEST is sha256:{m}, not the pinned {}",
            pins.release
        )));
    }
    let manifest =
        std::str::from_utf8(r.manifest).map_err(|_| unbound("the MANIFEST is not UTF-8"))?;
    if manifest.lines().next() != Some(FORMAT) {
        return Err(unbound(format!(
            "the MANIFEST's format: its first line is not `{FORMAT}`"
        )));
    }
    let line = |kind: &str, file: &str| manifest_line(manifest, kind, file);
    let template = line("file", "TviburiRelease.cs.template")
        .ok_or_else(|| unbound("the MANIFEST has no template line"))?;
    if template.len() != 3 || template[1] != sha(r.template) {
        return Err(unbound("the template's bytes"));
    }
    let overlay =
        line("overlay", "Tviburi.cs").ok_or_else(|| unbound("the MANIFEST has no overlay line"))?;
    let n: usize = overlay
        .get(2)
        .and_then(|n| n.parse().ok())
        .filter(|&n| overlay.len() == 4 && n <= r.overlay.len())
        .ok_or_else(|| unbound("the MANIFEST's overlay line"))?;
    if sha(&r.overlay[..n]) != overlay[1] {
        return Err(unbound(format!("Tviburi.cs's first {n} bytes")));
    }
    let template_text =
        std::str::from_utf8(r.template).map_err(|_| unbound("the template is not UTF-8"))?;
    if template_text.matches("@@MANIFEST_SHA256@@").count() != 1 {
        return Err(unbound("the template's placeholder is not there once"));
    }
    if r.overlay[n..] != *template_text.replace("@@MANIFEST_SHA256@@", &m).as_bytes() {
        return Err(unbound(format!(
            "Tviburi.cs's tail is not the template filled with sha256:{m}"
        )));
    }
    let first = format!("{{\"ledger\":\"tviburi\",\"release\":\"sha256:{m}\",\"schema\":3}}\n");
    let rows = r
        .ledger
        .strip_prefix(first.as_bytes())
        .ok_or_else(|| unbound("LEDGER.jsonl's first line does not name the release"))?;
    if line("ledger-rows", "LEDGER.jsonl").is_none_or(|f| f.len() != 3 || f[1] != sha(rows)) {
        return Err(unbound("LEDGER.jsonl's rows"));
    }
    let ledger = format!("sha256:{}", sha(r.ledger));
    if ledger != pins.ledger {
        return Err(unbound(format!(
            "LEDGER.jsonl is {ledger}, not the pinned {}",
            pins.ledger
        )));
    }
    for (asm, bytes) in ["renode", "infrastructure"].iter().zip(r.assemblies) {
        let named = manifest
            .lines()
            .map(|l| l.split(' ').collect::<Vec<_>>())
            .find(|f| f.len() == 4 && f[0] == "build" && f[1] == *asm);
        if named.is_none_or(|f| f[3] != sha(bytes)) {
            return Err(unbound(format!(
                "Renode's {asm} assembly is not the one the release names"
            )));
        }
    }
    let mut wanted = restates(manifest);
    wanted.sort_unstable();
    let mut held: Vec<(&str, String)> = r
        .restates
        .iter()
        .map(|(n, b)| (n.as_str(), sha(b)))
        .collect();
    held.sort_unstable();
    if held.iter().map(|h| h.0).ne(wanted.iter().map(|w| w.0)) {
        return Err(unbound(
            "model/ holds other than the MANIFEST's restate files",
        ));
    }
    if let Some((name, _)) = held
        .iter()
        .zip(&wanted)
        .map(|(h, w)| (h.0, h.1 == w.1))
        .find(|h| !h.1)
    {
        return Err(unbound(format!("model/{name} is not the MANIFEST's")));
    }
    Ok(Bound {
        release: format!("sha256:{m}"),
        ledger,
        restates: wanted.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A release of the real one's shape, built here, with its own pins.
    struct Made {
        manifest: Vec<u8>,
        overlay: Vec<u8>,
        template: Vec<u8>,
        ledger: Vec<u8>,
        restates: Vec<(String, Vec<u8>)>,
        assemblies: [Vec<u8>; 2],
        pins: (String, String),
    }

    fn made() -> Made {
        let template =
            b"public static readonly string ManifestSha256 = \"sha256:@@MANIFEST_SHA256@@\";\n"
                .to_vec();
        let body = b"namespace Tviburi { }\n".to_vec();
        let rows = b"{\"row\":\"model\"}\n".to_vec();
        let restates: Vec<(String, Vec<u8>)> = ["rcc", "gpio"]
            .iter()
            .map(|n| {
                (
                    format!("stm32h7-{n}-restate.repl"),
                    format!("{n}: @none\n").into_bytes(),
                )
            })
            .collect();
        let assemblies = [b"renode".to_vec(), b"infrastructure".to_vec()];
        let mut manifest = String::from("tviburi-release-manifest 3\n");
        for (n, b) in &restates {
            manifest += &format!("file {} {n}\n", sha(b));
        }
        manifest += &format!(
            "build renode 1.17.0 {}\nbuild infrastructure 1.0.0 {}\nfile {} TviburiRelease.cs.template\noverlay {} {} Tviburi.cs\nledger-rows {} LEDGER.jsonl\n",
            sha(&assemblies[0]),
            sha(&assemblies[1]),
            sha(&template),
            sha(&body),
            body.len(),
            sha(&rows)
        );
        let m = sha(manifest.as_bytes());
        let mut overlay = body;
        overlay.extend(
            String::from_utf8(template.clone())
                .unwrap()
                .replace("@@MANIFEST_SHA256@@", &m)
                .into_bytes(),
        );
        let mut ledger =
            format!("{{\"ledger\":\"tviburi\",\"release\":\"sha256:{m}\",\"schema\":3}}\n")
                .into_bytes();
        ledger.extend(rows);
        let pins = (format!("sha256:{m}"), format!("sha256:{}", sha(&ledger)));
        Made {
            manifest: manifest.into_bytes(),
            overlay,
            template,
            ledger,
            restates,
            assemblies,
            pins,
        }
    }

    fn bound(m: &Made) -> Result<Bound, TwinError> {
        let r = Release {
            manifest: &m.manifest,
            overlay: &m.overlay,
            template: &m.template,
            ledger: &m.ledger,
            restates: m
                .restates
                .iter()
                .map(|(n, b)| (n.clone(), b.as_slice()))
                .collect(),
            assemblies: [&m.assemblies[0], &m.assemblies[1]],
        };
        bind_with(
            &r,
            Pins {
                release: &m.pins.0,
                ledger: &m.pins.1,
            },
        )
    }

    fn refused(m: &Made, what: &str) {
        match bound(m) {
            Err(TwinError::TviburiUnbound { what: w }) => {
                assert!(w.contains(what), "{w} (wanted {what})")
            }
            other => panic!("{other:?} (wanted {what})"),
        }
    }

    #[test]
    fn a_release_of_its_shape_binds_and_each_part_changed_is_named() {
        let m = made();
        assert_eq!(bound(&m).unwrap().restates, 2);
        // Format 2 (v0.1.0's), its pin its own: refused by its first line.
        let mut x = made();
        x.manifest[25] = b'2';
        x.pins.0 = format!("sha256:{}", sha(&x.manifest));
        refused(&x, "the MANIFEST's format");
        let mut x = made();
        let at = x.ledger.iter().position(|&b| b == b'}').unwrap() - 1;
        x.ledger[at] = b'2';
        refused(&x, "LEDGER.jsonl's first line");
        let mut x = made();
        x.manifest[30] ^= 1;
        refused(&x, "the MANIFEST is sha256:");
        let mut x = made();
        x.pins.0 = format!("sha256:{}", "0".repeat(64));
        refused(&x, "not the pinned");
        let mut x = made();
        x.template[0] ^= 1;
        refused(&x, "the template's bytes");
        let mut x = made();
        x.overlay[0] ^= 1;
        refused(&x, "Tviburi.cs's first");
        let mut x = made();
        let last = x.overlay.len() - 3;
        x.overlay[last] ^= 1;
        refused(&x, "Tviburi.cs's tail");
        let mut x = made();
        let at = x.ledger.len() - 2;
        x.ledger[at] ^= 1;
        refused(&x, "LEDGER.jsonl's rows");
        let mut x = made();
        x.pins.1 = format!("sha256:{}", "0".repeat(64));
        refused(&x, "LEDGER.jsonl is sha256:");
        let mut x = made();
        x.assemblies[1][0] ^= 1;
        refused(&x, "infrastructure assembly");
        let mut x = made();
        x.restates[0].1[0] ^= 1;
        refused(&x, "is not the MANIFEST's");
        let mut x = made();
        x.restates.pop();
        refused(&x, "other than the MANIFEST's restate files");
        let mut x = made();
        x.restates
            .push(("stm32h7-extra-restate.repl".into(), b"x".to_vec()));
        refused(&x, "other than the MANIFEST's restate files");
    }
}
