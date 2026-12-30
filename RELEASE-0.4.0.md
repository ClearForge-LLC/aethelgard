# Releasing 0.4.0: Scotty's checklist

> **0.4.0 is the corrected release that 0.3.0's known issue promised.** 0.3.0 (published 2026-11-28 from `ec440f71`) passes Sentinel-03's package, which `main` withdrew and refuses twice, by name: readiness names U30 and U31.B, which no monitor senses at their pins, and `extract` fails both drop limits (`RELEASE-0.3.0.md`, the 2026-11-30 audit's D1).
> - **The fix in 0.4.0:** every powered part answers to its own rail's monitor, credited from the copper and never from the declaration (`AET-WO-4310`, `AET-WO-4413`, `AET-WO-4416`, `AET-WO-4424`). On Sentinel-03, U30 and U31.B both bind to the monitor U32, through one tie whose leg to U30 is bounded from the copper ("drop-bounded, not Kelvin"; `AET-WO-4424` F12), and CI writes and judges its package with one `verify --fab-out` on every change (`AET-WO-4424`). The package is not committed: Sentinel-03 is not ordered.
> - **The same audit's false-pass fixes are in 0.4.0:** `AET-WO-4418` stages 1 to 8, `AET-WO-4419`, `AET-WO-4420` and `AET-WO-4422`. The list is in "Stricter than 0.3.0" below.

## Known limits

Each is named by the 2026-11-30 audit's finding id, with the row that owns it. None is a claim 0.4.0 makes.

- **V6:** the paste, mask and silk Gerbers, the position file and the JLCPCB CPL are exported after the gates and not compared with the judged board; `check speeds` is not a `verify` gate. Owner: `AET-WO-4434`.
- **T2, `TIMINGR`:** a generated boot's I2C `TIMINGR` is not judged, because what to judge it against, an independent source (`INV-07`), still needs a ruling. The I2C pins' open-drain and the advanced timers' `MOE` are judged (`AET-WO-4418` stage 6). Owner: the twin (`AET-WO-4418.FEEDBACK.md`, the Q7 backlog table, ruled 2026-12-01).
- **F1, a `PT_LOAD` over the parameter-storage pages:** `check pinout` refuses an ELF with no code (`ElfHasNoCode`), but not a loadable segment over the sectors where ArduPilot keeps its parameters. Owner: pincheck (`AET-WO-4418.FEEDBACK.md`, A2).
- **I2, the 1 mA half:** `parts.json` holds no per-part supply current. Owner: the IR's parts data (the Q7 table).
- **V5, the second half:** plain `verify` with no campaign is `not_verified` (fixed), but a device the twin does not model is not yet required to have a bench record or an acknowledgement. Owner: `verify` (the Q7 table).
- **E2:** board coordinates are added unchecked in `aethelgard-eda`'s `route/read.rs`, and the release profile sets no `overflow-checks`. A crafted `.kicad_pcb` with extreme coordinates can overflow there. A panic on overflow is not a false pass. Owner: the router's work order (the Q7 table).
- **The rest of the Q7 backlog table**, each with its owner there, in the table's words:
  - E3, an `Edge.Cuts` slot inside a footprint, a footprint layer the reader does not model (eda `extract`);
  - E4, every DRC minimum and severity from the specification (eda DRC);
  - E5, one footprint reader, `extract`'s allowlist (eda);
  - E6, the decoupling rule's routed loop (eda support);
  - F3, pincheck's own cited table, not the IR's ordering functions (pincheck);
  - F4, Kani harnesses for USART `send` and `receive`, and F5, the first scar's ordering for every `CFG2` write (svd-hal proofs);
  - F6, the timer and USART oracles labelled `belt-and-suspenders` (svd-hal);
  - T4, a pull-up's tolerance, the rise solved at R_max (ir and chaos); T5, replay's raw events uncapped (chaos); T7, each consumer's VDD minimum under droop (parts data and chaos);
  - C3, the tier-2 count a floor, not a set (CI); D6, svd-hal's two `spike/4300j/open` read sites (svd-hal tests);
  - I6, radio modules into `SolvedTopology` (ir, cli); I11, the legacy `SolvedTopology` compatibility arms, `mcu.hse_hz` (ir);
  - V11, the panic hook located by the ELF's own symbol (cli foreign).
- **V3's remainder, the guarded twin** (Tviburi): it is in the engine, and every Renode verdict names its twin, but no board opts into it yet, so every such verdict says `twin: stock` (`AET-WO-4417`, `AET-WO-4420` FEEDBACK).
- **D2, the ordered board's verdict:** the verdict behind Sentinel-01's ordered package is not committed, and the committed ELF is not the ELF that was ordered (`fab/sentinel-01-bench/BENCH.md:5`). Owner: `AET-WO-1804`.
- **D4, the quickstart stops short of `verify`:** the README's quickstart reaches ERC, DRC and a refused `solve`, but not `verify`, which is documented in `crates/aethelgard-cli/README.md`. Owner: `AET-WO-1804`.

**The snapshot is `0cba84609c59fb761b9993af60fcaded5a0b5c2d`**, the merge of `AET-WO-1803`'s bump (#582), where CI passed. This checklist is ready to run.

Run this from your own workstation, never Furnace, with your own crates.io token. `docs/releasing.md` is the procedure behind each step, and `AET-WO-1803` prepared it. Each command is followed by what it should print.

## 0. Before you start

- **The commit.**
  0.4.0 is the snapshot `0cba84609c59fb761b9993af60fcaded5a0b5c2d`, the merge of `AET-WO-1803`'s bump, where CI passed. Its hash is written here when that PR merges. `main` moves on past it, to `0.5.0-dev`, so publish from that commit, never from `main`. Read this checklist from `main`, but run every command below in a checkout of `0cba84609c59fb761b9993af60fcaded5a0b5c2d`.
  1. Run `git fetch origin && git checkout 0cba84609c59fb761b9993af60fcaded5a0b5c2d && git status`. It should say `HEAD detached at` the snapshot's short hash, then `nothing to commit, working tree clean`.
  2. Run `git log -1 --format=%H`. It should print `0cba84609c59fb761b9993af60fcaded5a0b5c2d` in full.
  3. Run `grep -m1 '^version' Cargo.toml`. It should print `version = "0.4.0"`. **If it prints anything else, `-dev` included, stop:** you are not on the snapshot, and a `-dev` version is never published (`docs/releasing.md`).
- **The token,** made on crates.io under Account Settings, API Tokens:
  - scope `publish-update` only. **No crate is new in 0.4.0:** all eleven answered 200 on crates.io on 2026-12-29, so `publish-new` is not needed;
  - crate scope `aethelgard-*`;
  - a short expiry.
- **Log in.** Run `cargo login` and paste the token at the prompt, never as an argument. It should print `Login token for crates-io saved`.
- **The whole release, without uploading.** Run it in a fresh cargo home and target directory, so that no earlier dry run's cached 0.4.0 can stand in for today's (`AET-WO-1801` §9):
  ```
  d=$(mktemp -d); CARGO_HOME="$d/home" CARGO_TARGET_DIR="$d/target" cargo publish --workspace --dry-run --locked; echo "exit $?"; rm -rf "$d"
  ```
  It needs no token and downloads the dependencies again. For each of the eleven crates it should print `Uploading aethelgard-<name> v0.4.0` and then `warning: aborting upload due to dry run`, and it should exit 0. *(Run on Furnace on 2026-12-29, in this hermetic form, on a trial bump of `main` `70a56517` to 0.4.0: exit 0 for all eleven, 94 crates downloaded, with no token.)*

## 1. Publish, in this order

The order is `docs/releasing.md`'s, checked against the dependency graph at `70a56517` (`AET-WO-1803.measure.md` §2): no crate comes before one it depends on.

Before each crate from step 4 on, check that its dependencies are live:
`curl -s -o /dev/null -w '%{http_code}\n' https://crates.io/api/v1/crates/<dependency>/0.4.0` should print `200`.

| # | Command | Needs live first |
|---|---|---|
| 1 | `cargo publish -p aethelgard-ir --locked` | none |
| 2 | `cargo publish -p aethelgard-kicad-lib --locked` | none |
| 3 | `cargo publish -p aethelgard-renode-models --locked` | none |
| 4 | `cargo publish -p aethelgard-svd-hal --locked` | 1 |
| 5 | `cargo publish -p aethelgard-eda --locked` | 1, 2 |
| 6 | `cargo publish -p aethelgard-chaos --locked` | none |
| 7 | `cargo publish -p aethelgard-twin --locked` | 1, 3, 4, 6 |
| 8 | `cargo publish -p aethelgard-evolve --locked` | 4, 6 |
| 9 | `cargo publish -p aethelgard-pincheck --locked` | 1 |
| 10 | `cargo publish -p aethelgard-hwdef --locked` | 1 |
| 11 | `cargo publish -p aethelgard-cli --locked` | 1, 4, 5, 6, 7, 8, 9, 10 |

Each should print, in turn:
- `Packaging aethelgard-<name> v0.4.0`, `Verifying …`, `Uploading …`;
- `Uploaded aethelgard-<name> v0.4.0 to registry crates-io`;
- `Waiting for aethelgard-<name> v0.4.0 to be available at registry crates-io`;
- `Published aethelgard-<name> v0.4.0 at registry crates-io`.

**Steps 4–5 and 7–11 cannot be dry-run one at a time** until their dependencies are live, because the dry run resolves them on crates.io. Step 0's workspace dry run covers all eleven. To dry-run one of them anyway, add `--dry-run` once the dependencies in its row answer 200.

**If a publish times out waiting, or the next one cannot find a dependency:** the index is lagging. Wait until the `curl` check answers `200`, then run the same command again. Never publish a crate twice. See `docs/releasing.md`, "If crates.io's index lags".

## 2. Verify the release

In a clean directory, outside this repository's target directory:

```
cargo install aethelgard-cli --version 0.4.0 --locked --root /tmp/aethelgard-0.4.0
/tmp/aethelgard-0.4.0/bin/aethelgard --version
```

The second command should print `aethelgard 0.4.0 (commit unknown)`. A crates.io build is not told its commit, and needs no telling: the published version is the snapshot (`AET-WO-1802`).

```
/tmp/aethelgard-0.4.0/bin/aethelgard validate < examples/sentinel-03.json; echo "exit $?"
```

Run it in the `0cba84609c59fb761b9993af60fcaded5a0b5c2d` checkout, whose `examples/sentinel-03.json` is specification 37, which 0.4.0 reads. It should print one JSON line starting `{"ok":true,"project_name":"sentinel-03",`, then `exit 0`.

Off the engine image, a command that runs no tool works, as `validate` does. Every tool subcommand (KiCad, ngspice, Renode, Kani) refuses a host whose tools do not hash, file for file, to the pinned image's, as `ToolUnbound`, exit 4 (`AET-WO-4420`). That is by design: use the engine image by its digest for those, as the README says.

## 3. Afterward

- Revoke the token on crates.io.
- Tell the architect. The README's install line is a docs PR after the publish. `main` goes to `0.5.0-dev` by `AET-WO-1803`'s follow-up PR.
- Run `git switch main` to leave the detached checkout.

## What 0.4.0 can do that 0.3.0 could not

0.3.0 read specification 31. 0.4.0 reads specification 37 (`crates/aethelgard-ir/src/lib.rs`, `SPECIFICATION_SCHEMA_VERSION`), so a specification written for 0.4.0 cannot be read by 0.3.0. Each version from 32 to 37 came with one work order: `AET-WO-4310` with `AET-WO-4413` (32), `AET-WO-4415a` (33), `AET-WO-4416` (34), `AET-WO-4415c` (35), `AET-WO-4418` stage 8 (36) and `AET-WO-4415e` (37). Four optional keys came without a version, under `RUL-14`: `board.envelope` (`AET-WO-1325`), `board.placement_budget` (`AET-WO-4431`), `power.rail_monitors[].tie` (`AET-WO-4424`) and `power.port_budgets` (`AET-WO-4423`). An older specification is refused with every change it lacks, listed in the message and in `error.entries` (`AET-WO-1215`).

**Specification and solving**
- Every powered part answers to its own rail's monitor. A rail monitor is declared (`power.rail_monitors`), bound at its part (`monitor_bound`), and may be tied to bind several parts, as "drop-bounded, not Kelvin". The credit comes from the copper, never from the declaration, and a part no monitor holds is named at readiness (`AET-WO-4310`, `AET-WO-4413`, `AET-WO-4416`, `AET-WO-4424`).
- A board declares a fan-out cap per voltage domain (`voltage_domains[].fanout_max_um`, refused as `FanoutUnmet`), a neck for a net class (`net_classes[].neck`), and a power ground (`power.ground_split`: a single-join split with a rated tie, regions as unions of rectangles) (`AET-WO-4415a`, `AET-WO-4415b`, `AET-WO-4415c`, `AET-WO-4415e` to `h`).
- A mechanical envelope (`board.envelope`): an exact outline, mounting holes, fixed parts and keep-outs, placed and routed around, judged from the board file, with the holes in the drill file (`AET-WO-1325`).
- A port's current budget and the JST GH contact rating are judged at `validate` (`AET-WO-4423`).
- `validate` refuses more: a pull-up above the rise ceiling (`PullUpAboveRiseCeiling`), a supply current no load counts (`SupplyCurrentNotCounted`), a domain constraint no rule judges (`UnjudgedDomainConstraint`), an acknowledgement whose condition text has changed since it was written (`ConditionAcknowledgementDrifted`: an acknowledgement now carries its condition's sha256), and an `mcu.part` with no pin table (`AET-WO-4418` stage 8).
- `verify` refuses everything `validate` refuses, before any gate, by the same checks (`AET-WO-4425`).
- Exit 70, an internal error, has one contract on every command: its message on stderr, and its JSON refusal on stdout where the command names the failure (`AET-WO-4428`, `AET-WO-4429`).

**Board generation**
- When no ladder rung routes, `emit` places again, deterministically, within `board.placement_budget` (1 to 64, default 4; a budget of 1 is 0.3.0's behaviour). A refusal says what was searched, and never that nothing fits (`AET-WO-4431`).
- A bound monitor's ground side is routed as its own branch, sense branches keep their clearance, and each gets a derived pour keep-out (`AET-WO-4423`).
- `check fill` measures the ground pour as KiCad fills it. Stitch vias join stranded F.Cu ground pieces to the inner plane, and each piece left unstitched is reported by name (`StitchUnfit`, `StitchRefused`, `StitchCapped`). The join test is held to KiCad's own fill, and the stitch finder sees every F.Cu ground pour (`AET-WO-4423`, `AET-WO-4427`, `AET-WO-4430`, `AET-WO-4432`, `AET-WO-4433`).
- A reference that would land on its own silkscreen is written on F.Fab (`AET-WO-4423`). Sentinel-03 emits in about half the time, with no byte moved (`AET-WO-4414`).
- Sentinel-03 adopts its ground split and a reset supervisor on the radio rail (`AET-WO-4413`, `AET-WO-4423`, `AET-WO-4424`).

**Firmware and the twin**
- Generated firmware waits for each sensor's power-up before its first access, and each sensor model warns on an access inside its power-up time (`AET-WO-4422`).
- The generated SPI driver closes each transfer with `EOTC | TXTFC`. 0.3.0's cleared `EOTC` alone, so on silicon every transfer after the first moved no frame (`AET-WO-3310` F19, found on the bench).
- A generated boot must write its I2C pins open-drain and set the advanced timers' `MOE`, judged from the twin's access log as `drive_access` (`AET-WO-4418` stage 6).
- The DMA model stops a stream as RM0433 says (`AET-WO-4421`). The foreign twin runs the board's declared crystal, not Renode's 8 MHz default (`AET-WO-4417a`). The boot's memory cap is 1 GiB (`AET-WO-4421`).

**Foreign firmware (ArduPilot)**
- A declared DShot output that never saw a frame makes the verdict `not_verified` (`DshotNotReached`, exit 7). A timer that ended at PWM fails, and a firmware's own `MOT_PWM_TYPE` report can fail a run but never pass it (`AET-WO-4418` stage 4).
- Arming is witnessed by the motors. The MAVLink heartbeat is labelled a self-report, and a disagreement fails (`AET-WO-4418` stage 5).
- `check pinout` is never `ok` without `hwdef.h`, and refuses an ELF with no code (`ElfHasNoCode`). `generate hwdef` refuses an external HSE and a bypassed core supply by name (`AET-WO-4418` stage 2).
- Each I2C controller's ledger entry carries its own declared speed (the 2026-12-14 audit, A1).

**Verification and fabrication**
- Plain `verify` with no `--scenarios` is `not_verified` (`NoCampaign`, exit 7), never `pass` (`AET-WO-4418` stage 1).
- Every package carries a `fabrication_ready` row, judged under every fab flag (`AET-WO-4418` stage 1).
- `check erc` and `check drc` refuse a schematic whose embedded symbols are not the pinned library's (`SchematicSymbolNotLibrary`, exit 3) (`AET-WO-4418` stage 3).
- Every tool the engine runs is bound by the sha256 of every file it runs or loads, not by the version it prints. A mismatch is `ToolUnbound`, exit 4. Every verdict records its tools' hashes, and every Renode verdict names its twin (`AET-WO-4420`).
- The tool sandbox reads every tool-written file through one reader, and its reaper has no depth bound (`AET-WO-4419`).
- `extract` credits a monitor's legs and refuses by name a leg it cannot bound (`monitor_leg_unbounded`, `monitor_leg_over_margin`) and a supervisor window it cannot bound (`AET-WO-4423`, `AET-WO-4424`).
- A package states its ladder rung, pour step and outline; `--against-fab` refuses one that does not (`PackageBuiltUnstated`). Motor outputs are coverage targets (`AET-WO-4310`). `check drc` judges mounting holes, keep-outs and fixed parts (`AET-WO-1325`).

**A second chip family, prepared**
- Every gate refuses a part it cannot model, by one kind, `PartNotModelled { part, gate }`, behind a family dispatcher with one arm, the STM32H7's (`AET-WO-5102`, `AET-WO-5105`). The STM32F405 and RP2350 spikes are records, not capabilities.

**Images**
- The tools image pins Tviburi v0.3.0 by hash and writes `/TOOLS-MANIFEST`; the engine image's smoke test proves no release binary carries the test stand-ins (`AET-WO-4420`). It carries ST's STM32F405 SVD (`AET-WO-5106`, `AET-WO-5108`).

## Stricter than 0.3.0

A 0.3.0 user will meet these:
1. Plain `verify` with no `--scenarios` exits 7, `not_verified`, where 0.3.0 printed `pass` (`AET-WO-4418`).
2. A tool whose files do not hash to the pinned image's is refused (`ToolUnbound`, exit 4), whatever version it prints. Off the image, only the commands that run no tool work (`AET-WO-4420`).
3. Sentinel-03's 0.3.0 package is refused, by readiness and by `extract` (`AET-WO-4310`).
4. A specification needs version 37. From 36, an acknowledgement carries its condition's sha256 (`AET-WO-4418`).
5. `validate`'s new refusals above, and `verify` makes every one of them (`AET-WO-4418`, `AET-WO-4425`).
6. A foreign run whose DShot never started is `not_verified`, exit 7, and an arming disagreement fails (`AET-WO-4418`).
7. `check pinout` without `hwdef.h` exits 1, and an ELF with no code exits 3 (`AET-WO-4418`).
8. A schematic with altered embedded symbols is refused at ERC (`AET-WO-4418`).
9. Any MCU but the STM32H7 is refused at every gate by `PartNotModelled` (`AET-WO-5105`).
10. **A firmware must be rebuilt from the hwdef of the engine that checks it,** as in 0.3.0: a firmware built from `0.4.0-dev`'s hwdef, or 0.3.0's, is refused by 0.4.0's `check pinout`, and the refusal names both versions (`AET-WO-4412`, `AET-WO-1802`).

P3's exit gate still waits on the bench rows that need the sensors, and P4's exit is now 0.5.0's (Scotty, 2026-12-29), so this release claims no phase beyond P2 as closed.
