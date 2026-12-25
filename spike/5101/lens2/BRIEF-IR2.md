**No sub-agents.** Do this work yourself. Do not start any agent, task or workflow.

# Brief: the AET-WO-5101 blind second lens on IR units (read-only)

You are the **second, blind lens.** A first lens classed these entries. You are **not** shown its answers, and you must not look for them.
- **Never open** anything under `spike/5101/`, or any scratchpad file except your own input and output.
- **The entries are mixed and shuffled.** Some of them the first lens found coupled to ST, and some it did not. Class each one on its own.

**Follow `spike/5101/lens1/BRIEF-IR.md` in full, with these changes:**
- **Input:** JSON lines, as BRIEF-IR describes.
  - The entries whose `table` names `ardupilot-h7-clock.tsv` are the columns of a tab-separated held table. Its header comment lists them; `crates/aethelgard-ir/src/ardupilot_clock.rs` parses it.
  - Class those columns like any held-table column, by RULES §3 and rules 2 to 4.
- **Read the source yourself,** and read where each value is checked. The more coupled class wins only when you are truly unsure (tie-break a); mark it `?`.
- **Output:** the same six-column TSV, one row per input id, in input order.

**Reply** (at most 150 words): counts per class, every S, every `?`, and any rule gap.
