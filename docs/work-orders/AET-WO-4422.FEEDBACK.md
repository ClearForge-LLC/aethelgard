# AET-WO-4422 FEEDBACK

## Step (1), 2026-12-03: measured, stopped

`spike/4422/RESULTS.md` (8cd66c02; predictions 8107cb8d). Ruled 2026-12-03T16:09Z: Q1 held (identity is the hash), Q2 (b) 2.34 ms, Q3 recur after every reset, Q4 admitted, Q5 the soft-reset form; the bench row accepted.

## Step (2), 2026-12-03: built to the ruling

**Built.**
- **The models.** `BMP581.cs` and `ICM42688P.cs` `Reset()` set a power-up dead time from the reset's own virtual time: the machine's creation, or a droop's `machine Reset` (Q3). Within it, an access warns by its own text and goes ahead; the warning fails the firmware's step, the soft-reset form (Q5):
  - BMP581: `access to 0xNN within 2 ms of power-on`, `t_powup` 2 ms (BST-BMP581-DS004-13 rev 1.13, Table 4, pp. 10–11);
  - ICM-42688-P: `bank N access to 0xNN within 1 ms of power-up` (DS-000347 rev 1.9, Table 4 p. 14).
  - Both pins in `aethelgard-twin` `model::OWN` moved with them.
- **The generator** (`svd-hal/src/board/firmware.rs`). It waits once before the first access to any part, for the largest `power_up_us` among the parts present: BMP581 2,341 µs and ICM-42688-P 1,103 µs, each the part's power-up time plus the rail's rise from the MCU's VPOR minimum (1.62 V) to the part's VDDmin (1.71 V) at the slowest ramp the part permits (Q2 (b)). The arithmetic and its citations are in the comment beside it. A board without either part is unchanged.
  - Spins: 152,069 (HSI boards), 161,810 (hse8), 149,840 (16 MHz HSE: hse-crystal-16, sentinel-03, sentinel-03-radio), 149,832 (hse-external-8).
- **The ledger** (Q4). The ICM-42688-P's and BMP581's line citations follow the moved lines. The WAIT row's note says "after its power-up wait (N µs, AET-WO-4422), the bring-up waits once more, …" on a board that has one, and is unchanged on any other.

