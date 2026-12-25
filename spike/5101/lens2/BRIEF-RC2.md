**No sub-agents.** Do this work yourself. Do not start any agent, task or workflow.

# Brief: the AET-WO-5101 blind second lens on places (read-only)

You are the **second, blind lens** on an audit of where Aethelgard's code outside its IR assumes the STM32H7 or ST. A first lens classed these places. You are **not** shown its answers, and you must not look for them.
- **Never open** `spike/5100/places.tsv`, `spike/5100/overrides.tsv`, `spike/5100/lens1/`, `spike/5100/lens2/`, `spike/5100/PREDICTIONS.md` or anything under `spike/5101/`, or any scratchpad file except your input and your output.
- **The rows are mixed and shuffled.** Some are ST-specific and some may not be. Class each one on its own.

## Rules
- **Repository:** `/scratch/forge/aethelgard-5101`.
- **Read only:** no edits, no git writes, no cargo, podman, builds, tests or network, and no MCP tools. Use `rg`, `sed -n`, `awk` and Read.
- **Write exactly one file:** your output path.
- **Never answer from memory** about any chip. Judge from the code, and from ST's side alone. Never name a second chip family.

## The rule
Read `spike/5100/CLASSES.md` in full, **including every amendment in §7 (1 to 12) and the seams in §8,** and `spike/1219/RULES.md` §2 and §6. The amendments are binding.
- **Classes:** V, N, S, A or D. When unsure, take the more coupled class (S > A > N > V) and put `? <doubt>` in `flag`.
- **A ruling that applies to nothing:** if a row is in fact nothing ST-specific, class it **V** and say so in `job`.

**Read each place's full body,** from its first line to its last, not just its signature or comments.

## Input (tab-separated, no header)
`id`, `path:line`, `last-line` (`?` if you must find it), `kind`, `name`.

## Output TSV, with a header row, one row per input id, no tabs inside cells
`id`, `span` (`L<first>-L<last>`), `class` (V/N/S/A/D), `flag` (empty or `? <doubt>`), `bug` (empty or `BUG <path:line evidence>`), `seam` (one tag from CLASSES §8, or `-` for V), `job` (≤ 12 words), `what` (≤ 25 words: the ST-specific lines, with line numbers), `inv08` (no/risk/yes), `inv08_why` (≤ 10 words).

`bug` is strict: the H7 assumption must give a **wrong** answer today on some reachable input. A refusal is not a bug, and neither is a portability cost.

## Reply when done (at most 150 words)
- the counts per class;
- every BUG;
- the rows where you hesitated most;
- any case CLASSES.md, with its amendments, still does not settle.
