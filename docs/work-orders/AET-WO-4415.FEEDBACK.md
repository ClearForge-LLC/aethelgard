# AET-WO-4415 FEEDBACK: the single-join ground split, with the supply-path levers

Builder: the 4415 builder, 2026-11-29. Branch `wo/aet-4415-ground-split` from `main` `e661f775`, with `main` `6be7d1ee` (4414) merged in. This file is opened at part (1) and is finished at the work order's close.

## Findings

**F1. The supply gate counts copper in whole 62.5 µm cells, so a track's bound width moves in steps of 156.25 µm drawn** (the architect's 05:42Z ruling: a finding about the gate's resolution, not a defect).

- **How the gate counts width:**
  - `copper()` counts a cell (`PITCH_NM`, `supply.rs:1277`) only when the whole cell lies inside the etched stadium (`in_union`, `:260`).
  - The stadium's half-width is 0.4 W at 200 ‰ etch (`:763`).
  - Router tracks lie on the 125 µm grid, which falls on cell boundaries.
  - So the counted width is **125 µm × ⌊0.4 W / 62.5⌋**.

| Drawn width W, µm | 200 | 300 | 400 | 500 | 750 | 1,000 |
|---|---|---|---|---|---|---|
| Counted width, µm | 125 | 125 | 250 | 375 | 500 | 750 |

- **A 300 µm class therefore bounds exactly as 200 µm does.**
- **Bends and diagonals add about 12 %.** On both routed Sentinel-03 boards, U1's 200 µm fan-outs fit 8.56 mΩ/mm, against 7.67 for a straight 125 µm track (`spike/4415/data/perpin.txt`, `bands.py`).
- **The bound stays sound.** It is conservative: it is never under the copper's true resistance.
- **The cost is pessimism**, largest on narrow track: 200 µm drawn is priced at 125 µm counted, against 160 µm etched.
- **For future class choices:**
  - The counted width steps up at W = 156.25 n µm drawn. The smallest whole-µm widths that reach each step are 313, 469, 625 and 782 µm. A width just under a threshold counts as the step below: 312 µm counts as 125 µm, the same as 200.
  - **Measured (M2):** `VDD_3V3_RF` at 550 µm drawn routed the same 55.12 mm, 2-via path as at 500 µm, and its bound is the same 179,400 µΩ. Both count as 375 µm.
  - Any width estimate should use the counted width, not 0.8 W. `PREDICTIONS.md` P3 did not, and under-counted every track by 12–30 % (corrected in `PREDICTIONS-2.md` §2).
- **A finer pitch** would tighten the bound at the cost of the gate's time. That is out of this work order's scope and recorded for the backlog.

**F2. The survey's lever list was stale by one board change.**
- `spike/4413/survey-ground.md`'s figures predate U32 (`86a1f280`).
- On `main` the split binds on `VDD_3V3`, not on `VDD_3V3_RF`.
- Part (1)'s re-check on current `main` caught it, and the 04:46Z ruling widened the levers to the domain that binds.

**F3. The worst pins on both routed boards are the ones `route_ground`'s goal lets reach a via through other pads' copper** (`route.rs` `route_ground`: `joined.contains(&n)`).
- U1.33 and U1.32 reach their via through C3.1 and U1.30.
- U1.130 reaches its via through C19.2 and C16.2.
- So a later part's routing contention moves the supply bound with no endpoint moving. L-V1's cap (ruled 05:42Z) turns that silent movement into a refusal by name.

**F4. A 1.0 mm fan-out cap is not drawable on Sentinel-03 as placed. 1.5 mm is** (probe P, `spike/4415/PROBE-P.md`; the 08:02Z ruling: the board follow-up declares 1.5 mm).
- **What P3 did:** joint via-site assignment over each run of consecutive power pins, plus a per-pad hold.
- **What it reached:** every one of U1's 26 power pins and both of the gate's terminals within 1.25 mm.
- **The 10 that miss 1.0 mm:**
  - `GND`: U1.38, U1.51, U1.61, U1.83, U1.94, U1.120 and U1.130 at 1.125 mm, and U1.16 at 1.25.
  - `VDD_3V3`: U1.30 at 1.25.
  - The return terminal: U11.1 at 1.125.
- **The cause is geometric:**
  - At 0.5 mm pitch, a 750 µm and a 600 µm via need 0.875 mm between centres, so one pin of each `VDD_3V3`/`GND` neighbour pair takes a second inward row, 1.125–1.25 mm routed.
  - The outward sites are held by the decoupling capacitors' pads (C2, C3, C8, C9, C19, C38) at 0.6–0.8 mm.
  - A 1.0 mm cap would need those capacitors moved off U1's outward sites, which is placement (`AET-WO-1325`).

**F5. `extract` drops a supply refusal's `id`** (`crates/aethelgard-cli/src/extract.rs`: `Err(r) => return refuse(r.kind, r.message, …)`; the CLI is outside 4415a's fence).
- `supply::supplies` returns `Refused { kind, id, message }`, and `FanoutUnmet` sets `id` to the domain. The CLI's JSON error carries only `kind` and `message`.
- Every supply-gate refusal is affected the same way, not only 4415a's. Stage a's message names the domain in its first words (`` `VDD_3V3` declares fanout_max_um … ``), so nothing is lost to a reader, but a tool keyed on `id` sees none.
- Passing `r.id` through is a one-line change for a work order that owns the CLI.

**F6. The version bump moves the S01-bench fab package, which is the architect's write** (the 08:02Z ruling: "I dispatch the write for any package that moves").
- `fab/sentinel-01-bench/package/` (`MANIFEST.json`, `FAB-NOTES.md`) binds the version-32 specification's sha256.
- `bench_board_tier1`'s `the_committed_package_is_bound_to_its_specification_scenarios_and_emit` fails on stage a's PR until the dispatched write lands, as it did for 4413.

**F7. The cap's walk counts no length across a pad it passes through** (`supply.rs` `Exits`, as `spike/4415/data/perpin.py` reads it, and as probe P's 1.5 mm figures were measured).
- **Measured** (`spike/4415/4415a/f7/padspan.py`, each crossed pad charged its larger side, an upper bound):
  - **On `main`'s Sentinel-03 board:** 11 of the 28 walks cross a pad. The worst is U1.130, read at 4.625 mm through C16.2 and C19.2, at most 7.945 mm with the pads charged; U1.33 is 5.5 mm, at most 7.595.
  - **On probe P3's board,** the one the 1.5 mm cap is ruled on: **none of the 28 walks crosses a pad,** so its figures are track to via exactly.
- The cap grants no credit, so this can only make the cap more lenient. The supply bound is untouched.
- If a stage relies on the cap meaning "this many mm of track and pad", the walk should count the pad's own span. That changes P's figures, so it would be measured before it is ruled.

**F8. Probe P's search let its trials bias one another, and the laying, through the router's history** (fixed in 4415b; `Router::assign`).
- **The mechanism:** a trial's blocked soft search calls `blockers`, which raises `history` (the negotiated-congestion cost). The probe never restored it.
- **What it did:** later trials, and the laying of the chosen trial, ran on costs the earlier trials had raised.
- **Measured on a planted ring** (`route.rs` tests): a pad that reaches a via in 0.625 mm before the trials took 1.875 mm after them, and the chosen assignment did not lay as scored.
- **The fix:** each trial, and the chosen laying, starts from the run's history.
- **On Sentinel-03 it changed nothing:** the 28 lengths and the board hash are P3's either way.