**Tests.**
- `models_tier2` `an_access_before_power_up_warns`: from power-on, both parts warn by their texts; at 1 ms only the BMP581 does; at 2 ms neither; after `machine Reset` the BMP581 warns again (Q3). Every other `models_tier2` test now starts past the power-up (`POWERED`).
- `twin_tier2` `without_the_power_up_wait_each_first_access_fails_by_its_warning`: the own fixture's firmware with the wait removed fails with both warnings: four `spi_transaction_unwitnessed` (the ICM-42688-P's identity and three configuration writes) and one `i2c_transaction_unwitnessed` (the BMP581's), each quoting its warning.
- `own_models_tier1`: the wait, `settle(152069)`, comes before the first transfer (`buf0`); two waits in all.
- Moved with the wait: `models_tier2`'s two FIFO tests (their timestamps count from the model's reset, now 2 ms before configuration: 12.0, 12.5, 32.0 and 32.5 ms), and `twin_tier2` `f2_a_late_dshot_anchor_fails_by_name` (its planted settle shortened by the wait's 152,069 spins to 1,727,904, so `CEN` is where it was).
- `ledger_tier1`: the WAIT row's note on the own fixture.

**Mutants** (`spike/4422/probe/mutants.sh`, `out/step2-mutants.txt`): 7 of 7 killed.
- M1, M2: either model with no power-up dead time (its pin moved with it, so the behaviour test kills it): `an_access_before_power_up_warns`.
- M3: the BMP581's dead time only at creation, not after `machine Reset`: the same test.
- M4: no wait; M5: the smallest power-up time, not the largest; M6: the wait after the first transfer: `own_models_tier1`.
- M7: the ledger's power-up clause inverted: `ledger_tier1`.

**Image runs** (pinned image, `flock -o`).
- The 14 `with-tools` targets on 9d50c0c1 (16:18–17:33Z): 233 passed, 3 failed: the two FIFO timestamp tests and the late anchor, each moved by the wait as above, then re-run green on aa7ca417 (`models_tier2` 15/15; both `twin_tier2` tests).
- The 10 boards generated, built and booted 100 ms on aa7ca417: all pass (`out/step2-boot.txt`).

**What moved.** The generated firmware of the 10 boards carrying either part (one comment, one `settle` line), and the two pins. No committed output: `fab/sentinel-01-bench` and `ORDERED.sha256` are untouched (neither committed board carries either part).

## Findings

- **F1. The rail is assumed 3.3 V.** `power_up_us` counts the ramp over 2.64 V (10–90 % of 3.3 V). Every board carrying these parts powers them from its 3.3 V domain, but the generator reads no domain (`SolvedTopology`'s devices carry no supply), so a board that puts either part on a lower rail would be under-waited: at 1.8 V the BMP581's allowance is 0.625 ms, not 0.341. Proposal: a later WO plumbs the device's supply domain into the solved device, and the allowance reads it; until then, a refusal of either part on a domain below 3.3 V would make the assumption a rule.
- **F2. `ledger.rs:1886`, outside the admitted range.** It cites `BMP581.cs` L193 and L221, which moved to L202 and L230 with the model's new lines. It is the same kind of citation Q4 admitted (1871–1881), so I moved it with them, and changed nothing else on that line.
- **F3. Bench row (accepted 16:09Z), for the docs PR.** On Sentinel-02-bench, scope VDD_3V3 against NRST from power-on: the rail's 10–90 % rise, and the time from VDD = 1.71 V to NRST release. Then, at the first access after the wait, read the BMP581's `INT_STATUS.por` (expect 0x10) and the ICM-42688-P's `WHO_AM_I`. The measured ramp lets a later WO shorten the wait on evidence.
- **F4. The twin runs the spin about 1.9× silicon** (step (1)'s stand-ins). A silicon-sized wait over-covers the twin's dead time by 1.5–2 ms, so the twin cannot show that the wait is tight, only that it is not short. That is the bench row's job.
- **F5. Kit.** `aethelgard build` refuses an existing ELF (`UnwritableOutput`), so the step (1) kit's `gen` now removes the old ELF first. My first step (2) regeneration booted step (1)'s ELFs against the new models and failed, which was the planted case by accident, not the build.

- **F6. `ci/test-weights.tsv`, outside the fence.** The shard plan refuses a lock-serialised binary's test with no row, so the gate stopped on the two new tests. Their rows are estimates copied from each one's nearest shape (8.150 s and 6.891 s), marked for the next refit as 4421's were. A mechanical follow-on of adding a test, nothing else in `ci/`.

## Adversarial pass

- **A1. The first access is not a sensor's.** The wait sits before the first transfer of any kind (`buf0`), so it covers every part, the unmodelled ones' identity reads included (they come last). Held by `own_models_tier1`'s order assertion (M6).
- **A2. A firmware we did not generate reads early.** It fails by the models' warnings, not by the generator: the planted `twin_tier2` test is the generator's own firmware with the wait cut, so it fails on the model's rule alone.
- **A3. After a droop.** The dead time runs from each `machine Reset` (Q3, M3), and the regenerated firmware waits on every boot; the three BOR-recovery fixtures on these boards recover (`board_tier2`, `twin_tier2`, green).
- **A4. The reset's time is read without `SyncTime`.** No CPU runs during a reset, so the local time source is the machine's. If it ever lagged, the dead time would end early (lenient), never late; the Q3 assertion holds either way. A residual, not a finding.
- **A5. Foreign firmware.** ArduPilot first touches a device at 170 ms on Sentinel-03 (step (1) §4), so no foreign verdict moves; CI's `foreign-judge.sh` holds it.
- **A6. The rail.** F1: the allowance assumes the 3.3 V domain every board uses.

## Reduction pass

Diff-sized. Kept: `Read.power_up_us` (the one way `main_rs` sees the parts present; computing it from the solved devices again would duplicate `reads`'s walk); the ledger's `first` clause (the note must stay true on a board without either part); `models_tier2`'s `run` / `run_from_power_on` split (every old test needs the powered start, the new one must not have it). Removed nothing: the two power-up constants in the models are each used once and cited where they stand.
