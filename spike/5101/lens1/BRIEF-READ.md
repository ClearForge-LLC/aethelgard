**No sub-agents.** Do this work yourself. Do not start any agent, task or workflow.

# Brief: an AET-WO-5101 recall reader (read-only)

AET-WO-5100 audited where Aethelgard's code outside its IR assumes the STM32H7 or ST. It found its places mostly by a token scan, which missed some, and five files were never read item by item. You read one range of those files **in full, item by item.** You classify every item an ST-specific place that the scan missed.

## Rules
- **Repository:** `/scratch/forge/aethelgard-5101` (a git worktree at commit `675a8163`). Do not `cd` elsewhere.
- **Read only.**
  - Never edit, create or delete a repository file.
  - No `git` writes, no cargo, podman, builds, tests or network, and no MCP tools.
  - Use `rg`, `sed -n`, `awk` and the Read tool.
- **Write exactly one file:** the output path in your task.
- **Do not open** `spike/5101/`, `spike/5100/PREDICTIONS.md`, `spike/5100/lens1/`, `spike/5100/lens2/` or `spike/5100/places.tsv`, or any scratchpad file other than your own input and output. Your input already says which items 5100 counted.
- **Never answer from memory** about any chip. Class from what the code says, and from ST's side alone. Never name a second chip family.

## The class rule
Read **`spike/5100/CLASSES.md` in full,** including every amendment in §7 (1 to 12) and the seam tags in §8. It points to `spike/1219/RULES.md` §2 and §6; read those too. The amendments are binding.

**The short form, decided in order:**
- **D, data:** a held data file, a row of one, or a const holding one ST figure in generic units. A literal name list is D (amendment 10).
- **S, ST-only job:** the item's purpose can only be stated through ST documents: an ST register or bit, an option byte, an ST numbering (AF, VOS, OSPEEDR grade, BOR_LEV) or an ST clock mux. An instance-keyed derivation is S (amendment 11).
- **A, adapter:** the item's job is statable neutrally, in units, a standard or a generic engine step, but its body is ST's or the H7's. A second family needs a sibling with the same job.
  - **Between S and A:** the job at the signature decides for judges and emitters (amendment 7).
  - **Amendment 12a:** a reader of S content, meaning ST types, the header, held ST tables, `&self` of an S type or ST register words, takes S when its body reads that content.
- **N, ST name only:** the job and body are neutral. Only identifiers, log or error strings, or a pin name matched against a table are ST's vocabulary.
- **V, vendor-neutral:** nothing ST: Arm architecture, a standard, another vendor, or a citation only.
- **Unsure:** take the more coupled class (S > A > N > V), and put `? <doubt>` in `flag`.
- **Comment-only tokens:** a doc comment that only cites RM0433 does not make an item ST. Class by what the **body** does. A body of bare numbers that encodes an ST register layout or ST rule is S or A (or D for one figure), not V.
- **BUG:** the H7 assumption gives a **wrong** answer today on some reachable input. A refusal is not a bug, and neither is a portability cost. Give the evidence as path:line.

## Input (TSV, header row)
`path`, `line`, `end`, `kind`, `name`, `lines`, `in5100`.
- **One row per item** of your range. `fn` rows inside an `impl` appear after the impl row.
- **`in5100`:** the 5100 place ids for that item, or `-` if 5100 has no row for it.
- **Range:** your task names the line range of each file you own. Also read any code in that range that lies between items, such as macro invocations or `use` lists.

## Output (TSV, header row, one row per input row, in input order, no tabs inside cells)
`path:line`, `kind`, `name`, `verdict`, `evidence`, `class`, `flag`, `bug`, `seam`, `job`, `what`, `inv08`, `inv08_why`

- **`verdict`:** one of `counted` (`in5100` is not `-`: 5100 has it, so do not re-class it), `neutral` (you read it and nothing in it is ST-specific), or `place` (`in5100` is `-`, and it is ST-specific: a missed place).
  - An `impl` block is a container. Its verdict is `neutral`, unless it holds items of its own outside its fns (consts, types); its fns get their own rows.
- **`evidence`:** for every row, one line number inside the item with a few words saying what you read there. This proves the item was read.
- **For a `place` row,** fill in:
  - `class` (S/A/N/D/V by the rule above) and `flag`;
  - `bug` (empty, or `BUG <path:line evidence>`);
  - `seam` (one tag from CLASSES.md §8);
  - `job` (≤ 12 words);
  - `what` (≤ 25 words: the ST-specific lines, with line numbers);
  - `inv08` and `inv08_why` (≤ 10 words).
  - `inv08` asks: if a second family's sibling were added beside this place and the H7 path kept, would a committed output or verdict move? `no`: the H7 path stays byte for byte. `risk`: an extraction would reorder, rename or re-derive an emitted string, a hash input or a sort order. `yes`: the outputs must move.

  For `counted` and `neutral` rows, leave these columns empty.
- **Last row:** a row whose `path:line` is `TOTAL`, and whose `evidence` says how many items you read, how many places you found, and the line range you covered.

## Reply when done (at most 150 words)
- items read; places found, per class;
- every BUG;
- your three least certain rows;
- any case CLASSES.md does not settle.

Do not paste the TSV.
