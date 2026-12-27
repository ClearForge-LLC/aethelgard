# AET-WO-4429 FEEDBACK

Builder `aetver`. Base `main` `19a05bfc` (#550, `AET-WO-4428`). Line numbers are at this branch's head unless a finding says main's.

## Rulings relied on

- **Step 0, stopped at 2026-12-26T21:0xZ** (WO flag-and-stop 1: the MCP server depends on a 70's stdout). **Ruled (ii), architect 21:12Z**, recorded as `AET-WO-4429` Amendment 1 (#552):
  - "A refused 70 prints its JSON refusal on stdout everywhere, through `refused`, and `silent` goes."
  - "`diagnose`-only sites stay silent on stdout."
  - "#550's pin-table silence reverts to JSON; that supersedes 4428 D3-ii (a), for stdout only."
  - "The stderr line `aethelgard: <message>` becomes universal at 70."
  - "README:20 states the rule and names every command, and C's two cases." "`speeds.rs:107` is in scope."

## Findings

### F1. Step 0: every exit-70 path, on main `19a05bfc`

The CLI has 35 sites; the run.rs reaper, guardian and trampoline 70s are left out. Those are internal processes: the CLI reads their status file, never their exit code. The full table, with each site's command, trigger and printer, was posted on the bus at 21:0xZ (`~/.cache/aet-4429-step0.md`). It was mapped by a subagent and spot-checked against `speeds.rs`, `mcp.rs`, `campaign.rs` and `pinout.rs`. In four groups:
- **A. Nothing on stdout, the reason on stderr (22 sites):**
  - main.rs:558, :563 (the parent), :3882 (the pin table, #550's silence), :4502, :4630, :4643;
  - verify.rs:937 (a gate child's 70), :2483, :2688, :2889;
  - campaign.rs:753; propose.rs:233, :336, :355, :380; mcp.rs:431, :441, :458, :479.
- **B. A JSON refusal on stdout and nothing on stderr (8 sites):**
  - main.rs:1821 (`prove --spec`'s `board_tree`), :2065 (`twin_stop`'s `Register`), :3912 (`ledger_unbuilt`, D4);
  - verify.rs:2322 (its ledger step), :2882 (`PackageBuiltUnstated`);
  - pinout.rs:58 (`UnsupportedPart`), :145 (the parts table);
  - **speeds.rs:107**, a bare `70` that the WO's list missed.
- **C. Lines already on stdout before the 70:** campaign.rs:1165, :1391, :1395, :1399, :1474 (the earlier scenarios' lines) and :841, :1382 (a B refusal after them); mcp.rs:489 (the session's frames).
- **D.** main.rs:4754, `emit`'s own write failure (a partial line may be on stdout); main.rs:523, `--help` that cannot be printed.
- **What depends on it:** `mcp.rs:339-358` gives a structured `{exit_code, verdict}` only for a child whose stdout is exactly one JSON line. No committed fixture asserts a 70's stdout. `campaign_tier2.rs:1655` asserts empty stdout at a 70 of group C before any line is printed, which is still true.

### F2. The one rule, built

- **`refused_to(out, err, report, message, code)`** (`main.rs`) is the rule. A refusal's JSON line goes to stdout at every exit, and at 70 its message also goes to stderr, as `aethelgard: <message>`.
  - `refused`, `refused_as` (for `verify`'s refusal type) and `stopped` are its only callers.
  - `emit` and `diagnose` keep one format each, through `emit_to` and `diagnose_to`.
- **Removed:** `silent` and its message prefix.
- **Now through the rule.** Every refusal printed at a code that varies, which could be 70, goes through it:
  - `verify::refuse`, and `verify`'s `parse_spec` arm;
  - `campaign::refuse`, `effective`'s base refusal, and its three hand-written `Stop` → `emit` conversions, now `crate::stopped`;
  - `extract`'s `read_spec` arm, its `refuse` closure, and its `undeclared` `Stop`;
  - `main.rs`'s `emit_design` and `read_spec` arms;
  - `speeds.rs:107`, which now uses `EXIT_INTERNAL`.
  - The `emit(` of a refusal left in the source all pass a fixed exit that is not 70.
- **The ledger's mapping is written once:** `verify`'s ledger step refuses by `ledger_unbuilt`. Its stdout bytes are unchanged, because `verify`'s and `main`'s refusal types serialise alike when `claimants` and `path` are absent.
- **README:**
  - row 20 states the rule, names every command that can refuse at 70 and every case with nothing on stdout, and C's two cases, and says what an MCP client sees;
  - `check pinout`'s 70 row names the parts table and `UnsupportedPart`.

### F3. The bytes that move

None is reachable without a corrupted build, a closed reader or a vanished parent.
- **stdout:** the pin table failing its own check now prints its JSON refusal, kind `SourceHashMismatch` or `MalformedSource` and message "the pin table is unusable: …", on every path in F1's A row for main.rs:3882. That is #550's silence reverted, as ruled. Exit 70, as before.
- **stderr:** every B path now also writes `aethelgard: <message>`.
- **MCP:** a pin-table 70 now reaches a client as a structured result, as the other refused 70s already did.
- No other exit code, kind or message moves.

### F4. Tests and the adversarial pass

**New unit tests** in `main.rs`:
- `a_refused_70_prints_its_refusal_and_its_reason`: the rule on buffers, at 70 and at three other exits;
- `every_exit_70_refusal_keeps_the_contract`: the pin table's two internal kinds, `ledger_unbuilt`, `twin_stop`'s `Register` and `check pinout`'s `UnsupportedPart`, each through the rule;
- `every_refusal_at_a_varying_code_takes_the_rule`: a scan of `src/`, which holds the B refusals no test can build (`board_tree`'s, the parts and speeds tables', `verify`'s package and ledger steps) to the rule by construction;
- `acknowledgements_on_a_corrupted_table_are_refused_as_internal`: `acknowledgements_current` now takes its table loader as a parameter, so a test can hand it a corrupted table.

No CLI-level plant reaches a 70: `check pinout` always loads the H7 table, so even `UnsupportedPart` needs a corrupted build.

**Mutants.** Each was planted alone against the bin's unit tests, the failing assertion read, and the source restored:
- `refused_to` skipping the stderr line (#550 F6's `refused` survivor, in its new form): killed by the contract test and the enumeration (stderr `""`);
- the stderr line at every exit: killed (`aethelgard: m` at exit 2);
- `acknowledgements_current` dropping its internal arm (#550 F6's other survivor): killed (`("UnwitnessedAcknowledgementStale", 2)`);
- `speeds.rs` back to `emit(…, 70)`: killed by the scan;
- `campaign`'s `Stop` hand-converted around `stopped`: killed by the scan;
- `radio::own_rail` always false (F5): killed by the three `validate_cli` tests of 4428 F3.

### F5. The radio-load rule, folded

- **Before:** "a radio module on a rail of its own, not the MCU's" was written six times:
  - `ir/radio.rs:1053`, `:1061`, `:1071`;
  - `ir/off_domain.rs:475`, which the WO did not list;
  - `eda/supply.rs`'s `load_of`;
  - `eda/schematic_power.rs:916`.
- **Now:** it is `aethelgard_ir::radio::own_rail(spec, m)`, used at all six.
- It is a predicate with the same truth table at every site, so no byte moves. The IR's radio and off-domain tests, eda's 299 unit tests and `validate_cli` pass.

### F6. Gates

- `cargo clippy --workspace --all-targets -D warnings`, fmt, the RUL-23 ratchet, the route guard, the bin's 333 unit tests, `validate_cli`, `solve_cli` and `mcp_tier1`: pass.
- **Reduction pass (diff):** nothing to remove · 0 duplicates removed · 0 dead paths removed · 0 protected kept · 3 findings below. Run by a fresh subagent on the code diff, which showed the grep for each claim.
  - It found no remaining copy of a fact this diff touched: the `Stop` → refusal conversion, the `aethelgard: ` line, the own-rail test, a refusal `emit(` at a varying code, or the ledger mapping.
  - Kept: `verify`'s own refusal type. Merging it into `main`'s would need a non-`'static` kind (`verify.rs:934` builds one from a gate's JSON) and a second `entries` type, which costs more than its 15 lines.
  - **Findings, outside the diff's facts:**
    - `extract.rs:559` and `:609` build the same `UNREADABLE` refusal from `bound::Refused` twice;
    - `speeds.rs:98` and `:106` build `Refusal::new(e.kind(), None, e.to_string())` at two fixed codes;
    - the enumeration test's `of` closure repeats `stopped`'s conversion, test code only.
- `bash ci/prepush.sh`: green at `933ca2d6` (main `d9f8977f` merged), 21:22–23:48Z, "every step passed". The pushed head adds only this FEEDBACK line. Main had moved to `b814bff5` (#552, #553, #555); none of it touches `crates/`, `ci/` or `.github/`, so it is not merged (the 2026-12-26 ruling: CI judges the merge).
- `AET-WO-4428`'s queued prepush at `bb893e2d`: green, 18:39–22:02Z. It found nothing, so nothing is added.

### F7. The review round (architect 2026-12-27T00:40Z): B1, D1, D2 and two nits

- **B1 (blocking):** the tests called `refused_to` directly, so a silenced `refused` survived them.
  - Now every printer (`emit`, `diagnose`, and through them `refused`, `refused_as` and `stopped`) writes through `on_streams`. Under a test's `captured` it writes to buffers instead.
  - The contract tests drive the real `refused` and `stopped`. Two new verify tests drive the real `refuse` and `internal_gate`.
  - **Killed (each run's failing tests read):**
    - the review's plant, `refused` silent at 70: stdout `""`, in `a_refused_70_prints_its_refusal_and_its_reason` and `every_exit_70_refusal_keeps_the_contract`;
    - `stopped` calling `emit` instead of `refused`: the enumeration and the scan;
    - `verify::refuse` given `""` as its message: stderr `aethelgard: \n`, in `verify_s_refusal_at_70_prints_its_json_and_its_message`.
  - **Rerun against the new tests, all still killed:**
    - the five F4 mutants in the script: rule skipped, rule at every exit, acknowledgement internal dropped, speeds bypass, campaign stop bypass;
    - by hand, `own_rail` always false: killed by the same three `validate_cli` tests.
- **D1, ruled "print it":**
  - `emit`'s vendored-library failure (`main.rs` `emit_design`) and `generate`'s internal error (`main.rs` `generated`) now refuse by `library_unusable` and `generator_input_unusable` through `refused`, with the error's own kind.
  - The test pins `LibraryCorrupt` for a missing library file and `MalformedSource` for a register header.
  - Their messages keep the old stderr words, held by `d1_refuses_in_its_old_words`. A mutant of the library message is killed by it.
  - Both are removed from the README's nothing-on-stdout list.
  - `verify` reaches the second site too: `verify.rs:2317` calls `crate::generated` and returns its code. I read that path; no test drives it.
- **D2, ruled "forward it when it's in hand":** `gate()` already held the child's stdout (`out.stdout`), so no plumbing was added.
  - At a gate's 70, `internal_gate` forwards the gate's last stdout line byte for byte (a `RawValue`), through `refused_as`, with `gate `<name>` exited 70` as the stderr reason.
  - A gate that printed nothing leaves stdout empty.
  - Held by `a_gate_s_exit_70_refusal_is_forwarded_unchanged`. Dropping the forward is killed (stdout `""`).
- **What moves** (only a corrupted build reaches any of it):
  - `emit` and `generate` print a JSON refusal on stdout at those 70s, with stderr unchanged;
  - `verify` forwards a gate's 70 refusal on stdout.
- **Not held by a test:** the call sites. Reverting the two D1 sites or `gate()`'s 70 arm to `diagnose` would pass, as in #550 F6. The mappings and printers they call are held.
- **Nit 2:** the scan's doc comment now states its limits. It reads a refusal only by a first argument spelled `&Refusal…`, `&r` or `&refusal`, and does not judge a diagnose-only `ExitCode::from(70)`.
- **Nit 1:** `own_rail` sits above `references`' doc comment, which `references` keeps again.
- **Checks run before `ci/prepush.sh`:**
  - workspace clippy `-D warnings` and fmt;
  - bin unit tests 336/336; `validate_cli` 27, `solve_cli` 18, `mcp_tier1` 23;
  - the RUL-23 ratchet 10, the ir radio unit tests 3, and the route guard.
- **`ci/prepush.sh`: not run for this round.** It sat 4th in the suite-lock queue from 02:40Z. The architect ruled at 03:50Z to push on targeted checks with CI judging (the 2026-12-26 ruling), so I left the queue. On the merged tree `e87b5aba` (main `a101c163`):
  - clippy `-D warnings` is clean;
  - the bin unit tests pass 348/348;
  - the B1 plant is killed again by the two contract tests;
  - `verify::refuse` given `""` is killed again by `verify_s_refusal_at_70_prints_its_json_and_its_message`.

### F8. The re-review (architect 2026-12-27T04:30Z): D2's shape check, two nits

- **D2, blocking: `internal_gate` forwarded any valid JSON** (a pass, `42`, `null`, `"x"`) at 70.
  - Now it forwards the gate's last line only when the value already parsed into `ran.lines` has `ok` false and string `error.kind` and `error.message`. Anything else is diagnose-only.
  - It forwards the raw text of that line, not the re-serialized value. serde_json here has no `preserve_order`, so re-serializing would reorder the keys.
  - `a_gate_s_exit_70_refusal_is_forwarded_unchanged` now also runs the pass line, `42`, `null`, `"x"`, an error with no `message`, and no line. Each expects stdout empty, the stderr reason and exit 70.
  - **Killed, failing test read:**
    - forward without the shape check: the pass line was printed;
    - forward dropped, rerun on the new code: stdout `""`.
- **Nit, "byte for byte":** the stdout goes through `from_utf8_lossy`, so `internal_gate`'s doc, its test's doc and README row 20 now say "as parsed". The README also states the refusal shape.
- **Nit, outside this PR's change (predates it):** a gate that exits 70 with a torn or non-JSON last line ends `verify` at exit 5 (`ToolError`, "printed a line that is not JSON"). The parse loop (`verify.rs:928-937`) refuses before the exit code is looked at, so `internal_gate` is never reached. I read the path; I didn't change it. Open for a ruling: should a gate's 70 be judged before its lines are parsed?
- **Checks at this round** (on the targeted-checks ruling; `ci/prepush.sh` not run): `aethelgard-cli` clippy `--all-targets -D warnings` clean, fmt, bin unit tests 348/348, and the route guard. Main `08315e50` (#558, docs only) is not merged.
