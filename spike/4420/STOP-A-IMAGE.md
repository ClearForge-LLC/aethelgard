# AET-WO-4420 stage A, #514's image job: stopped on rustup, which the build does not hold to its pin

The architect's note of 2026-12-24T18:07Z said to root-cause it and to stop if the cause is a layer the build does not
reproduce. It is, so this is a §7 stop ("a tool's binary hash differs between the image and CI's runner"), with both
hashes and a proposal. Changing what the image pins is the architect's call. Nothing is changed in `container/`
beyond the culprit printer (`51407165`, pushed). Its output on CI is `out/stage-a/ci-image-51407165.log`, lines
1632–2313.

## What differs (CI run 51642145177, job 159627180457)

Three sets differ: cargo, rustc and cargo-kani. kicad-cli, renode and ngspice-library match. Of their 671 files, 669
are byte-identical to the pinned image `5072d92f`'s (`out/stage-a/tools-manifest-5072d92f.txt`). Two differ.

| file | pinned image `5072d92f` | CI's build of #514 | what it is |
|---|---|---|---|
| `/opt/cargo/bin/cargo` (= `rustc`, `rustup`) | `b1c8cb14…` | `dd881cd2…` | the rustup proxy: rustup **1.29.3**'s published `rustup-init` against **1.29.4**'s, to the byte (static.rust-lang.org's `.sha256` files) |
| `…/1.99.1-…/lib/rustlib/components` | `0230c109…` | `811ea556…` | the same six lines, cargo and clippy swapped (reproduced to the byte) |

## Why (measured, `out/stage-a/rustup-probe.sh`, in the pinned image with the network on)

1. **The build replaces rustup with the day's stable.** The Dockerfile downloads and checks `rustup-init` 1.29.1
   (`dda72343…`). Three fresh installs as the Dockerfile writes them leave 1.29.1. But the Kani step's
   `cargo kani setup` installs the nightly toolchain, and a `rustup toolchain install` checks for a self-update and
   takes it ("downloading self-update (new version: 1.29.4)"). That is why the pinned image carries 1.29.3, which was
   current at its publish, and why CI's build carries 1.29.4 (2026-12-15). A tool the image runs moves with
   rustup's release channel, past the checked hash.
2. **The `components` file's order is download timing.** rustup installs a toolchain's components concurrently and
   writes each name as it lands. Three local installs and the three published images happened to land clippy first.
   CI's landed cargo first. A pinned rustup does not fix this one.

**A correction to STOP-A.md.** It said the six sets were "rebuilt and came out the same" across three images. They
did, but only because no rustup release landed between those publishes, and the downloads happened to land in the
same order.

## Proposal (lean: both, as one Dockerfile change in PR 1)

- **(a) Turn self-update off where rustup lands:** `rustup set auto-self-update disable` right after `rustup-init`.
  Measured: a later `rustup toolchain install` then leaves the proxy at its checked bytes.
  - **Which version is the architect's call.** Keep 1.29.1, as the Dockerfile's comment says (`dda72343…`), or move
    the download to 1.29.4, today's stable (`dd881cd2…`, its published sha). The image has run 1.29.3 since
    `5072d92f`. Either way, three set lines move once in `container/TOOLS`.
  - **Lean: 1.29.4.** It is the newest, its sha is published, and it is closest to what the image runs now.
- **(b) Sort each toolchain's `lib/rustlib/components` at the end of the Kani step** (stable and nightly), labelled
  in the Dockerfile.
  - Measured: rustup reads the file as a set. With it sorted, `rustup component list --installed`, `cargo clippy` and
    `cargo fmt` all work. The nightly's file can flip the same way.
  - **Rejected alternative:** leaving `components` out of the sets. Q1 (a) is every file.
- **Then:** rebuild locally once to write `container/TOOLS` from the image, run the planted check, and push. CI's
  image job is the test that a fresh build agrees.
- **A further option, not leaned:** `RUSTUP_CONCURRENT_DOWNLOADS=1` instead of (b). It is unmeasured, and a sort holds
  whatever rustup does.
