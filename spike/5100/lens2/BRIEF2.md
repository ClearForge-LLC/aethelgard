# Lens 2 brief: AET-WO-5100, the blind second lens (read-only)

You are the **second, blind lens** on an audit. It asks where Aethelgard's code outside its IR assumes the STM32H7 or ST. A first lens classed these places. You are **not** shown its answers, and you must not look for them: never open `spike/5100/lens1/`, `spike/5100/PREDICTIONS.md`, or any file under `/tmp/claude-1001/s/919619716245/scratchpad/w/` except your input and your output.

## Rules
- **Repository:** `/scratch/forge/aethelgard-5100`.
- **Read only:** no edits, no git writes, no cargo, podman, builds, tests or network, and no MCP tools. Use `rg`, `sed -n`, `awk` and Read.
- **Write exactly one file:** your output path.
- **Never answer from memory** about any chip. Judge from the code, and from ST's side alone.

## The rule
Read `spike/5100/CLASSES.md` in full, **including every amendment in §7 (1–8) and the seams in §8**, and `spike/1219/RULES.md` §2 and §6. The amendments are binding. Note these four in particular:
- **5:** a register word is classed by its input.
- **6(a):** a register reset value is S.
- **6(b):** A is for items with a body only; a struct, enum, const or static is classed by its fields.
- **7:** between S and A, the job at the signature decides, so a whole emitter with a neutral job is A even when its body writes ST-only text.

**Read each place's full body, from its first line to its last line,** not just its signature or comments.

## Input (tab-separated)
`id`, `path:line`, `last-line` (`?` if you must find it), `kind`, `name`.

Rows whose kind is `file-or-recall` are a whole file, a script, or an item a reader found. Read the named path and line.

## Output TSV, with a header row, one row per input id, no tabs inside cells
`id`, `class` (V/N/S/A/D), `flag` (empty or `? <doubt>`), `bug` (empty or `BUG <path:line evidence>`), `seam` (one tag of CLASSES §8), `job` (≤ 12 words), `what` (≤ 25 words, the ST-specific lines with line numbers), `inv08` (no/risk/yes), `inv08_why` (≤ 10 words).

`bug` is strict: the H7 assumption must give a **wrong** answer today on some reachable input, not a refusal and not a portability cost.

## Reply when done (≤ 150 words)
- the counts per class;
- every BUG;
- the rows where you hesitated most;
- any case CLASSES.md (with its amendments) still does not settle.
