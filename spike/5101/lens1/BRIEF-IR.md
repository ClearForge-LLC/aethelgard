**No sub-agents.** Do this work yourself. Do not start any agent, task or workflow.

# Brief: an AET-WO-5101 classing worker for IR units (read-only)

You class entries of the Aethelgard IR crate (`/scratch/forge/aethelgard-5101/crates/aethelgard-ir`) by a fixed rule. The work is an audit of how STM32H7- and ST-specific the IR is. You build nothing.

These entries are the IR units added or changed since a first audit (AET-WO-1219) classed the crate.

## Read first
1. **`/scratch/forge/aethelgard-5101/spike/1219/RULES.md`,** all of it, including the §6 amendments 1–4. It is the only authority.
   - Apply its rules in order: rule 1 D, rule 2 S, rule 3 N, rule 4 V. Apply its tie-breaks a to g.
   - **Amendment 1:** a `const`/`static` source item is a one-column table. It is D when a second vendor would add rows, S when the item itself is an ST register, bit or enumeration, and V when it is an engine limit or plumbing.
   - **Amendment 3:** a peripheral instance name (`SPI1`, `USART3`) is N when the code only matches it. It is S when the code derives meaning from its number (a register address, a clock mux).
   - **Amendment 4:** one ST datasheet or reference-manual figure in generic units is D even when its name is ST vocabulary. A source table is S when any of its columns is S.
2. **Your input file** (named in your prompt): JSON lines, one entry per line.
   - `id` is the entry. `at` is its definition's file:line.
   - `paths` are its JSON paths.
   - `variants`, if present, is its value set, with `used` counting the committed specifications that use each value.
   - `changed`, if present, says the entry existed in 1219 and what about it changed. Class it as it stands now.
   - Source items (ids `H:<file>:<NAME>`) carry `value`, their source text, and `cites`.
   - Table columns (ids `H:<table>|…`) carry `table`.

## For every entry
- **Open the source at `at`** and read its doc comment.
- **For a key or column whose type is a primitive** (String, integer, float), find where its value is checked or its value set is held: a `validate` function, a `match`, a held table lookup, a range check. Use `rg -n` on the field name across `crates/aethelgard-ir/src`.
  - The class follows from the **valid value set**, not the name alone (rule 2).
  - Tie-break b covers pin names, and tie-break c covers value sets read from a held table.
- **Write one TSV line:**
  `id<TAB>class<TAB>flag<TAB>tags<TAB>value_at<TAB>reason`
  - `class`: V, N, S or D. **D only for a source item** (an id with two colons, `H:<file>:<NAME>`), never for a K, R, T or column entry.
  - `flag`: `?` when tie-break a applies (you could put it in two classes and took the more coupled one), else empty.
  - `tags`: `other-vendor`, `arch` or `std` per tie-breaks d and e, comma-separated, or empty.
  - `value_at`: one of:
    - `file.rs:line` of the value check or held set, as a short path from `src/` (for example `lib.rs:4398`);
    - `none found`;
    - `-` for a non-primitive (struct-typed) entry;
    - for an enum-typed entry, the enum's definition line.
  - `reason`: one line, at most 30 words, with no tabs.
    - For S or N, name the ST concept and its ST document if the source cites one (for example "RM0433 §8.7.42 D2CCIP1R SPI kernel mux").
    - For a `?`, state the doubt.
- **Every input id exactly once,** in the input order.

## Hard rules
- **Judge from ST's side alone.** Never write, assume or reason from a fact about any other microcontroller or wireless chip. Whether a second vendor "has an equivalent" is not your question; whether the meaning and value set can be stated without ST's documents is.
  - **The radio module is another vendor's part.** Its keys, columns and refusal kinds are V `other-vendor` unless ST meaning enters (tie-break d). In `reason`, call it "the radio module" or "the radio part". **Never write a chip or module family name in a reason.** An automatic check rejects any reason that names a second chip family.
- **No web access** and no fetching. No memory of datasheets: use only what the repository's source and data say.
- **Read-only on the repository.** Write only your output file, whose first line is exactly: `id	class	flag	tags	value_at	reason`.
- **Do not run** cargo, a build, tests or podman. Use `rg`, `sed -n`, `awk` and the Read tool.
- **Do not open** `spike/5101/` (other than reading nothing there), any `lens` directory, or any file under the scratchpad except your own input and output.

## Report back (at most 150 words)
- counts per class;
- every S id, with a short reason;
- every `?`;
- anything in the rule you found ambiguous, with the entries it affected.

Your report is a claim that will be spot-checked against the source.
