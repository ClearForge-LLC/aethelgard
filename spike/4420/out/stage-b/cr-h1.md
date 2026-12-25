# AET-WO-4420 CR-H1, measured before stage B: what each tool opens, against its set

Builder: aet4419, 2026-12-25. The change review on stage A asked for this (FEEDBACK, CR-H1). Each tool set is its roots
plus their `ldd` closure, so anything a tool `dlopen`s, executes or reads at run time beyond that is in no set. Stage
B refuses a tool by its set, so measure each set against what the tool opens first.

**The answer: four of the six sets miss code their tool runs.** Stage B's sets should take these files before they
bind anything.
- **ngspice:** 6 code models (`.cm`, `dlopen`ed) and `spinit`, the script ngspice runs at load.
- **cargo-kani:** `gcc` and `cc1`, which goto-cc runs as its C preprocessor, with their 5 libraries and the C headers.
- **Renode:** libssl, libcrypto and libzstd, which .NET `dlopen`s.
- **KiCad:** libtbbmalloc and a gconv module, plus about 550 font and fontconfig files.
- **cargo and rustc:** their sets hold every file they run. All three rustup proxies (cargo, rustc and the cargo
  cargo-kani starts) read `/opt/rustup/settings.toml`, which chooses the toolchain, and no set holds it.

## How it was measured

- **The image.** The pinned image (`7db85923…`) plus Debian's `strace` 6.13, made locally as `localhost/aet-4420-strace:1`.
  It adds `strace` and `libunwind8` and changes no tool file: `tool-manifest.sh check` binds the same 6 sets and
  2,928 files.
- **The run.** One real verify of the Sentinel-01-bench package, ci.yml `bench-package`'s command, on `main`
  `ea1cbb7e`. It ran as root with `--network none`, under `strace -f --seccomp-bpf -e
  trace=execve,execveat,open,openat,openat2,clone,clone3,fork,vfork -e status=successful`.
  - Every gate ran and passed: erc, drc, support, extract, 12 proves, build, simulate, 3 attributes and the
    campaign.
  - It took 3 min 55 s, from 14:33:35Z to 14:37:30Z, at load 16–19.
  - `against_fab` was `differs`, as a run off CI's runner gives: the verdict names each gate's sandbox, and the user
    namespace here is not CI's.
- **The analysis** (`spike/4420/probe-opens.py`):
  - **Attribution.** Each of the 1,979 processes is given the tool whose entry path it, or an ancestor, executed.
    `cargo kani`'s child `cargo-kani` is Kani's, and Renode started by the bridge is Renode's.
  - **What counts as outside.** A file it opened or executed that is not in its tool's set counts. Files under the
    run's own trees do not: the checkout, HOME, `/tmp`, `/proc`, `/sys`, `/dev`, `/run`, and the CLI's scratch
    under `/var/lib/aethelgard`. Directory opens do not count either.
  - **Outputs:** the per-file list is `cr-h1-opens.tsv`, and the summary is `cr-h1-summary.txt`.
  - **Relative paths:** the opens by relative path, 8 in all, are the checkout's own sources, scenarios and ELF.
  - **Limit:** only successful opens are traced. A file a tool looks for and does not find, such as a plugin search
    path that a planted file would satisfy, is not here.

## Outside each set

| tool | in its set | outside it | what runs code (executed or `dlopen`ed) | what it reads that changes behaviour |
|---|---|---|---|---|
| ngspice (the bridge) | 5 | 12 | `/usr/lib/x86_64-linux-gnu/ngspice/{analog,digital,spice2poly,table,xtradev,xtraevt}.cm` | `/usr/share/ngspice/scripts/spinit` (ngspice runs it at load) |
| cargo-kani | 44 | 36 | `/usr/bin/gcc` (162 runs), `/usr/libexec/gcc/x86_64-linux-gnu/14/cc1` (86), and their `libgmp`, `libisl`, `libmpc`, `libmpfr`, `libzstd`; `/opt/kani/kani-0.68.0/toolchain/bin/cargo` | 22 C headers under `/usr/include` and gcc's `stddef.h` and `stdint.h`; `/opt/rustup/settings.toml` |
| renode | 212 | 7 | `libssl.so.3`, `libcrypto.so.3`, `libzstd.so.1` (.NET `dlopen`s them); `libc.so` (a linker script) | `/usr/lib/ssl/openssl.cnf` |
| kicad-cli | 278 | 567 | `libtbbmalloc.so.2`; `gconv/UTF-32.so` | about 550 font and fontconfig files (`/usr/share/fonts`, `/etc/fonts`); `kicad.mo`; `schemas/api.v1.schema.json` |
| cargo | 17 | 4 | none | `/opt/rustup/settings.toml` (which toolchain the proxy runs); `/usr/lib/ssl/cert.pem` |
| rustc | 11 | 3 | none | `/opt/rustup/settings.toml` |

