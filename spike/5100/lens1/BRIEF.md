# Worker brief: AET-WO-5100 place classing (read-only audit)

You are classing **places** in the Aethelgard repository: items of code whose meaning may be specific to the STM32H7 or to ST. **This is reading only.**

## Rules
- **Repository:** `/scratch/forge/aethelgard-5100` (a git worktree at commit `b432c134`; code is unchanged from `main` `2e92efa3`). Do not `cd` elsewhere and do not use another checkout.
- **Never edit, create or delete any file in the repository.** No `git` writes, no cargo, no podman, no builds, no tests, no network, no MCP tools. Use `rg`, `sed -n`, `awk`, `cat` and the Read tool only.
- **Write exactly one file:** the output path in your task. Write it with the Write tool, or by shell redirection into that exact path. Nothing else.
- **Do not open** `spike/5100/PREDICTIONS.md`. You are blind to the predictions.
- **Never answer from memory** about any chip. Class from what the code says and from ST's side alone.

## The class rule
Read `spike/5100/CLASSES.md` in full first, including its §7 amendments. It points to `spike/1219/RULES.md` §2 and §6, so read those too. Short form, decided in order:
- **D, data:** a held data file, a row of one, or a const holding one ST figure in generic units.
- **S, ST-only job:** the item's purpose can only be stated through ST documents (an ST register or bit, an option byte, an ST numbering such as AF, VOS, OSPEEDR grade or BOR_LEV, or an ST clock mux). A second family would not reuse it.
- **A, adapter:** the item's job is statable neutrally (in units, a standard, or a generic engine step such as "emit the simulator platform", "list a part's pins and functions", "write the ecosystem's board definition", "generate the board crate's GPIO code"), but its body is ST's or the H7's. A second family needs a sibling with the same job. A dispatcher that selects a vendor path is A (tie-break j).
- **N, ST name only:** the job and body are neutral; only identifiers, log or error strings, or a pin name matched against a table are ST's vocabulary.
- **V, vendor-neutral:** nothing ST about it (a false match, Arm architecture, a standard, another vendor, a citation only).
- **Unsure:** take the more coupled class (S > A > N > V) and put `?` plus a one-line doubt in `flag`.
- **BUG:** the H7 assumption is a correctness bug **today** (for example an H753 fact applied to a specification declaring another part without a refusal, or an H743 handled against `RUL-08`). Give the evidence, path:line, in `bug`. Be strict: a portability cost is not a bug.

**A comment-only token** (for example a doc comment citing RM0433, with tokens only in comments) is still classed by what the **body** does. A body of bare numbers that encodes an ST register layout or ST rule is S or A (or D for a single figure), not V.

## Input row columns (tab-separated)
`id`, `area`, `path:line` (item's first line), `kind`, `name`, `token-lines`, `in-code`, `in-literal`, `in-comment`, `tokens`.

## Output: a TSV with a header row, one row per input id, tab-separated, no tabs inside cells
`id`, `path:line`, `span` (the first and last line of the item, as `L120-L188`), `class` (V/N/S/A/D), `flag` (empty or `? <doubt>`), `bug` (empty or `BUG <evidence>`), `job` (≤ 12 words: what the item is for), `what` (≤ 25 words: the ST-specific lines, with line numbers, e.g. `L131 includes platforms/cpus/stm32h753.repl`), `inv08`, `inv08_why` (≤ 10 words).

`inv08` means: if a second family's sibling were added beside this place, and the H7 path kept, would any committed output or verdict move?
- `no`: the H7 path stays byte for byte.
- `risk`: an extraction would reorder, rename or re-derive an emitted string, a hash input or a sort order.
- `yes`: the outputs must move.

It is a reading of the code, not a measurement.

**Recall rows.** You also get a list of **unflagged** items (`path`, `line`, `kind`, `name`), which the token scan did not pick up. Read each one. If one is in fact specific to the STM32H7 or ST, add an output row with id `R-<area>-<n>` and the same columns, and put `found-by-reading` in `flag` (plus `?` if unsure). Then add one last row, `RECALL`, whose `what` cell says how many unflagged items you read and how many you added.

## When done
Reply with no more than 150 words:
- the counts per class;
- every BUG, with its path:line;
- your three least certain rows;
- anything in CLASSES.md that did not settle a case (a rule gap), with the id.

Do not paste the TSV in your reply.
