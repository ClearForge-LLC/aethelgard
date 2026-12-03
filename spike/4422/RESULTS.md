# AET-WO-4422 (1): results, and the stop

Measured 2026-12-03 on `wo/aet-4422-sensor-powerup` from `main` d4e01bdd, after the predictions (`PREDICTIONS.md`, 8107cb8d). Nothing in `crates/` or `models/` changed.

The kit is `probe/image.sh`, in the pinned image under `flock -o`. Outputs are in `out/`:
- `boot.txt`: each of the 10 specifications' generated firmware booted for 100 ms;
- `sweep.txt`: the same firmware in windows from 20 µs to 80 ms;
- `standin.txt`: two boards' firmware with the wait added by hand, in scratch;
- `foreign.txt`: ArduPilot on Sentinel-03;
- `generated.txt`: each generated `main.rs`'s wait, its first access, and its hashes;
- `documents.sha256`: the documents cited below.

## 1. The table

| Question | Answer | Evidence |
|---|---|---|
| **BMP581 power-on to first access** | **`t_powup` 2 ms max**: "time to first communication after both VDD > VDDmin and VDDIO > VDDIOmin" | Bosch BST-BMP581-DS004-13 rev 1.13, Table 4, pp. 10–11 (read rendered). §4.3.9 p. 18: "the host should not initiate any communication … before" `t_powerup` |
| **ICM-42688-P start-up to register read/write** | **1 ms max**, "from power-up" | TDK DS-000347 rev 1.9, Table 4 p. 14, POWER-ON RESET (read rendered). Note 1: based on characterization, not production tested |
| **Are those documents held?** | Yes, by hash, though not under `~/.cache/aet-held/` | The copies in `~/.cache/aet-ds/aet-4220/ds/` (also `~/.cache/aet-4230/ds/`) are byte for byte the files `crates/aethelgard-ir/data/parts.json` already cites: sha256 `ddcf4202…` and `9c6b57b0…`. 4418's "held nowhere" (§8 Q1) meant no copy under `aet-held`; both figures are in documents the repository cites |
| **What the existing wait covers** | Data start-up, not power-up | `parts.json` `settle_us`: the BMP581's 10 ms covers `t_startup_deep` 4 ms plus two 1.05 ms conversions; the ICM-42688-P's 20 ms is twice the accelerometer's 10 ms typical. Both count from the last wake-up write (`AET-WO-4230` R6) |
| **Where the first access is today** | The first transfer after bring-up, at 20–200 µs of twin time on all 10 boards | `out/sweep.txt`: identity reads are witnessed by 20 µs to 200 µs. Nothing before `buf0` touches a sensor: supply, clock, option read, kernel select, GPIO and bus init (`out/generated.txt`) |
| **The wait's size** | **2 ms**, the largest power-up time present. Every one of the 10 boards carries a BMP581, so the ICM-42688-P's 1 ms never governs | Rows 1 and 2 |
| **Where the wait goes** | One wait, before the first scripted transfer (`buf0`), in `svd-hal/src/board/firmware.rs`, beside the existing `settle_line`. The bring-up's own time is not credited. The data wait stays as it is | R6's reading (the parts power up together) applied to power-up |
| **Its spins** | `ceil(2000 µs × core_fastest)`. HSI boards: 129,918. hse8: 138,240. hse-crystal-16, sentinel-03 and sentinel-03-radio: 128,014. hse-external-8: 128,007. These follow from `settle_spins` and each board's existing 20 ms or 10 ms count | `out/generated.txt` |
| **Twin time of the wait** | About 1.9× silicon: a 2 ms silicon wait lands the identity reads between 3 and 4 ms of twin time | `out/standin.txt`: not at 3 ms, all at 4 ms, on both stand-ins. The existing data waits show the same ratio (`out/sweep.txt`: a 20 ms wait lands its data reads between 35 and 40 ms, a 10 ms one between 15 and 20 ms; `ledger.rs`'s 1.92) |
| **Margin against a 2 ms model dead time** | 1.5–2 ms of twin time | Rows 8 and 9 |
| **Cost on the boots** | +2 ms on silicon. About +4 ms of twin time to every boot. Each boot still passes inside its 100 ms window | Stand-ins: sentinel-02-bench passes from 45 ms (was 40), sentinel-01-ext-bmp581 from 30 ms (was 25). Today's pass windows are 25–50 ms (`out/sweep.txt`) |

## 2. t = 0

- **The twin's t = 0 is the MCU's reset release.** `Reset()` runs when the machine is created.
- **No specification declares the rail's rise or its time to reset release.**
- **Held facts:**
  - **STM32H753 (DS12117 rev 10, Table 16 p. 107):**
    - VPOR rising is 1.62 / 1.67 / 1.71 V (min / typ / max);
    - `tRSTTEMPO` is 377 µs **typical only**;
    - VDD rise time rate may be 0 to ∞ µs/V (Table 15 p. 106).
  - **The sensors:**
    - VDDmin is 1.71 V on both parts;
    - BMP581 supply ramp (10–90 %) is max 10 ms (Table 4 p. 10);
    - ICM-42688-P supply ramp is max 3 ms (Table 4 p. 14).
- **"Together" is nearly conservative, not exactly.**
  - The MCU may leave reset with VDD at 1.62 V, before either sensor's clock starts at 1.71 V, and its 377 µs has no minimum to credit.
  - At the slowest ramp a part permits (the BMP581's 10 ms on a 3.3 V rail, about 0.26 V/ms), 1.62 → 1.71 V takes **about 0.34 ms**. At the ICM-42688-P's 3 ms it takes about 0.10 ms.
- **Two boards hold more.**
  - Sentinel-03 and sentinel-03-radio declare a TLV803S (U12) on VDD_3V3, the sensors' own domain. Its threshold VIT– is 2.87 V min, and it holds reset for td 120 ms min (TI SBVS157E p. 6).
  - On those boards, silicon powers the sensors at least 120 ms before the MCU runs.
  - The twin does not model the supervisor's delay, so its t = 0 stays the stricter reading.
- **What the twin should assume (lean):** the sensors' power-up counts from the twin's t = 0, the MCU's reset release, with no credit for the bring-up before the first access. This is the work order's conservative reading.
  - **Option (a), the lean:** the wait is the largest `t_powup`, 2 ms.
  - **Option (b), strict:** add the ramp allowance from the slowest permitted ramp, 0.34 ms, so 2.34 ms. Every figure in it is held; it costs 0.34 ms of silicon time.
  - **Option (c), not adopted:** credit a declared supervisor's td. It would exempt only the Sentinel-03 pair, and it makes the wait depend on a part the generator does not otherwise read.

## 3. A droop's reset repeats the dead time

- A declared droop's reset is rendered as `machine Reset` (`renode.rs:918-929`, `assert_reset`), which also runs both models' `Reset()`. A dead time set there from the current virtual time recurs after each brown-out reset.
- The regenerated firmware waits again on every boot, so the three BOR-recovery fixtures on these boards still recover:
  - `bor-recovery/ext-bmp581-droop-bor3`;
  - `logger-droop-bor3`;
  - `s02-shaped-droop` (`twin_tier2.rs:5272`, `:5281`).
- Their windows are timed from the boot word (`from_boot_word_ns`), so they move with the boot.
- On silicon, the 2.4 V floor of those droops stays above both sensors' 1.71 V VDDmin, so no sensor would power-cycle. The model would be stricter than the part, at no cost to the generated firmware. **Question Q3** below.

## 4. Foreign firmware

- ArduPilot on Sentinel-03 (`s03-arducopter.elf`, sha256 `d48c0090…`, from 4418's V1 kit) makes its first device access at **170 ms**, to U4, the flash. The BMP581's identity comes at **618 ms**. The ICM-42688-P is not touched within 1 s (`out/foreign.txt`).
- Both are far past a 2 ms dead time, so **no foreign verdict moves**: `ci/foreign-judge.sh` runs 5 s windows.
- The short windows fail only because they end before the firmware reaches a device, as they did before this work order.

## 5. What moves

**Committed outputs: none.**
- Neither committed board (`boards/sentinel-01`, `boards/sentinel-01-bench`) carries either sensor.
- The 11 specifications' firmware is generated at test time.
- A boot verdict carries the firmware's and the specification's sha256, never a model's pin (checked on `out/*-boot.json`). So `fab/sentinel-01-bench/package/MANIFEST.json` and `ORDERED.sha256` (10 of 10) do not move.
- The `i2c-spi-bench` template refuses until a person fills its citations. Its body is `examples/sentinel-02-bench.json` (`init.rs:29`), so it moves only as that board's generated firmware does.

**Generated, at test time** (`out/generated.txt`), on all 10 boards:
- `main.rs` gains one comment and one `settle(N);` line before `buf0`. `fn settle` is already present on all 10.
- Each ELF, and each boot verdict's `firmware.sha256` and `image_sha256`, moves.
- Every step's virtual time moves by about 4 ms.
- No pass or fail changes (stand-ins).

**Pins:**
- `crates/aethelgard-twin/src/model.rs:62-73` `OWN`: both models' sha256, when `Reset()` and the access check change (BMP581 `7fa329f0…`, ICM-42688-P `17c75a52…`).
- `OWN_PERIPHERALS` does not move.

**Tests that pin the generated text or drive the models** (all inside the fence, as "their tests and fixtures"):

| File | What it pins | Effect |
|---|---|---|
| `crates/aethelgard-cli/tests/own_models_tier1.rs:32-52` | exactly one `    settle(`, and its order between the configuration and the data reads | moves |
| `crates/aethelgard-svd-hal/tests/board.rs:468-469` | exactly one `    settle(` | moves |
| `crates/aethelgard-svd-hal/tests/hse_bringup.rs:164, 179` | `contains` | stays true |
| `crates/aethelgard-cli/tests/twin_tier2.rs:2505, 4250-4251` | edits to the settle line (a planted early data read) | each needs its anchor checked |
| `crates/aethelgard-cli/tests/twin_tier2.rs:5272, 5281` | droop recovery | see §3 |
| `crates/aethelgard-cli/tests/models_tier2.rs` (14 tests) | drives both models from t = 0, an I2C or SPI access before any `RunFor` (e.g. `:272-273`) | every test that touches either model inside 2 ms needs a leading wait |

**Outside the fence (Q4):**
- `crates/aethelgard-cli/src/ledger.rs:1871-1881` cites `models/renode/ICM42688P.cs` by line (L198–201, L200, L287). Those lines shift if the access check grows.
- `ledger.rs:1921-1946`'s row says "the bring-up waits once, after every scripted device's configuration …", and `crates/aethelgard-cli/tests/ledger_tier1.rs:306` asserts that text. With a second wait it is no longer true.

## 6. Predictions against results

| # | Result |
|---|---|
| P1 | **Held:** 2 ms max, `t_powup`. It is its own row, beside `t_soft_res` |
| P2 | **Held:** 1 ms max, "from power-up" |
| P3 | **Held:** the 10 ms and 20 ms cover data start-up, and the existing wait stays |
| P4 | **Held:** both figures are in the copies the repository already cites by hash |
| P5 | **Held, with a qualification:** "together" is the lean, but the MCU's POR minimum (1.62 V) under the sensors' VDDmin (1.71 V) leaves up to about 0.34 ms uncovered (§2, option (b)) |
| P6 | **Held:** one wait before the first transfer |
| P7 | **Held for generated firmware.** I had thought a committed verdict might move: none does (P11) |
| P8 | **Wrong in direction:** the twin runs the spin about 1.9× *longer* than silicon, not shorter. So a silicon-sized wait over-covers a dead time in the twin, never under-covers |
| P9 | **Held:** +2 ms on silicon, about +4 ms in the twin, no verdict changes |
| P10 | **Held:** the `OWN` pins and `ledger.rs`'s line citations, the latter outside the fence. Also its "waits once" row (not predicted) |
| P11 | **Held:** no package moves |

**Not predicted:** the droop reset repeating the dead time (§3), and the `models_tier2` harness touching both models at t = 0 (§5).

## 7. The stop: questions for the ruling

1. **Q1, the documents.** The two datasheets are held by hash in `parts.json`, not under `~/.cache/aet-held/`. Is a copy that matches a repository citation's sha256 "held" for this work order? Lean: yes. Copying them into `aet-held` is the operator's call, not mine.
2. **Q2, the wait's size and t = 0.** (a) 2 ms, the largest `t_powup`, from the twin's t = 0; or (b) 2.34 ms, adding the slowest permitted ramp from VPOR min to VDDmin. Lean: **(a)**, the work order's conservative reading. Its gap is under 0.34 ms against a typical 377 µs `tRSTTEMPO`, and it goes in the bench row. Take (b) if a typical-only figure must not be relied on.
3. **Q3, dead time after a droop's reset.** The models' `Reset()` also runs on `machine Reset`. Let the dead time recur after every reset (stricter than silicon at a 2.4 V floor, and free for generated firmware), or only after the first (needs the model to tell power-on from reset)? Lean: recur. It is one rule, and the firmware waits on every boot anyway.
4. **Q4, the fence.** `ledger.rs`'s line citations into `ICM42688P.cs`, its "waits once" row, and `ledger_tier1.rs:306` are outside the fence and become untrue. Lean: admit those three into (2)'s fence. They describe the wait this work order adds.
5. **Q5, the access check's form.** The soft-reset path warns and lets the access go ahead, and the warning fails the step. The work order says "refuses … by name, as the soft-reset path already behaves". Lean: the same form, with its own text ("access to 0x.. within 2 ms of power-on"; ICM: "… within 1 ms of power-up"). The judge already fails a step on a model warning.

**Bench row (for silicon to confirm):** on Sentinel-02-bench, scope VDD_3V3 against NRST from power-on: the rail's 10–90 % rise, and the time from VDD = 1.71 V to NRST release. Then read the BMP581's `INT_STATUS.por` (expect 0x10) and the ICM-42688-P's `WHO_AM_I` at the first access after the 2 ms wait.

## 8. The ruling (2026-12-03T16:09Z), Q1's record

Q1 ruled: a copy whose sha256 equals `parts.json`'s citation is the cited document. The copies read here:

| Document | Path read | sha256 (= `crates/aethelgard-ir/data/parts.json`) |
|---|---|---|
| Bosch BST-BMP581-DS004-13 rev 1.13 | `~/.cache/aet-ds/aet-4220/ds/baro/bmp581.pdf` (the same bytes in `~/.cache/aet-4230/ds/bmp581.pdf`) | `ddcf4202c4fdf2ab6ad86f22b67ba4d2471d76b9ce510397cacfe398400ab439` |
| TDK DS-000347 rev 1.9 | `~/.cache/aet-ds/aet-4220/ds/imu/icm42688p_ds.pdf` (the same bytes in `~/.cache/aet-4230/ds/icm42688p_ds.pdf`) | `9c6b57b0a2e45cf0251dd2423878573bd4da46e0cc2faa93dc558c28af51300a` |

Q2 was ruled (b), Q3 recur, Q4 admitted, Q5 the soft-reset form; the build is in `docs/work-orders/AET-WO-4422.FEEDBACK.md`.