Every tool also reads files that belong to the image as a whole rather than to one tool: `/etc/ld.so.cache` (which
libraries the loader finds), `/etc/passwd`, `nsswitch.conf` and `localtime`.

**One path alias.**
- The bridge loads `/lib/x86_64-linux-gnu/libngspice.so.0`, and the set names `/usr/lib/x86_64-linux-gnu/libngspice.so.0`.
  Under merged `/usr` they are the same file.
- Elsewhere the sets name the loader's `/lib/...` paths: 368 of the manifest's file lines do, and only libngspice's
  root is a `/usr/lib` path.
- A run-time check keyed by path must treat these as one, or name the root by the loader's path.

## What stage B should do (asked as CQ1)

**CQ1, the sets before they bind.**
- **(a) [lean]:** add to each set what its tool runs, before stage B refuses by them.
  - **ngspice-library:** `ngspice/*.cm` and `spinit`.
  - **cargo-kani:** `gcc` and `cc1`. Their `ldd` closures then follow by the existing rule. Add the C headers as a
    tree: `/usr/include` and gcc's own include directory.
  - **renode:** the three .NET `dlopen` libraries, by name.
  - **kicad-cli:** `libtbbmalloc.so.2` and the gconv module directory.
  - **cargo, rustc and cargo-kani:** `/opt/rustup/settings.toml`.
  - Each addition moves its set's pin, and so `verdict_sha256`, in the change stage B already makes once.
- **(b)** The same, plus KiCad's fonts and fontconfig as a tree. They are data, but text on a board drawn in a
  system font comes out of them into the Gerbers. They cost about 550 files, and every font update in the image
  moves `verdict_sha256`.
- **(c)** Leave the sets as they are, and record the gaps as stage B's limits.

**The image-wide files stay out of every set** (`/etc/ld.so.cache`, `passwd`, `nsswitch.conf`, `localtime`, and the
CA bundle and `openssl.cnf`): the image's digest binds them, and they are no tool's.

**The fonts, measured (CQ1, ruled 15:05Z): no system font reaches the Gerbers, so they stay a stated limit.**
- The bench board `emit` writes, `sentinel-01-bench.kicad_pcb` (sha256 `465568c9…`), is the verdict's
  `kicad/sentinel-01-bench.kicad_pcb` and the DRC gate's input.
- It holds 356 text items (53 `fp_text`, 303 `property`) and 355 `(font …)` specifications, with no `(face …)` among
  them. Without a face, KiCad draws with its built-in stroke font, so no system font file shapes the plotted text.
- The font files KiCad opens are fontconfig's scan at start, not fonts the plot uses. Measured in the trace:
  - `sch erc`, `pcb drc` and `sch export netlist` each open the same 669 paths under `/fonts/`, 281 of them font
    files, whatever the board.
  - `pcb export gerbers` and `pcb export drill` open none.
- The only `(face` in the repository's sources is a comment about graph faces (`aethelgard-eda/src/flow.rs:345`).
  None of the 68 vendored KiCad library files (`aethelgard-kicad-lib/data`, the only footprints and symbols the
  emitter places, pinned in `aethelgard-eda/src/library.rs`) writes a font face, and the emitter writes none. So the
  limit holds for every board the CLI emits today.
- Per the ruling, no font joins a set. The limit: a board with a TrueType text item would plot through a font no
  set binds. The image digest pins the fonts either way.

**Not measured:** a run that uses KiCad's other gates or plugins, or Renode's other platforms. This is one verify of
one board. Stage B should rerun the probe on Sentinel-03's package as well, since it drives more of Renode.

## Sentinel-03, traced before B1a fixed the roots (2026-12-25)

- **The run:** `VERIFY_S03` (ci.yml's `bench-package-s03`) under strace, in the pinned image (7db85923), as root,
  `--network none`. It ran 15:04:40Z–15:31:57Z, at load 10.8 rising to 21.2, with rc 0. Every one of the 47 gates
  passed, across 4,199 processes.
- **What it opened beyond the Sentinel-01 run:** nothing outside the sets, apart from fonts
  (`cr-h1-s03-opens.tsv`, `cr-h1-s03-summary.txt`). So the roots below are complete for both packages.
- **Under B1a's manifest,** written with B1a's `tool-manifest.sh` in the pinned image, both traces' residue is only:
  - the image-wide files: ld.so.cache, gconv-modules.cache, passwd, nsswitch.conf, localtime, the CA bundles and
    openssl.cnf;
  - fonts and directories;
  - the leftovers excluded at 15:35Z: Kani's `toolchain/bin/cargo` alias, `libc.so`'s ld script, `kicad.mo` and
    the API schema.