**F9. A held fan-out can strand a neighbouring pad, and the router then refuses by name.** Backlog lever (the 15:33Z ruling).
- **The planted case:** `route.rs` test `a_pad_only_held_fan_outs_block_is_refused_naming_them`. A ring at 0.5 mm with alternating `GND`/`VDD` plane pads, all connected and all held, is refused `Unroutable` with `<what>: only held fan-outs of <nets> stand in the way (a declared fanout_max_um)`; the test asserts that text and that no pair is named. With pads 1–6 held (measured before F8's fix), the text was `cannot take U pad 5 to a via: only held fan-outs of VDD stand in the way (a declared fanout_max_um)`.
  - Holding almost any covered set strands the next pad's exit: [0] alone routes; [0, 1], [1, 2] and [2, 3] each strand a neighbour.
- **What the router does:** it never rips held copper, so it refuses `Unroutable` by name. Before that message existed, the refusal blamed "the fixed copper of the pair" when no pair existed.
- **On Sentinel-03 itself** (`spike/4415/4415b/out/ripups.txt`), with the 1.5 mm cap: 7 of the 16 rungs refuse with `/EXT_SDA`: `cannot reach U1 pad 70: only held fan-outs of VDD_3V3 stand in the way`. These are every bounded-first rung but one.
  - The ladder emits from the 9 that route, and its board is P3's.
  - I first wrote that Sentinel-03 was unaffected. That was wrong; the rung-by-rung count corrected it.
- **Why:** the search scores the covered pins only, never their uncovered neighbours.
- **The lever:** score each run's uncovered neighbours as well, or let held copper be taken up and laid again. A pair's copper allows neither.

**F10. Stage b came out past the "about 600" stop:** about 650 new code lines, 136 moved and 250 tests, after the reduction pass.
- I built it whole, though the start note said I would propose the split before building b2.
- The 15:33Z ruling accepted it whole. Next time I stop at the point I named.

**F11. Under the cap, capped Sentinel-03 depends on one rung** (the architect's 18:02Z review of #433).
- With `fanout_max_um` 1,500 on `VDD_3V3`, every bounded-first route call refuses at `/EXT_SDA` but rung 7 at step 1, the one the ladder chooses (`spike/4415/4415b/RESULTS.md` §6).
- The choice is unmoved, but there is no second bounded-first rung behind it.
- **F9 moves up.**
- **The standing rule:** stage c and every later stage re-read the choice set on each capped run, and report it if it shrinks.

**F12. A listed part with no courtyard cannot neck** (c1; for c2).
- KiCad's `intersectsCourtyard` and `route::track_meets` both find nothing for a footprint without one, so a declared neck there would neck nowhere, and nothing says so.
- **c2 should refuse it by name** (e.g. `NeckPartNoCourtyard`), since the router is what would otherwise silently lay the class width at that pad.

**F13. `bump.sh` stops at svd-hal's `board` test on a first blessing pass** (4415c's bump 34 → 35).
- Under `AETHELGARD_BLESS=1` the test wrote the new files, and a test in the same run had already compared against the old ones. The second run passes.
- `set -e` then skipped the remaining blesses, which I finished by hand. `moved-by-version` showed every file moved by its version alone.
- A later bump should run each bless twice, or bless before comparing.

**F14. `supply_tier1`'s block can run past a 60-minute job, on `main` as on #437** (the 2026-11-30T00:47Z ruling; #437's run 46320500412 cancelled shard 2 at 60 min).
- **c1 is not the cause:** on Furnace, in the image, 4 test threads, one at a time, the block ran 1506.68 s on `main` dad5ad19 and 1511.14 s on c1 55e97250 (+0.3 %), every test within 10 s of its offset. On CI the same `extract` invocations ran 1–18 % apart between dad5ad19's run and #437's, inside runner noise.
  - Furnace's 20 cores are not a 4-vCPU runner, and the gate spawns a thread per pad, so this shows c1 adds no cost. It does not explain CI's slow mode (1912 F2, still unmeasured).
- **Placement did not move:** shard 2 is the block alone, planned 1650 s on both heads.
- **The block on `main`:** 1078 s before 4415a, then 1458–3115 s over six green runs. dad5ad19's shard 2 took 55 min start to end; #437's was cancelled 3207 s into its step.
  - The row was 4415a's ESTIMATE, never refit. It is refit here to 3116 s (REFIT RULE 3 and 5), which moves no placement: the block is indivisible and alone.
- **Why it is long:** the test step is one serial chain. libtest starts the tests in name order on 4 threads, so `sentinel_03_on_rule_sized_vias_bounds_every_return`'s Sentinel-03 extract (about 1900 s on CI) starts only once s024l's three extracts free a thread.
  - `a_limit_on_a_domain_the_load_does_not_use_is_refused` spends a full Sentinel-03 extract (2192 s on CI) to reach a `SupplyTerminalMissing` refusal.
- **The fix (ruled (b), 2026-11-30T02:17Z):** the binary is split along its two board families, each its own block.
  - `supply_tier1` keeps Sentinel-03's 11 tests and `supply_four_layer_tier1` takes s024l's 3. The helpers both use moved to `tests/common/supply.rs`. Every test and helper is byte-identical but for `pub`.
  - **On Furnace,** in the image, 4 test threads, one at a time: 1095.74 s and 303.36 s, against the whole's 1506.68.
  - **Their rows are ESTIMATES,** 2266 and 628: each Furnace time times the whole block's CI-worst / Furnace ratio (2.068). They are to be refit from #437's first CI run.
  - This fixes a `main` condition too.
- **For the weights refit work order (the 02:17Z ruling): refuse before the bound.** `a_limit_on_a_domain_the_load_does_not_use_is_refused` spends a full Sentinel-03 extract (2162–2193 s on CI) to reach `SupplyTerminalMissing`.
  - That is the shape of `bench-package-s03-bound`'s 42-minute refusal: a refusal that arrives after the expensive work.
  - A missing terminal can be refused before the bound runs.
  - **Refit (the 05:02Z ruling, in c2):** #437's green run 46350292627 (039b0d69) measured `supply_tier1` 1192.27 s and `supply_four_layer_tier1` 304.70 s (libtest `finished in`). The rows are 1193 and 305. That run sat at 1.09× and 1.00× Furnace, where the whole block's worst `main` run sat at 2.07×: one sample each, so the next refit keeps the worse.

**F15. With the RF class declared, the capped ladder loses every bounded-first rung** (c2; F11's standing rule, `spike/4415/4415c/RESULTS-c2.md` E5).
- **Capped 1.5 mm, `VDD_3V3_RF` at 1,000 µm necked at U31:** 7 of 16 calls route, all not bounded-first. The ladder chooses **rung 2 at step 1**, where `main` chose rung 7 at step 1.
  - Seven bounded-first calls refuse at `/EXT_SDA` ("only held fan-outs of `VDD_3V3` stand in the way"), and rung 7 at step 1, F11's lone survivor, at `/NRST`.
- **Uncapped, the same class:** 10 of 16 route (`main`: 15), and the ladder still chooses rung 7 at step 1. The wider track takes room: `VDD_3V3_RF` cannot reach C94 pad 1 on two calls, and three more pass the work bound.
- **This is F11 come due.** F9's lever (scoring a run's uncovered neighbours) is what would give the bounded-first rungs back. The board follow-up that adopts the class and the cap together should weigh it before adopting them.

**F16. The keep-clear covers B.Cu, which KiCad's rule may not** (c2).
- `route::necks` and the reader judge a track on either layer against a part's F.CrtYd courtyard, so the router keeps the class off both layers there.
- MEASURE-Q2 measured `intersectsCourtyard` on F.Cu only. If KiCad does not count a B.Cu track against a front courtyard, the B.Cu keep-clear costs routing room under the part and is never wrong. A one-case measurement in the image would settle it.

**F17. `NeckUndeclared` also fires for a pad beside a listed courtyard, where listing its part is not the remedy** (c2, the adversarial pass).
- The check refuses any pad of a necked class that no track of the class's width can end at, on an unlisted part. A pad within the class's half-width of a listed courtyard (a decoupling capacitor tight against U31, say) meets it too: a track of the class's width ending there would meet U31's courtyard.
- The refusal names the part and pad, as ruled, but says the neck does not list it. Listing it would neck at its own courtyard and leave U31's yard in the way. The remedy there is placement. The message could say which courtyard is in the way.
- Sentinel-03 has no such pad: E1 drew with U31 alone.

**F18. Stage d's split path in `supplies()` is unreached until stage e** (Q-d4, ruled 10:47Z: "name the one unreached line").
- **The one line:** `power_ground()` returns `None` (`supply.rs`, `fn power_ground`). Stage e replaces its body with `power.ground_split`'s net.
- **What it leaves unreached, named rather than hidden:** the `Some(n1)` arms in `supplies()`, 30 lines of glue:
  - the `joins()` call with its guarded list (the load, and the shared module);
  - each domain's child regulators' ground pins added to its entry, and its regulator's ground pin as its exit;
  - a battery-fed regulator's entry on either net, with `power.input`'s connector ground pads as its exit;
  - the dispatch to `split_charge`, and `Gate::split`.
- **Every rule below that seam is reached by planted boards:** `joins` (the count, the per-part minimum, `GroundSplitUnjoined`, `GroundSplitLoadPin`), `ends` and `split_charge`. Their mutants are killed (`spike/4415/4415d/RESULTS-d.md`).
- The glue's mutants are listed for stage e to kill, on its planted specification and at h's fixture.

**F19. Today's charge leaves a child regulator's input at its parent's other consumers' pads** (D6; a finding on `main`'s model, not a d change, `INV-08`).
- `supplies()` charges another domain k's load at its consumers' ground pads, and its consumers exclude any regulator fed from k. k's load includes that regulator's input, which enters at the child's own ground pin. So the charge can be under the truth when the child's pin is farther from the return pin than every other consumer's.
- **No committed specification reaches it:** of the 195, three declare `drop_limits`, two of them with a `GND` plane, and neither has a regulator fed from another's output. The one chained tree, `sentinel-02-power.json` (U12 from `VDD_3V3`), has no `GND` plane, so the gate charges no other current there.
- **d's split path includes the children** (their ground pins enter k's load). The fix on `main`'s path moves no committed byte today, but it is a change to the charge, for a work order that owns it.

**F20. A connector with ground pins on both nets counts as a join** (D2 case 5, a prediction missed).
- I predicted J6.6 left on `GND` would keep J = 1. `joins` counts every part with pads on both nets, so J6 itself becomes a join: J = 2, and its current is charged at R70.1's bound, not 0.
- That is conservative, as a capacitor is (Q-d2). A connector's pins are not joined on the board, but its peer may join them, so the count must hold it.
- It costs the zero on any board that leaves one ground pin of a split port on `GND`. The board follow-up should put a port's ground pins all on one net.

