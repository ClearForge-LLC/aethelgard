# AET-WO-4429: exit 70 has one contract, and every path keeps it

**Repo:** `ClearForge-LLC/aethelgard` · **Base:** live `main` (from `19a05bfc`, #550).
**Branch:** `wo/aet-4429-exit70`.
**Author:** Claude (architect) · **Builder:** strong tier, with an adversarial pass and a reduction pass.
**Phase:** a §7.1 follow-up to `AET-WO-4428`.
**Cadence:** a short step 0 (every exit-70 path listed), then one build stage and one PR.

**Why.** Exit 70 means "the tool is broken, not your input". What a caller sees there has drifted:
- `crates/aethelgard-cli/README.md:20` says only `solve` and `emit` exit 70, and that nothing is printed on stdout;
- since #550, `validate`, `verify`, `prove --spec`, `check pinout` and `check drc --spec` can exit 70 too, and `validate` prints JSON there (D4);
- §7.1 lists six paths that print a refusal on stdout at 70: `pinout.rs:58` and `:150`, `main.rs:1837` and `:2081`, `verify.rs:2322` and `:2882`;
- the ledger's exit-70 mapping is written twice: `main.rs:3911` (`ledger_unbuilt`) and `verify.rs:2322`.

So a caller can't tell what an exit 70 will print. `RUL-22` says a decision has one source.

> **What this is.**
> 1. **Step 0:** list every exit-70 path, with `file:line`, its command, and what it prints on stdout and stderr.
> 2. **One contract:** one rule, in `stopped()` and `emit`, decides what exit 70 prints, and every path goes through it. The contract is written once, in the README row, naming every command that can exit 70. D4's ruled JSON at `validate` stays, stated in that row.
> 3. **The ledger's mapping is written once.**
> 4. **Tests:**
>    - an enumeration test runs each path's plant and asserts the contract;
>    - a mutant for `refused` skipping `silent`, and one for `acknowledgements_current` dropping its internal arm (`main.rs:4158`, #550 F6), each killed.
> 5. **Carried:** list the radio-load rule's repeats in FEEDBACK as one finding (`ir/radio.rs:1053`, `:1061` and `:1071`, beside `schematic_power.rs:916`, #550's F8). Fold them only if it's a one-source change with no byte moved.
>
> It is NOT: a change to any exit code other than 70, or to any refusal's kind or text at other exits.

## Acceptance

Every exit-70 path is on the step-0 list and keeps the one contract. The README row matches the code, and the enumeration test asserts it. The mutants are killed, and no committed board, verdict or hash-listed file changes a byte. `bash ci/prepush.sh` (or, with the lock held, CI on the merge, per the 2026-12-26 ruling) and the full CI pass.

## Flag-and-stop

- A path whose output a committed fixture, the MCP server, or the README's quickstart depends on.
- Any exit code other than 70 would move.

## Amendment 1 (2026-12-26, the architect, on aetver's step-0 stop)

Step 0 found 35 exit-70 sites. 22 are silent on stdout (A), 8 print a JSON refusal (B, including `speeds.rs:107`, which the list missed), and 2 can't be undone (C: `campaign`'s earlier lines, and `mcp`'s frames). `mcp.rs:339-358` returns a structured result only when the child's stdout is exactly one JSON line. So silencing B would cost MCP clients their structured 70, and that trips flag-and-stop 1.

**Ruled (ii): a refused 70 prints its JSON refusal on stdout everywhere.**
- Every refusal path goes through `refused`, and `silent` is removed.
- `diagnose`-only sites (A), which have no refusal to print, stay silent on stdout.
- #550's pin-table silence reverts to JSON. That supersedes `AET-WO-4428` D3-ii (a) for stdout only; its one-source rule stands.
- The stderr line `aethelgard: <message>` becomes universal at 70, for B too.
- README:20 reads: "a refusal on stdout when the CLI can name one, else nothing; the reason is always on stderr", naming every command that can exit 70, and C's two cases.

**Why (ii):** MCP is the caller that most needs a parseable 70, D4 already chose JSON, and (ii) moves one behaviour (the pin table, across 9 commands) where (i) moves seven.

The enumeration test asserts the rule at every site.