**F21. In d's split path, a child regulator whose ground pin is missing from the table, or on neither ground, drops out of its parent's entry unnamed** (d's adversarial pass; for stage e).
- The glue follows today's pattern (`continue`, `if !g.is_empty()`): the parent's load is then charged at its other consumers' pads.
- The sound choice is to name it as unread and charge the load at the return's own bound. It is unreached until e, and e should do it there, with a planted specification to prove it.
- **Also for e:** the judged regulator's ground pin, or the load's, on the power ground is refused today as `TerminalMissing` or `SupplyTerminalMissing`, before `GroundSplitLoadPin` can name it. e's `GroundSplitGateReturn` refuses the first from the declaration.

**Stage d, the passes** (`spike/4415/4415d/RESULTS-d.md`):
- **Adversarial (a fresh reviewer, from the commit's git objects):** one latent bug fixed. The judged regulator, fed from another domain, was an entry of that domain's load, at the return pin itself, which reads as disconnected and overcharges. It is now excluded: a current at the reference pin raises nothing. Six test gaps closed, each with a mutant.
- **Reduction pass (diff):** −18 net, nearly all in the planted tests (their pads through one helper) · 1 duplicate removed (the join's `GND` filter, once) · 1 dead guard removed (the split's `Some` re-checked beside `n1`) · 0 protected kept · F21 above.

**F22. `GroundSplitUndeclared` is not built** (DESIGN §1.2; ruled 2026-12-03, Ruling 3).
- A port naming an undeclared power ground is already refused, `ConnectorNetUnknown`, naming the net: a connector cannot invent a net.
- A second name would have to guess "ground-like" from the net's spelling.
- DESIGN §1.2's table still lists it; the architect changes it in the docs PR if needed.

**F23. Until stage g, `emit` refuses a declared power ground by name** (Q-e1, ruled (b) at 2026-12-03T21:46Z, under `INV-06`).
- **The refusal:** `GroundSplitUndrawn` names what the emitter does not draw, the tie, then each member (the input by its connector), before anything is written.
- **Why (b), not (a):** a board emitted in e would put ports' ground pins on the power ground with nothing designed to join it to `GND`. Whatever joined it would be an accident (F24), a board that looks finished and isn't. (a), a success-line note naming the undrawn tie, was built and withdrawn.
- **What still runs:**
  - `validate` judges the whole block: the tie's jumper (its rating from e2), and every refusal in §1.2.
  - The split path in `supplies()` is proven on planted boards, through its helpers (e2).
- **`GroundSplitNoMembers` stands as DESIGN §1.2's own row.** A ports-only block is no member, and is refused.
- **For the architect: g's work order deletes `GroundSplitUndrawn` together with its plant** (`a_declared_power_ground_validates_and_is_refused_by_emit_until_drawn`), when g draws the tie and the members.

**F24. F20 is wider: the SM04B footprint's mounting pads are drawn on `GND`** (measured on s024l, emitted with a power ground before ruling (b); backlog row for the board follow-up, ruled 2026-12-03).
- Any such port with a ground pin on the power ground is itself a join (s024l's J9).
- The follow-up puts the split ports' mounting pads on the power ground, or uses a footprint without them.

**Stage e1, the passes** (the evidence is in e1's PR):
- **Adversarial (a fresh reviewer, from the commits' git objects):** e1's part is the refusal order and the emit path; F27 (e2) holds the rest.
- **The tie's rating moved to e2** (`GroundSplitTieOverRated`, the crossing current: F25, in e2). Re-counted at the 21:46Z ruling, e1 with it was about 660 lines against about 600. Until e2 merges, `validate` judges the tie's part but not its rating. `emit` refuses every declared split meanwhile (F23), so no board comes of it.
- **Reduction pass (diff):** 1 duplicate removed (the members as structs beside `g.members.regulators`) · 1 withdrawn mechanism (the undrawn-tie note, F23) · the planted ports and blocks through helpers · 0 protected kept.
- **S01-bench's package bytes come from the write dispatch, run 47237986690 at `03bca580`** (ruled 00:42Z; as 4418's did).
  - My local re-bind differed from it in `verdict_sha256` alone, so `bench-package`'s `--against-fab` refused it on CI and passed it on Furnace.
  - The verdict's hash depends on where the verdict is made, which is why the bytes come from CI.
- **#474's review (00:43Z):** a regulator listed twice among the members is refused, `GroundSplitMemberTwice`, planted in `each_malformed_block_is_refused_by_name`.
- **Mutants:** e1's 12 rows of `mutants-e.py` (the block and emit), 12 of 12 killed.

**F25. The tie's crossing current, as built (e2)** (DESIGN §1.1; e2's adversarial pass. It moved from e1 when e1 was re-counted at the 21:46Z ruling).
- **The rule:** each current whose source returns on one ground and its load on the other.
- **Ports are never credited.** A port with ground pins on both nets, or with none, may return on either net, so it crosses whichever its source is on.
- **A child regulator** crosses at its input current as the tree's `loads` counts it: its domain's load, plus an LDO's ground current.
  - A buck child is taken at its output load, the tree's own approximation (`buck_bias_not_counted`). That is conservative while Vout/(Vin·η) < 1.
- **The radio clause is removed.** A radio module's rail always needs a drop limit, so no member can source it.
- **Not planted:** the rating's boundary (`>` against `>=` at exactly the rating).
- **Two undercounts the adversarial pass found, fixed, each planted** (ruled 22:46Z: in FEEDBACK with their plants):
  - **A port with no ground pin was credited as not crossing.** Its return is off the board, so it may come back on either net.
    - Fixed: it returns on both.
    - Plant: `a_port_with_ground_pins_on_both_nets_crosses_whichever_its_source`, J9 on `VDD_3V3` with no ground pin, 50 mA over its twin grounded on `GND` alone.
    - Mutant: `cross-no-ground`, killed.
  - **A member LDO child was counted at its domain's load alone.** The tree's `loads` adds its ground current.
    - Fixed: the same term, and a child whose current is not derived is refused rather than read as 0.
    - Plant: `a_member_ldos_input_crosses_with_its_ground_current`, sentinel-02-power's U12 on Sentinel-03's four layers, (24 + 1) + 24 + 2,000 mA.
    - Mutant: `child-ignd`, killed.
  - **Also planted (the ruling's dual-ground port):** a port with ground pins on both nets crosses on a member's rail, J9 on `VDD_5V` at 613 + 2,000 mA, and on a non-member's. Mutants: `cross-both` and `cross-both-nonmember`, each killed.

**F26. F18 and F21 closed in e2.**
- `supplies()` reads the declared net (`ground_split::net`) as the board spells it (`stack::board_net`).
- The split arms' choices are helpers planted boards reach: `split_of`, `split_ends`, `battery_ends`, `charge_either`.
- A child whose row holds no ground pin, or whose pin is on neither ground, is `GroundSplitChildUnread` (refused, as ruled; F21 had proposed charging it at R11).
- **The three glue lines in `supplies()` itself are reached on a planted board** (the 21:46Z ruling's option, built after #475 opened):
  - **The lines:** the net's board spelling, `n1` from the split, and `Gate::split`.
  - **The board:** `crates/aethelgard-cli/tests/fixtures/s024l-split.kicad_pcb`, a fixture and not an emitted board. e2's own emitter drew it once, with `GroundSplitUndrawn` bypassed for the run.
  - **The case:** `a_planted_power_ground_is_read_from_the_copper_and_written` extracts it, then asserts the split written and the power ground's condition. Each line's mutant is killed.
  - **For that,** `emit`'s refusal moves from `design()` to `place()`: every drawing still refuses a declared split, and `extract`, which designs without drawing, reads it.
  - **Cost:** about 7 minutes of `supply_four_layer_tier1`, in the tools shards.
  - **For g:** g regenerates or deletes the fixture when it draws the power ground.

**F27. For stage g and later** (e2's adversarial pass).
- **Board spelling in hashed text.** Until g draws the power ground as a rail, it is the label `/GND_PWR`, and `Split.net` carries that spelling into the condition text, the refusals and the JSON. Acknowledgements hash the condition text, so when g changes the spelling every acknowledgement will drift. g should carry the specification's spelling for text and the board's for matching pads.
- **Refusal order.** `split_of` runs after the limit's copper models. Its refusals (`GroundSplitLoadPin`, `GroundSplitUnjoined`) could join 1920's pre-pass (O3).
- **A silent `continue`.** The battery loop still continues past a battery sink whose row has no ground pin, on both paths. That is unreachable (a battery-fed regulator is a buck with PGND), and the None path's `continue` is today's behaviour (`INV-08`).
- **An empty or malformed `net`** is refused by the identifier rule (`InvalidIdentifier`), not `GroundSplitNetName`.

**F28. f1 as built: each zone carries its region, and every reader of a zone's shape reads it** (DESIGN §3; the 11:57Z ruling; `spike/4415/4415f/PREDICTIONS-f.md`).
- **The type:**
  - `Routed.zones` is `Zone { net, layer, region }`, a region being a union of axis-aligned rectangles.
  - `route::covers` says whether a box lies in the union. For one rectangle it is the comparison it replaces, with no allocation.
- **The readers on the region:**
  - the judge's `zone_core` (the router passes `[outline]` until g);
  - both keep-out tests;
  - `copper()`'s plane inset and witness bound;
  - `pour::joined`.
- **Not moved:**
  - `tap` reads a fill over the whole board. It joins more, so it refuses more.
  - extract's dielectric condition and fab's stackup text are the stack's text, not a shape.
- **The emitter** refuses a zone that isn't the whole board, until g draws regions.
- **`route/read.rs` still admits only the outline.** Admitting a region is f2, last, once every reader reads it.
- **`Routed::region_of`** falls back to the whole board only for a thermal pour, which the emitter adds at write, and a unit test's planted `Routed`. A read board holds a zone for every plane.

**F29. For f2 and g** (f1's adversarial pass).
- **The region inside the outline.** Eroding a region is conservative only if the region lies inside the board. f2's reader must refuse a polygon even partly outside the outline, and g's region builder must clip to it.
- **Cost.** `covers`' general path allocates per call, and `zone_core`, both pour rasters and `copper()` call it per grid node. That's free at `[outline]` (the fast path), but g should compute one coverage mask per region before a region is drawn.
- **Stale words.** `supply.rs`'s note "plane fill at least the outline less…" is kept byte for byte; g rewords it.

**Stage f1, the passes:**
- **Adversarial** (a fresh reviewer, from git objects): every rewritten comparison equals the old one on `[outline]`, boundaries included, and `covers` is right on a union.
  - **One latent bug, fixed:** `copper()` looked a plane's region up by the board's spelling while zones carry the stack's, so it fell back to the whole board, which overstates copper.
  - **Four guards a mutant survived, now planted:** a box of no width outside a region; an inner layer's fill keep-out; the emitter's refusal; the witness bound's region (a foreign via 1 mm inside the region's edge: 10,322 cells, against 10,324 with the outline).
- **Reduction (diff):** −5 net · 1 single-caller method inlined (`Zone::is_outline`) · 1 dead fallback removed (the plane branch binds its net) · 1 protected kept (`covers`' fast path, the router's hot loop) · 0 findings beyond F29.
- **Mutants:** 13 of 13 killed (`spike/4415/4415f/mutants-f.py`). Two survived the first run (a line on a region's edge; a repeated zone) and were planted.

**F30. f2 as built: the reader admits a zone that is one rectilinear polygon inside the board** (DESIGN §3; it amends `AET-WO-1307` K6, 4100 F7).
- **What's admitted:** `route/read.rs`'s `zone_region` reads a zone's one polygon with at most 256 points, every edge axis-aligned and every point inside the outline, and every cell wound once, all one way, or not at all.
- **How it's read:** as canonical horizontal strips. The outline, from any corner, either way, or with points on its edges, is exactly `[outline]`, so every committed board reads as before.
- **What's refused, by name:**
  - a self-crossing walk: a cell wound twice, or both ways (KiCad's fill of it is not established, `INV-06`);
  - a diagonal edge;
  - a point outside the outline;
  - more than 256 points.
- **Admitted, reading only what it encloses:** a walk that doubles back or touches itself at a point. `covers` and `pour`'s opening never join copper across such a point.
- **escape_tier1's K6 case is amended:**
  - newly admitted: a smaller rectangle, an L and a C, as their strips;
  - newly refused: a crossing walk, a walk wound twice, a parallelogram, too many points.
- **Not bounded here:** `MAX_COORD_NM` for zone points on the reader paths that skip it. Coordinates past about 4.6 × 10¹⁸ nm would overflow, as `covers`' doubled midpoints would. That needs an absurd board; it's g's to bound with the rest.

**Stage f2, the passes:**
- **Adversarial** (a fresh reviewer, from git objects):
  - **One real gap, fixed:** the area test (shoelace against even-odd) did not prove the polygon simple. A walk with a cell wound twice, balanced by a lobe the other way, passed. A signed winding per cell replaces it.
  - **My `belt-and-suspenders` label on the axis test was wrong:** a parallelogram passes without it and misreads the copper. The test is required, and planted.
  - **Planted:** the wound-twice walk, a square walked twice, the parallelogram, a C, and 257 points.
- **Reduction (diff):** −12 net · the shoelace area test removed (the winding check subsumes it) · 1 dead guard removed (`n < 4`: every n ≤ 3 fails the axis test or encloses nothing) · 0 protected kept.
- **Mutants:** 7 of 7 killed (`mutants-f.py`'s reader rows). Two survived the first run, and two more after the fix (`reader-twice`, `reader-sign`); each was planted. Stage f in all: 20 of 20.

**F31. g1 as built: a split ground's regions are drawn, routed and judged once a region is passed in** (DESIGN §3; the 08:51Z and 09:52Z rulings, the order swapped; `spike/4415/4415g/PREDICTIONS-g1.md`).
- **One canonical form** (`route/region.rs`):
  - `strips` is f2's decomposition, moved unchanged from the reader;
  - `boundary` walks a union of rectangles to its one polygon, or refuses a hole, two pieces or a pinch;
  - `split` gives the power ground's region, clipped to the outline (F29), and `GND`'s, the outline less that region grown by the clearance.
  - The emitter writes `boundary`, the reader reads `strips`, and both are the same strips, so a region written is the region read.
- **`split` refuses what no via can stitch:**
  - A grown edge within a stitched fill (1.5 mm: `EDGE_NM` plus half a fill's thickness, each side) of the outline snaps to it, so `GND` keeps no unstitchable neck there.
  - A region narrower than that is refused.
  - `GND` left a hole (a region in the interior) or two pieces (one spanning the board) is refused.
- **`Stack::split_ground(net, region, outline)`** adds the power ground beside `GND` on each `GND` plane, with both regions. It refuses each cause by its own message:
  - a net already a plane (`GND` among them);
  - a second split;
  - no `GND` plane;
  - a region `split` refuses.
  - **Nothing in `Stack::of` calls it, so no board moves** (`INV-08`).
- **Drawn and routed:**
  - The emitter writes each zone as its region's boundary: the outline's four corners, in today's order, for a whole-board zone.
  - The router's zone list and its ground core take each net's region, so each net's stitching vias land only inside its own.
  - `plane_of_layer` lists every net on a layer, read by fab's stackup text ("plane, nets GND, GND_PWR, each over its own region") and the thermal-array fill check.
- **Judged:**
  - `route::read` refuses a split's zone whose region is not the split's. Otherwise `GND`, drawn over the power ground's region, would be read as copper there.
  - `connectivity` floods each read region (f1), so a `GND` via inside `GND_PWR`'s region is refused.
- **KiCad 10.0.7, measured** (the 08:51Z ruling's point 3):
  - DRC finds nothing on the routed split board, and the two fills read from the saved board are apart by at least the clearance.
  - **There is no failing case to plant.** With `GND`'s polygon a quarter of the clearance from `GND_PWR`'s, touching it, or overlapping it by 1 mm, KiCad's refill gave the same `GND` fill each time, and DRC found nothing. KiCad keeps two zones of different nets apart whatever their polygons are.
  - So the gap by construction is not what keeps the copper apart; it is what keeps the gate's reading of the copper honest. The reader's region check above is what holds it.
- **`GroundSplitUnplaced`** (09:52Z ruling, 1) is g2's, with `GroundSplitUndrawn`'s deletion.

**F32. For g2 and h** (g1's adversarial pass and build).
- **A thermal array or fill anchor outside its net's region** is not refused by name.
  - `route::arrays` checks the layer only, and the router's `Anchor::Via` seeds are never checked against the core.
  - A `GND_PWR` exposed pad placed outside the region ends in rip-ups, or in `connectivity`'s "does not reach".
  - That is a placement mistake, so it is h's to refuse at placement, by name.
- **The split does not store its outline.** `split_ground` computes both regions against the outline it is given, and the router falls back to `board.outline`. g2's entry and h's placer must pass the board's own outline, or a check that they agree belongs where the split is made.
- **Spelling.** The split's regions are keyed by the name `split_ground` is given, and `declared` requires the board's zones to be the stack's planes by that name. g2 draws the power ground as a rail, `GND_PWR` on the board as in the specification (F27), so the two agree. A label (`/GND_PWR`) would not.
- **The outer layers.** The thermal pours stay `GND` over the whole board. The power ground's outer copper is U10's junction pour, DESIGN §3's "Junction" (h).
- **`supply.rs:1526/1941`'s `gnd_plane`** asks whether `GND` is a plane on any layer. With a split it still is, and the gate's split arms (e2) read the joins from the copper.
- **Cost (F29).** `covers`' general path allocates per call, and `zone_core` calls it per grid node. On a split board that is per node, per call, for `GND`'s at most four strips. Nothing measured it, as no committed board is split.

**Stage g1, the passes:**
- **Adversarial** (a fresh reviewer, from git objects; it found no `INV-08` break, and traced the outline's corner order):
  - **The judges did not compare a read zone's region with the split's.** Fixed: the reader's region check, planted with `GND` redrawn over the whole board.
  - **`split` judged raw geometry:** a 0.2 mm `GND` neck by the edge, and a region with no core. Fixed: the snap and the narrow refusal, planted.
  - **The refusals shared one message.** Each now has its own.
  - **G6 and G7 were weaker than predicted.** G6 is now planted directly (a `GND` via in `GND_PWR`'s region, refused by `connectivity`). G7's negative cannot be built (above).
  - Arrays outside their region, and the outline not stored: F32.
- **Reduction (diff):** 1 duplicate removed (`strips` moved, not copied: 66 lines, one home for the reader and the emitter) · 4 guards removed as subsumed, each with a mutant that survived for every input (`boundary`'s pinch test: the bounded walk refuses a pinch; `split`'s area test: no cells; `split_ground`'s `GND` test: a plane; the grown region's clip: the snap clips it) · 2 helpers shared (`four_layer` for the stack's and fab's tests; `fill_points` under `fill_radii`) · 1 test dropped (the swapped zones: the reader refuses it first) · 0 protected kept.
- **Mutants:** 19 of 19 killed (`spike/4415/4415g/mutants-g1.py`). Before the adversarial pass, five survived the first run: three subsumed guards, removed, and two planted (U5's array into In1.Cu; a pad of each net across the edge, so the core's region decides where each via goes). After it, the clip, planted (a region past the top-left).
- **Size:** about 235 lines of code and 450 of tests (`git diff --numstat` +752 −121, of which 66 moved). That is over the ruled stop of about 600, from the plants; see the bus.

**F33. g2 as built: the power ground is drawn as a rail with its members and tie, and every reader takes its region from the board** (DESIGN §1.1, §3; the 09:52Z, 14:58Z and 15:41Z rulings).
- **The schematic:**
  - The power ground is a rail in the specification's spelling (`GND_PWR`, F27), drawn with `GND`'s symbol.
  - **Members:**
    - The input's connector minus, its hot-plug bulk and its protection's gate resistor go on it.
    - Each member regulator's one ground (`g`: PGND, EP, CIN, CIN_HF, the output capacitors, CVCC and the feedback divider's bottom) goes on it.
    - One predicate decides membership: `ground_split::member`, which replaces `undrawn`.
  - **The tie** is a jumper from it to `GND`, drawn last, as `motor_pulls`' link is.
  - **A connector** whose pins name the power ground and not `GND` has its mounting pads on the power ground too (F24's rule). Any other keeps them on `GND`, so a port on both nets is a join (F20).
  - **One rail predicate,** `stack::drawn_rail`, serves `declared()` and `board_net`, so a connector pin and the board spell the power ground alike.
- **The refusal:**
  - `GroundSplitUndrawn` and `ground_split::undrawn` are deleted.
  - `GroundSplitUnplaced` ("the region is the placer's, AET-WO-4415 stage h"), with id `power.ground_split`, is refused in `place()` before anything is designed. It is named in the CLI README's `emit` kinds.
  - The hidden entries `emit_planted` and `placement_planted` reach the same `place()` with a region; h replaces them.
  - A region with no power ground declared, or one `split_ground` refuses, is an internal error that names why.
- **The read side** (scope item 3, ruled 15:41Z):
  - `Stack::of` records the declared power ground (`power_ground`).
  - `route::declared` holds the board's zones to `declared_planes`: the power ground beside `GND` on each of its layers.
  - `route::read` splits a copy of the stack over the region the power ground's first zone draws, then holds every zone of both nets to the split's regions (g1's check).
  - So `board.stack` carries both planes downstream, to `supplies()`, `pour` and `copper()`.
  - **g's limit: the power ground's zone must be one rectangle.** f2's reader admits any rectilinear polygon, and h may place one. The refusal says so.
- **K5:** a member regulator's domain returns on the power ground.
- **The F26 case, on the emitted board** (`tests/fixtures/s024l-split.kicad_pcb`, held to the emitter's bytes; `AETHELGARD_BLESS=1` rewrites it):
  - J10 is removed. J9's ground is the power ground alone, so the bridge count is 1, R70.
  - `VDD_1V8`'s load is charged 0 under the named condition.
  - ERC, DRC with parity, and K5 pass on the emitted pair.
  - **Moved assertions:**
    - the net `/GND_PWR` → `GND_PWR`;
    - joins 2 (J10, J9) → 1 (R70);
    - the condition's "J10, J9" → "R70";
    - the charge is now asserted, 0.
  - **The conservative path** (J9 on both nets) is its own plant: joins 2 (J9, R70), charged above 0.
- **The take-ifs:**
  - **`split_ends`, taken.** A source regulator whose row holds no ground pin is refused, `GroundSplitExitUnread`, as F21's child is, rather than read as no exit.
  - **`supply.rs`'s note, not taken.** The note is `extract`'s condition text in every four-layer verdict. Rewording it moves those verdicts, and any acknowledgement over them, and no split board needs it before h emits one. It stays for h.
- **No predictions file.** g2 was scoped on the bus (15:0xZ, ruled 15:41Z) and built in one pass. Its evidence is the plants and the mutants below.

**F34. For h** (g2's adversarial pass and build).
- **`check support` and the power ground:**
  - A test point on the power ground is drawn on the rail, but `check support` expects the label `/GND_PWR`, `test_point_off_net` (support.rs:676-681). A connector pin on it is not judged at all, because `expected` returns None.
  - A one-line fix (`drawn_rail`) was built and withdrawn: planting it needs a KiCad netlist, and no split board reaches `check support` before h.
  - `check support` also reads without `declared` (main.rs:1595), so there `split_read` takes a power-ground zone on any layer.
- **A regulator control wired to the power ground** is drawn as a label. The emitter's and `validate`'s rail sets lack the split net, so it would not join the rail. h should add the net to both, so the control is refused as a strap.
- **fab's notes and Gerber list** take `Stack::of` (cli fab.rs:174), unsplit. On a split board the stackup text would say "plane, net GND". F31's "nets GND, GND_PWR" holds only for a split stack. h should pass `board.stack`.
- **The hot-plug anchor can span the tie:**
  - With `members.input` and a non-member battery-fed regulator, C1's minus is on the power ground and anchored to a PGND on `GND`.
  - Nothing refuses it.
  - It is h's placer's question, or a `validate` rule.
- **A refused planted region is `Internal`.** That is acceptable while the entries are hidden. h's placer should refuse a region it cannot draw by name.
- **The outer pours stay `GND`** over a member's exposed pad (F32, h's).

**Stage g2, the passes:**
- **Adversarial** (a fresh reviewer, from git objects):
  - It found no `INV-08` break: every path is keyed on the block.
  - It found no read-side hole once `declared` runs: the power ground's zone on only some layers, on a non-plane layer, twice on a layer, with different rectangles per layer, or with `GND` overlapping it is refused.
  - **Fixed:**
    - the power ground drawn with a supply's glyph, now `GND`'s symbol;
    - `split_read`'s and `split_board`'s docs, misplaced;
    - three stale "until stage g" comments.
  - **To F34:** `check support` (the latent test-point bug), a control strapped to the power ground, fab's unsplit stack, the hot-plug anchor across the tie, and `Internal` for a refused region.
- **Reduction (diff):** −8 net in the IR (`undrawn` replaced by `member`, one predicate for the schematic and K5) · 2 duplicates removed (the rail test in `declared()` and `board_net` is one, `drawn_rail`, and `declared()`'s `GND` branch goes; the split's plane order is one helper, `beside_gnd`, for `split_ground` and `declared_planes`) · 1 mechanism withdrawn (`check support`'s spelling, F34) · test helpers shared (`planted` and `split_charged` for the case and its two-join plant; `th::corners` and `gnd_over_split` for g1's and g2's reader tests) · 0 protected kept.
- **Mutants:** 26 of 26 killed (`spike/4415/4415g/mutants-g2.py`). The case's run in the pinned image, because the case runs ERC and DRC. One survived its first run: a port on both grounds with its mounting pads moved to the power ground. That is still a join, so the two-join plant could not tell. It is now planted directly, with J9's mounting pads on `GND`.
- **Size:** about 290 lines of code and 340 of tests, by `git diff --numstat` from `53186885`, plus the regenerated fixture (+2,406 −2,414). That is under the ruled stop of about 600 lines of code.

**F35. h1 as built: the outer pours split with the planes, F34 fixed or refused by name, and the planted cases** (DESIGN §3 "Junction"; the 18:53Z scope and the 19:51Z ruling).
- **The outer pours:**
  - `Stack::split_ground` splits each thermal pour of `GND` as it splits the planes: the power ground's pour over its region, `GND`'s over the rest, each with its region in `Stack.regions`.
  - `pour_zones` declares the power ground's pour beside `GND`'s before a split, as `declared_planes` does for the planes, so `declared` holds a split board's zones to both.
  - The emitter writes each pour over its region (`Stack::region`, the outline without a split).
  - A pad joins solid the pours of its own net (`join`): every pour is `GND`'s without a split, so that is today's rule.
  - The reader holds every zone of both nets to the split's regions (g1), the pours with them. On a split board it now refuses a zone of either ground on a layer the split puts none on. `check support` reads with no `declared` first (F34), so the reader holds it alone.
- **F34, each fixed or refused by name:**
  - **`check support`:** a connector pin or test point on the power ground is held to its rail. The fixture carries TP9 on `GND_PWR`, which `check support` finds on its net; before h1 it was held to the label `/GND_PWR`. J9's pin 4 is now judged too and passes, but before h1 it was not judged at all, which no finding tells apart, so the case holds TP9 alone.
  - **A control strapped to the power ground:** `validate` counts the power ground a rail, so a control wired to it is `ControlPinUnwired` ("a tie to a rail is a strap"). The emitter's set has it too, labelled `belt-and-suspenders` (`validate` runs first).
  - **fab:** its notes and Gerber list take the read board's stack, split over its zone's region. Not planted: `fab` needs a firmware ELF and KiCad's Gerbers, and no split board is fab-ready before the board follow-up; any other board's read stack is `Stack::of`'s own (`Cow::Borrowed`).
  - **The hot-plug anchor:** the bulk anchors to the first battery-fed regulator on the input's ground; with one fed only on the other ground it is `GroundSplitHotPlugAcross` (new kind, README).
  - **A refused region:** `split_ground`'s refusals are `GroundSplitRegionRefused`, why named (new kind, README); g2's interior plant asserts the kind. Its other causes (the net already a plane, a second split, no `GND` plane) are `validate`'s first, so the text names the reason without calling each one a region's.
  - **The note:** a split board's plane-fill condition reads "each plane's zone's region as read (the outline, or a split ground's region)". Every other board's is byte for byte, asserted on s024l.
- **The planted cases on the fixture:**
  - **The tie removed, at both layers (19:51Z):** from the text, R70's tracks join nothing, and `connectivity` refuses first, `NetLabelsDisagree` (not `declared`); from the read board, `GroundSplitUnjoined`.
  - **A member left on `GND`: joins 1, not 2.** My plan's table said a member left on `GND` becomes a join. It does only for a member with ground pads on both nets after the change. U12, the fixture's member, has one ground pin, so it is on `GND` alone: R70 stays the only join, and `VDD_1V8`'s load, entering on the power ground at J9, crosses and is charged (831 µV on the probe), named. No member of this fixture has two ground pads. The second-join case is the J9 plant (joins 2, J9 and R70).
  - **A second join:** g2's J9-on-both plant, unchanged.
- **The fixture's trim (named, as the 19:51Z condition asks of h2's):**
  - **Measured:** with the outer pours split, U10, no member, keeps 1,441 mm² of F.Cu against the 1,500 mm² (15 cm²) its declared 1,170 mW needs, and the pour ladder refuses `BuckPourShort`. That is PREDICTIONS P6.3's effect (a non-member buck loses the region's area from its `GND` layers), on a board with 59 mm² of margin.
  - **Trimmed:** U10's loss is planted at 1,100 mW, where its need is the 10 cm² point. Every region around U12 lies in U10's share of the F.Cu pour (nearest pad), so no other region avoids it.
  - **For h2 and the board follow-up:** Sentinel-03's U11 and U13 (non-members) are judged against the same loss, untrimmed, in h2's predictions and probe.
- **Moved:** the fixture (+213 −10: the two pours per outer layer, TP9). Nothing else.

**F36. For h2** (h1's build and passes).
- **The router's exit pricing** (`route.rs`, `exit_free`): a track of the pour's own net costs nothing near a buck's thermal pad, and that is `GND` alone. A member buck's pad joins the power ground's pour, so its own tracks are priced. Built in h1 and withdrawn: no h1 board has a member buck, so no plant reaches it. h2's fixture has one.
- **The region's cost to the other bucks** (F35's trim): the placer's strip takes its area from every non-member buck's outer `GND` copper on that side, so h2's sizing must hold their needs too, or refuse by name.
- **Refusal order** (the adversarial pass): `GroundSplitHotPlugAcross` is raised while drawing, before the split, so a specification with both an anchor across the tie and a region the split refuses is refused for the anchor first.
- **The hot-plug rule on split boards:** a non-member input whose battery-fed regulators are all members is refused too. That is the rule as scoped (no anchor across the tie), and no split board was emitted before h1.

**Stage h1, the passes:**
- **Adversarial** (a fresh reviewer, from git objects; it found no `INV-08` break, path by path):
  - **Fixed:**
    - a `GND` zone on a layer the split puts none on, read with no `declared` (planted, In2.Cu);
    - `GroundSplitRegionRefused`'s text calling every cause a region's;
    - the case's `check support` comment claiming J9's pin was held.
  - **Recorded:** fab's change is unplanted (F35); the refusal order and the hot-plug rule above. The emitter's rail entry is `belt-and-suspenders`, as F34 asked for both sets.
- **Reduction (diff):** 2 duplicates removed (the not-yet-split rule for planes and pours is one, `Stack::pending`; `split_ground` collects `GND`'s layers once) · 1 closure shared (membership in the hot-plug anchor) · 1 mechanism withdrawn (the router's exit pricing, F36) · 1 protected kept (the emitter's rail entry) · 0 findings beyond F36.
- **Mutants:** 14 of 14 killed (`spike/4415/4415h/mutants-h1.py`), each by the plant it targets; the case's run in the pinned image. None survived its first run.
- **Size:** about 135 lines of code (+133 −37) and 215 of tests (`git diff --numstat` from `ad03483f`), plus the fixture (+213 −10).
- **The four-layer target's time:** 602 s in the image at `b5340780` (10 tests), against its 495 s block in `ci/colocate.tsv`. CI's own time decides a refit (the REFIT RULE); the shard plan passes.

**F37. h2a as built: the power ground's strip, placed by the placer, with the band, the turn and the grid fix** (the 2026-12-07T09:07Z, 2026-12-08T03:36Z and 05:15Z rulings; PROBE-h2d to h2f).

- **Erratum, probes h2 to h2c3 (the 2026-12-07T10:31Z ruling):** every outline and margin in `PROBE-h2.md`, `PROBE-h2b.md`, `PROBE-h2c.md` and `PROBE-h2c3.md` (with their PREDICTIONS) is **electrical only, DRC unchecked**: those boards were judged by `extract` and never by `check drc`'s loop rules. Probe d found C63 over its 5 mm on the 0402 boards. From probe d on, every number is DRC-gated, and so is every gate here.
- **What h2a builds** (`pcb.rs`, `power_strip`; the region union from `158cf960`):
  - **The group:** each part on the power ground and not on `GND`, and each part an IC of those owns; the ties apart (each part but a connector on both). Ranked apart and placed apart (`POWER_APART`), as the radio's group is. With no power ground both are empty, so nothing the placer does changes (INV-08, below).
  - **The order:** each IC straight before the parts anchored to it, then the parts no IC owns (probe d: a second IC placed between took C63's room).
  - **The band (`POWER_BAND_NM`, 22 mm):** every block part but the first IC is kept in a horizontal band about it, so the block lies flat. 22 mm is the narrowest band at which Sentinel-03's U10 keeps its pour (18 and 20 mm: `BuckPourShort`, probe e). A pour limit, not a loop rule.
  - **The turn:** the block turned upright about its centre, snapped to the 50 µm grid (probe e's off-grid via finding). The end its battery-net parts lie at (the input's bulk and the battery-fed regulator's input capacitors, ICs aside) goes north, toward the input's connector: 270° on both boards here, probe e's layout. With none, a right angle when that narrows it (h2's earlier rule).
  - **A half turn for another IC (found here, not in the probes):** each other IC the turn leaves at 180° or 270° is turned a further 180° about its origin, with the parts it owns, a rigid move that keeps every loop distance. Without it, s024l's U12 (SOT-23-5 at 270°) fails `check drc` on `silk_overlap`: KiCad draws its reference upright, about 0.06 mm from its pin-1 mark in the library (the same cause as 1308's WSON-6 at 180°). The first IC is exempt: its turn is the block's. Sentinel-03's board is byte-identical with and without it (no second IC in its group).
  - **The connectors:** the input's above the block and the ports below it, each column opening on the west edge, `IC_GAP_NM` from the block. Every other connector goes east (`EdgePlan::East`).
  - **The strip:** the group beyond the rest's west side, the ties' gap between; each tie in the gap. **The region is one rectangle**, the board's height, from the west edge to the middle of the gap (the 05:15Z cut: the port row under the core is h2b's).
  - **Deleted:** `emit_planted`, `placement_planted` and `GroundSplitUnplaced` (README): a declared power ground is now placed by public `emit`. The split's `GroundSplitRegionRefused` stays, labelled `belt-and-suspenders` (the placer lays out only a region the split admits).
  - **No `power-parts.json` row:** the R91 0402 is withdrawn (03:36Z).
- **The fixture (`s024l-split`, through public `emit`):** the input, U10 (a buck) and U12 members, R70 the tie, J9 and J10 ports. U10's loss untrimmed (1,170 mW; h1's 1,100 mW plant is gone).
  - **`check drc` pass, every loop rule:** U10 C11 1,250, C12 1,250, L1 3,495 (4,000), C13 1,322, R10 1,520, R11 1,773, C10 3,110 / 4,691 (5,000), C60 4,633 / 3,055 (5,000), C1 8,013 / 8,019 (10,000); U12 C30 1,175, C31 1,325 (2,000). U10's are probe e's to the µm.
  - **U10's junction screen:** F.Cu / In1.Cu / B.Cu 1,515 / 1,718 / 1,611 mm² against 1,500 (the ladder's step). **The thinnest margin on the board:** 15 mm² on F.Cu, from the strip's narrow copper (at 90° it was 1,730).
  - Outline 79.60 × 89.35 mm.
  - **joins-2:** U10's exposed pad on `GND` with its PGND on the power ground is a second join, and `VDD_5V`'s load (J10 in, U10's PGND out) is charged under the condition naming R70 and U10.
- **What the planted cases measure on h2a's board** (each assertion as measured, not as hoped):
  - **joins-2, the member buck split across the nets** (U10's exposed pad moved to `GND` on the read board): the gate counts 2 joins (R70, U10) and charges `VDD_5V`'s load. The planted pad has no `GND` copper (the board draws it in the power ground's fill), so the gate names it unread (`join pad 9: Disconnected`), takes no join credit and charges the load's own worst return. The condition naming both joins is reached only by `supply.rs`'s unit cases (R70, C99).
  - **J9 on both grounds:** J9 is no member, so it goes east with the other connectors, far from R70. Its two joins' bound (40,833 µΩ) is above the load's own return bound, so `VDD_1V8`'s load takes no credit and is charged at that bound, 775 µV, with no condition (the gate's case 11). Before h2a, with J9 by the region, it took the credit under the condition naming J9 and R70.
  - **That plant's trim (named):** with J9 out of the group the strip is shorter, and U10 keeps 1,234 / 1,410 / 1,336 mm² (F.Cu / In1.Cu / B.Cu) against the 1,500 its 1,170 mW needs. `emit` refuses it by name (`BuckPourShort`). The plant trims U10's loss to 1,100 mW (the 10 cm² point), as h1's did.
  - **The hot-plug plant:** with U10 no member, J10 (its 5 V port) now grounds on `GND`. As a member port it put 2,071 mA across R70, over its 1,500 mA, and `validate` refused first (`GroundSplitTieOverRated`).
- **A finding for h2b and the board follow-up: the strip is sized by its parts, not by its member buck's pour.** A short strip fails the junction screen, and only `BuckPourShort` refuses it (by name, but late). On Sentinel-03 U10 has 1,654 / 2,540 / 2,440 mm²; on s024l 15 mm² of F.Cu is spare.
- **Sentinel-03 with the split (scratch, probe f's specification at 130 × 130):** `check drc` pass with every loop rule as probe f's, U10 at 270° with C1 under J4. **Outline 98.35 × 124.20 mm:** the ports J5 to J8 on the strip's west edge make it tall. It fits 100 × 100 only with h2b's row under the core, so the S03 case in `supply_four_layer_tier1` drops the bound until h2b.
- **The GH ports' current (for the board follow-up; the 09:07Z ruling):** JST GH is rated 1.0 A per contact (eGH p. 1). Sentinel-03 declares a 2,000 mA `VDD_5V` port budget shared over J6, J7 and J8, each with one `VDD_5V` pin, and no share per port; DS-009 states none for TELEM or I2C. The whole budget through one port would be twice the contact's rating. A finding, not a part choice: the architect takes it to Scotty.

**F38. For h2b.**
- The port row under the core, the lift (the 05:15Z bound: parts over the row's span, no loop rule, not ICs, keep bottom within one `IC_GAP_NM` of the deepest; one pass; a named constant), its plants, s024l re-blessed, and Sentinel-03's bounds (about 98.9 mm tall, a prediction until its DRC-gated run).
- The half turn (F37) will apply on the row layout too; its board effects are to be measured there.

**Stage h2a, the passes:**
- **Adversarial** (a fresh reviewer, from git objects; it found no `INV-08` break, path by path: with no power ground the group and ties are empty before any item is read, `rank_apart` gets the radio alone, the plans, `held`, the outline and the region are as before):
  - **Fixed:** a tie a member IC owns was in both the group and the ties, taken twice from `placed` and lost (`Internal`); ties are now kept out of the owned parts, planted in the group's unit case (U9 a member owning R70), which fails without the fix. Also the `belt-and-suspenders` comment's claim, the order check made strict, `POWER_APART`'s "a metre" (it is 800 mm), and `Strip`'s unused `Default`.
  - **Recorded:** the half turn checks no clearance (deliberate: turned or not, an overlap is a named `check drc` failure; measured clean on s024l). The grid holds because every group origin comes from `spot`, which snaps, and the turn centre is snapped; the cases assert it on both boards' power-ground parts. A test-path move (`moves`) is not checked against the region. The placer produces one rectangle; the union's paths are held by `region.rs`'s cases and `through_hole_tier1`'s L zone.
- **Mutants:** 22, one per guard h2a adds or changes (`spike/4415/4415h/mutants-h2a.py`; the s024l case's mutants in the pinned image). **18 killed**, each by the case it targets.
  - **Two first-run survivors, killed after a case was added:** `tie-not-port` (a port on both nets taken as a tie, placed in the gap) and `others-east` (the other connectors under `Sides`). Both were s024l coincidences (J9's joins hold either way; `Sides` also put J2 east). The new assertion, every connector on the board's edge (J9 on the port-on-both board, and every connector on both boards), kills them: J9 off the edge, and Sentinel-03's J1 off the edge.
  - **Three survivors, labelled `belt-and-suspenders` with the reason measured:** `region.rs`'s two width checks (the clipped rectangles and the union's strips), each backed on every planted case by the other or by `GND`'s remainder; and `POWER_APART` (on s024l and Sentinel-03 the first IC finds the same room beside the rest: the placements are byte-identical without it).
  - **One survivor, recorded:** `read-union` (a reader taking only the first strip). h2a's placer draws one rectangle, and the L-zone case is refused for `GND`'s zones either way; h2b's row makes the union real, and its fixture holds it.
- **Reduction (diff):** nothing to remove. One closure (`turned`) serves the block's turn and the half turn; the two connector columns share one loop.
- **INV-08:** the 225-row hash list (emit and extract of every listed specification) is identical to a fresh `main` `920c3b35` at `837a6cf2` and at `c6307740` (each built from git objects; the two binaries differ, and only `main`'s carries `GroundSplitUnplaced`). No listed specification declares a split.
- **Size:** about 474 lines of code added and 177 removed (`git diff --numstat` from `920c3b35`, unit tests apart), and about 317 of tests; the fixture +3,136 −2,774.
- **Gates:** `bash ci/prepush.sh` at `20e2c7f6` (base `920c3b35`): every step passed, 3,532 tests passed and 0 failed (4,849 s); the route guard, the `ci/test-*.sh` fixtures, fmt, clippy (its first run refused `power_strip`'s doc paragraph, fixed), the shard plans, the 15 tools-only targets the change reaches, and `ci/gates.sh run`. `check drc` runs inside the four-layer cases (ERC, DRC with every loop rule, `check support`).
- **The four-layer target's time:** 736 s in the image (9 of 9), inside its 1,133 s block (the refit kept from h1's CI run 47711777998).
- **Furnace ledger:** h2a's build output is under `/scratch/forge/aet-4415-cache` (`h2-m/a` boards and logs, `h2a/` the hash-list trees, about the size of two release targets) and the worktree's `target/`. Pruned at merge, keeping the text evidence (logs, rows, DRC JSON).

**F39. h2b as built: the port row under the core, the lift, and Sentinel-03's bounds** (the 2026-12-08T11:44Z and 14:46Z rulings; `spike/4415/4415h/BOUNDS-S03.md`).
- **The row:**
  - The ports leave the strip and sit in one row on the bottom edge, from the west edge under the core. Each part over the row is cleared by `IC_GAP_NM`, the row lowered until it clears (as in h2 and probe f).
  - The region is the strip plus the row's rectangle, a union that `emit` draws and every reader takes back as its strips.
  - The ties are placed before the lift and the row, so both see the ties' final places.
  - The input's column and the row share one helper (`alone`).
- **The lift (`lift`, `LIFT_DEPTH_NM` = one `IC_GAP_NM`):**
  - Each part over the row that no IC anchors (stricter than "no loop rule", ruled 14:46Z: it keeps the MCU's support parts too), no IC and no connector, whose keep's bottom is within 1 mm of the deepest such, is placed again at the nearest free spot wholly above its old top and east of the strip's edge. One pass.
  - "Over the row" is geometric, held inside `lift`: wholly east of the strip's edge (`east`), so no group part or tie (a tie straddles it); below the board's top so far, so none of a radio module's group, still apart above; and starting before the row's east end. It replaced a list of fixed parts (the group, ties and radio), whose mutant survived on both boards (no listed part is ever a candidate there).
  - A part with no free spot within a metre is refused (`Internal`, naming it).
- **The row refuses by name** (14:46Z): the row always clears by lowering, so the name is the bound's. The Sentinel-03 case plants 100 × 97 mm, under the 97.15 mm the row reaches there: refused `OutlineUnreachable`, "over by 0.000 x 0.150 mm".
  - The ruling's 100 × 99 would pass on seeds 1 and 4 of the bounds specification (98.90 mm).
- **Sentinel-03's bounds:** accepted as recorded (`BOUNDS-S03.md`).
  - 8 of 9 seeds DRC-clean inside 100 × 100; seed 6 refused `OutlineExceedsBound`.
  - `emit` returns 98.40 × 99.55, with `VDD_3V3` 70.400 mV of 110, `VDD_3V3_RF` 88.089 of 145 and U10 1,589 / 1,913 / 1,758 mm², untrimmed.
  - The best is 95.90 × 98.90 (seeds 1 and 4). The 98.9 prediction holds on those two alone.
- **s024l re-blessed for the row ((A), ruled 14:46Z):**
  - **The trim, named:** U10's loss is planted at 1,100 mW. Untrimmed, with the ports out of the strip the board shortens (89.35 → 77.15 mm without J11), U10 keeps 1,124 mm² of F.Cu against 1,500, and `emit` refuses `BuckPourShort`.
  - **J11 added:** a second member 5 V port with no load of its own. J9 and J10 alone sit under the strip, so the region was one rectangle; with J11 the row runs past the strip, and `emit` draws the union. read-union now dies on real output.
  - **The fixture:** 79.60 × 79.30 mm; `check drc` passes every loop rule (U10's as in h2a, U12 C30 1,175, C31 1,325); U10 1,127 / 1,423 / 1,410 mm² against 1,000. The hot-plug plant grounds J11 on `GND` with J10.
- **h2a's four survivors:**
  - `POWER_APART` is removed (the branch deleted): s024l and Sentinel-03 are byte-identical with and without it.
  - The region's two width checks are planted, each failing alone: a rectangle clipped off the outline was silently dropped; a 0.5 mm strip in a union clear of the outline's edges.
  - read-union is killed by the fixture's union.
- **Removed:** a dead filter (the ports in the ties' taken list: their places are empty there); the radio group's second computation (`power_strip` takes it from `place`); one home for the ten-metre half-plane (`FAR_NM`).
- **Spike:** probe e's and f's diffs are trimmed to their `src` hunks (13,157 and 13,201 lines → 895 and 939), each full diff's sha256 in its PROBE note.

**Findings for the board follow-up (the work order's close):**
- **The strip is sized by its parts, not by its member buck's pour.** On s024l with the row, U10 keeps 1,124 / 1,298 / 1,185 mm² against the 1,500 its 1,170 mW needs. Only `BuckPourShort` refuses it, by name but after routing.
  - Sentinel-03 holds untrimmed: 1,589 / 1,913 / 1,758, its thinnest margin 89 mm² on F.Cu.
  - Sizing the strip needs a pour estimate before routing (option B, declined for h2b).
- **The s024l trim:** U10 at 1,100 mW (the 10 cm² point), named in the test's specification, as h1's was.
- **The GH ports' current (F37):** JST GH is rated 1.0 A per contact (eGH p. 1), against a 2,000 mA `VDD_5V` budget shared over Sentinel-03's J6, J7 and J8 with no share per port.

**h2b, the passes:**
- **Adversarial** (a fresh reviewer, from git objects; no `INV-08` break, path by path: `POWER_APART`'s branch was dead without a power ground, and `power_strip`, `alone`, `lift` and `Strip.south` are reached only with one):
  - **Fixed and planted:** a lifted part could land west of the strip's edge, inside the power ground's region (D3).
    - The lift now lands east of it, and its candidates are held geometrically (above).
    - **It happened:** under Sentinel-03's 100 × 97 plant, with the keep-out removed, the best outline is 98.40 × 97.25; with it, 95.90 × 97.15. The boards `emit` returns (s024l, Sentinel-03 at 100 × 100) are byte-identical either way.
  - **Recorded:**
    - **D1:** the lift's spot is held to the placed keeps at `GAP_NM`, not to the loop reserves or the MCU's pair approaches. Every loop-ruled part is placed before the lift, and both boards pass `check drc` and route; the board follow-up's `check drc` gates it.
    - **D2:** a test-path move (`moves`) below the row is not held by the outline, as h2's row was not.
- **Reduction (diff):** −3 duplicates (the radio group computed once, one ten-metre half-plane, the input column and the row through one helper) · 1 dead path removed (the ports filter) · 1 mechanism removed (`POWER_APART`) · 1 list replaced by geometry (the lift's fixed parts) · 0 protected kept.
- **Mutants:** 18, one per guard h2b adds or changes (`spike/4415/4415h/mutants-h2b.py`; the s024l case's in the pinned image). **18 of 18 killed**, each by the case it targets, at `60d5aa11`. No survivor is labelled.
  - h2a's four survivors are gone: `POWER_APART` removed; the region's width checks and read-union killed (above).
  - The lift's call-site list (`fixed`) survived on both boards and was replaced by the geometric area, which the unit case plants.
- **INV-08:** the 225-row hash list is identical to a fresh `main` `d32b7c8b` at `60d5aa11` (each built from git objects; the binaries differ).
- **Gates:** `bash ci/prepush.sh` at `48d13c17` (base `d32b7c8b`): every step passed, 3,534 tests passed and 0 failed (4,768 s); the route guard, the `ci/test-*.sh` fixtures, fmt, clippy, the shard plans, the 15 tools-only targets the change reaches, and `ci/gates.sh run`. `check drc` runs inside the four-layer cases (ERC, DRC with every loop rule, `check support`).
- **Size:** about 205 lines of code added and 59 removed (`git diff --numstat` from `d32b7c8b`, unit tests apart), and about 207 of tests; the fixture +1,558 −1,116. The forecast was about 150: the lift's geometric area and the shared connector helper took the rest.
- **Furnace ledger:** h2b's build output is under `/scratch/forge/aet-4415-cache` (`h2b/` the seed boards and the hash-list trees, `h2-m/a/` the scratch emits) and the worktree's `target/`. The scratch seed worktree (`/scratch/forge/aet-4415-probe2`, 1.6 GB) is removed; its script and results are in `spike/4415/4415h/bounds/`. Pruned at merge, keeping the text evidence.

## The work order's close-out: §2's acceptance, as met

| §2 item | Met by | Where |
|---|---|---|
| A fixture board, a declared power ground, single tie: beyond-the-tie currents charged 0 under the named condition | s024l-split, through public `emit` since h2a: `VDD_1V8`'s load (J9 in, U12 out, both on `GND_PWR`) charged 0 under "it enters on `GND_PWR`, which joins GND at R70 alone…" | `supply_four_layer_tier1` `a_placed_power_ground_is_read_from_the_copper_and_written`; F33, F37, F39 |
| The read board's bridge count is 1 | `ground_split` read from the copper: joins 1, R70 | the same case |
| Each planted case refused or charged by name | **a second join** (J9 on both nets): joins 2 (J9, R70), charged (case 11 since h2a, F37); **a member left on `GND`** (U12): joins 1, crosses, charged and named (F35); **the tie removed**: `NetLabelsDisagree` from the text, `GroundSplitUnjoined` from the read board; **a member buck split across the nets** (U10's EP on `GND`): joins 2 (R70, U10), the pad named unread (F37) | `a_port_on_both_grounds…`, `a_member_left_on_gnd_and_the_tie_removed…` |
| Every existing board byte-identical by a hash list; `ORDERED.sha256` 10 of 10 | the 225-row hash list identical to `main` at every stage (h2a at `837a6cf2` and `c6307740`; h2b at `60d5aa11` against `d32b7c8b`); `ORDERED.sha256` in prepush and CI | each stage's FEEDBACK passes; the PRs |
| U10's junction screen passes on the fixture with the split, or the stop names why | passes at 1,100 mW, the trim named (F35 for h1, F39 for the row); untrimmed, the stop's reason is `BuckPourShort`, U10 1,124 of 1,500 mm² on F.Cu. Sentinel-03 passes untrimmed | `a_placed_power_ground…` (≥ 1,000 a layer); `BOUNDS-S03.md` |
| Sentinel-03's predicted bounds, with the split and the chosen lever, in `spike/4415/` | `BOUNDS-S03.md`: the split with L-V1 (1.5 mm fan-out) and L-RF2 (`VDD_3V3_RF`'s own class); `emit`'s 98.40 × 99.55, `VDD_3V3` 70.400 / 110 mV, `VDD_3V3_RF` 88.089 / 145 mV; 8 of 9 seeds DRC-clean in 100 × 100 | `spike/4415/4415h/BOUNDS-S03.md`, `bounds/` |
| CI green on each stage; `ci/shard.sh plan` before every push | each stage's PR merged green: #426, #427, #431, #433, #437, #444, #447, #474–#476, #478–#482; h2b's below | the PRs |

- **Not built here, as fenced:** Sentinel-03's board change (`examples/sentinel-03.json` untouched), for the board follow-up with the findings above.
