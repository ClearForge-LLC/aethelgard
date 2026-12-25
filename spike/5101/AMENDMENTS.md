# AET-WO-5101 amendments

Each amendment says what it changes and why. None changes `spike/1219/` or `spike/5100/`.

## A1 · `spike/5101/reader.py`: a parsing-only copy of `spike/1219/reader.py`

**Ruled:** by the architect, 2026-12-25T00:45Z (Q1 (a)).

**Why:** `1219`'s reader, run unchanged at the base `675a8163`, exits 1 with "versions.rs: a row not built by row(): read it by hand" (`FEEDBACK` F1). A scratch patch for that row then exposed the rest. With every addition below in place and the six citations of A2 added, the copy runs at the base with no failure. It walks 51 committed current specifications, and every data key is a source key.

**What it may and may not do:**
- **May:** add parsing only.
- **May not:** change a class rule or what counts as a unit.
- **At `8225ebd1`, none of the additions fires,** since no literal row, `NEW_ENUMS` file or `NEW_TABLE_ROOTS` data file exists there.

**Regression proof:**
- **The run:** `bash spike/5101/regress.sh <checkout of 8225ebd1> <scratch>` builds the dump at the checkout, as `run.sh` does, with `dump.rs` (byte-identical to `1219`'s). It then runs the copy at `8225ebd1`, so anyone can rerun it without a file from `1219`'s session (the architect's fix 3, 2026-12-25T02:20Z).
- **Its first form** used `1219`'s own dump, `~/.cache/aet-1219/dump.jsonl` (sha256 `c50da70c…`), with that dump's worktree prefix `/home/forge/aethelgard-1219` rewritten in a scratch copy. The independent review rebuilt the dump fresh at `8225ebd1` and got the same inventory sha. The script now does the same: one build, 16.7 s wall.
- **The result:** `out/inventory.json` is byte-identical to `spike/1219/out/inventory.json` (sha256 `0c2236e6…`). That holds with `1219`'s `citations.tsv` and with `5101`'s.
- **A baseline first:** `1219`'s unchanged reader reproduces the same file the same way, so the proof compares like with like.

**One mutation, on the one guard the copy adds:** an extra `dropped: &[]` field in v30's literal, in a scratch copy of `src/`. The copy then exits with "a literal row with fields [...]: read it by hand". The mutant is killed.

### The diff, hunk by hunk, with each hunk's reason

1. **`@@ -690` and `@@ -701`: `NEW_ENUMS`.** These are refusal enums added since `8225ebd1`, each read only where its file exists:
   - `offboard.rs` `OffboardKind` (`fn name`): v28's `ConnectorPinNotFt`, `MotorPinResetPull` and others, and v29's `MotorPull*`;
   - `radio.rs` `Kind` (`fn name`): v31's `Radio*` set;
   - `kernel_clock.rs` `KernelClockRefusal` (`fn kind`).

   **Why:** without them, 26 `versions.rs` rule names are "not a refusal kind read here". `OffboardRefusal::kind` delegates to `OffboardKind::name`, so the kind enum is the one read. Afterwards, the reader's own check on literal arms it does not read as refusals finds 7, as at `8225ebd1`: no new unread kind.
2. **`@@ -792`: `versions.rs` literal rows.** A `VersionChange { … }` row is read field by field.
   - **The fields:** its set must be exactly `version`, `work_order`, `requires`, `optional`, `replaced`, `removed`, `rules`; else the run stops, as before.
   - **`removed`:** kept as the row's own key. Nothing else reads it.
   - **Order:** rows are returned in source order. `row()` rows and literal rows are sorted by their offset, so `rows[-1]` is still the last version.
   - **One line moved:** the `lit` helper moved out of the loop, unchanged.
   - **Why:** v30 (`AET-WO-4300k`, `versions.rs:303`) is the one literal row.
3. **`@@ -881` and `@@ -926`: `NEW_TABLE_ROOTS`.** `radio-parts.json` is walked from its root, `RadioTable` (`radio.rs:328` parses the whole table as one value). The root is added only where the data file exists.
   - **Why:** 17 deserialize types no walk reached. All 17 are reached through this one root:
     - the 13 in `radio.rs`;
     - `ThermalRule` and `ThermalSources`, through `RadioPart.thermal_vias`;
     - `Lifecycle`, through `radio::Status.status`.

     None needed a root of its own.

```diff
--- spike/1219/reader.py
+++ spike/5101/reader.py
@@ -690,6 +690,13 @@
 # ------------------------------------------------------------- refusals --
 
 
+NEW_ENUMS = {
+    "offboard.rs": "OffboardKind",
+    "radio.rs": "Kind",
+    "kernel_clock.rs": "KernelClockRefusal",
+}
+
+
 def refusal_kinds(src_dir):
     """Every refusal-kind string: the `=> "Name"` arms of each refusal enum's
     `fn kind` or `fn name`, checked against that enum's variants."""
@@ -701,6 +708,11 @@
         "power.rs": "Refusal",
         "solve.rs": "SolveError",
     }
+    # AET-WO-5101: refusal enums added since 8225ebd1, each read where its
+    # file exists (none does at 8225ebd1).
+    for fname, ename in NEW_ENUMS.items():
+        if (src_dir / fname).exists():
+            enums[fname] = ename
     out, problems = [], []
     for fname, ename in enums.items():
         text = (src_dir / fname).read_text()
@@ -792,16 +804,28 @@
     start = text.index("pub const CHANGES")
     body = text[text.index("[", text.index("=", start)) : text.index("];", start)]
     rows = []
+    lit = lambda a: re.findall(r'"([^"]+)"', a)
     for m in re.finditer(r"\brow\(", body):
         o = m.end() - 1
         args = split_top(body[o + 1 : match_close(body, o, "(", ")")])
         n = int(args[0].strip().replace("_", ""))
-        lit = lambda a: re.findall(r'"([^"]+)"', a)
         repl = [(x, y) for x, y in re.findall(r'path:\s*"([^"]+)",\s*by:\s*"([^"]+)"', args[4])]
-        rows.append({"version": n, "wo": lit(args[1])[0], "requires": lit(args[2]), "optional": lit(args[3]), "replaced": repl, "rules": lit(args[5])})
+        rows.append((m.start(), {"version": n, "wo": lit(args[1])[0], "requires": lit(args[2]), "optional": lit(args[3]), "replaced": repl, "rules": lit(args[5])}))
+    # AET-WO-5101: a row written as a `VersionChange { .. }` literal (v30,
+    # versions.rs:303), read field by field; `removed` is its own field.
     for m in re.finditer(r"VersionChange\s*\{", body):
-        raise SystemExit("versions.rs: a row not built by row(): read it by hand")
-    return rows
+        o = m.end() - 1
+        f = {}
+        for part in split_top(body[o + 1 : match_close(body, o, "{", "}")]):
+            if part.strip():
+                k, v = part.split(":", 1)
+                f[k.strip()] = v.strip()
+        known = {"version", "work_order", "requires", "optional", "replaced", "removed", "rules"}
+        if set(f) != known:
+            raise SystemExit("versions.rs: a literal row with fields %s, not %s: read it by hand" % (sorted(f), sorted(known)))
+        repl = [(x, y) for x, y in re.findall(r'path:\s*"([^"]+)",\s*by:\s*"([^"]+)"', f["replaced"])]
+        rows.append((m.start(), {"version": int(f["version"].replace("_", "")), "wo": lit(f["work_order"])[0], "requires": lit(f["requires"]), "optional": lit(f["optional"]), "replaced": repl, "rules": lit(f["rules"]), "removed": lit(f["removed"])}))
+    return [r for _, r in sorted(rows, key=lambda x: x[0])]
 
 
 def version_of_path(path, rows):
@@ -881,6 +905,14 @@
      [("RawTable", "speeds.rs", None)]),
 ]
 
+# AET-WO-5101: held tables added since 8225ebd1, each walked where its data
+# file exists (none does at 8225ebd1). radio.rs:328 parses the whole table as
+# RadioTable.
+NEW_TABLE_ROOTS = [
+    ("H:radio-parts.json", "crates/aethelgard-ir/data/radio-parts.json",
+     [("RadioTable", "radio.rs", None)]),
+]
+
 # A file key serde reads but never writes back, by design: McuWire's
 # version-19 `hse_hz`, read as `"hse": null` at 0 (lib.rs:1034-1040).
 READ_ONLY_PATHS = {"mcu.hse_hz"}
@@ -926,6 +958,7 @@
     out.mkdir(exist_ok=True)
     crate = Crate(src)
     fail = []
+    TABLE_ROOTS.extend(r for r in NEW_TABLE_ROOTS if (repo / r[1]).exists())
 
     # K: from Specification.
     spec_item = crate.get("Specification", "lib.rs")
```

## A2 · `spike/5101/citations.tsv`: nine resolved rows

**Ruled:** by the architect, 2026-12-25T00:45Z (Q2: yes). These are citations, not classed rows, so they don't count toward the 600-row spend line.

**What they are:** nine citations added since `1219`, each resolved from a held document whose sha256 was checked on disk. They follow `1219`'s format and method. Six are page-less row citations in the held data files, listed first. Three are page citations for new source items that the join requires (RULES §3), listed last. Q2 covers all nine (the architect, 2026-12-25T02:20Z).
- **Four from `power-parts.json`:** the 16 MHz HSE oscillator rows of `ardupilot.oscillators[1]`.
  - one `AP_STM32H7_MCUCONF` row;
  - three `CHIBIOS_HAL_LLD_TYPE1` rows: SPI1-3, SPI4-5 and SPI6.

  They are resolved to RM0433 Rev 9:
  - pp. 398–399: `RCC_PLLCKSELR` PLLSRC `10`, `hse_ck`;
  - p. 337: HSE 4 to 48 MHz;
  - p. 413: `SPI123SEL` and `SPI45SEL`;
  - p. 418: `SPI6SEL`.

  `1219`'s HSI rows were resolved the same way, so these are their HSE twins.
- **One from `power-parts.json`:** `DIODES_DS37198`, "every page's text layer carries ADVANCE INFORMATION". It is resolved to pp. 1–6. The held text layer, split at each page's "N of 6" footer, carries the phrase on all six pages.
- **One from `radio-parts.json`:** the `ESPRESSIF-PRODUCTS` lifecycle row. The held JSON capture is one file (p. 1 of 1), with the row at `results[68]`; mpn `ESP32-C3-WROOM-02-N4`, status "Mass Production", checked in Python.

- **Three from `ardupilot_clock.rs`, the new source items classed D:**
  - `H:ardupilot_clock:HSI_HZ`: RM0433 Rev 9 p. 341 (the HSI predivider gives 8, 16, 32 or 64 MHz by HSIDIV), with the held `stm32h7_mcuconf.h` line 104 (`STM32_HSIDIV_DIV1`);
  - `H:ardupilot_clock:D1CPRE`: p. 394 (`RCC_D1CFGR` `D1CPRE[3:0]`, the D1 domain core prescaler), with the header's line 289 (`STM32_D1CPRE_DIV1`);
  - `H:ardupilot_clock:D1HPRE`: p. 394 (`RCC_D1CFGR` `HPRE[3:0]`), with the header's line 290 (`STM32_D1HPRE_DIV2`).

  The pages were found with `spike/1219/pagefind.py` in the held text (`~/.cache/aet-1211/ds/rm0433-rev9.txt`, sha256 `672a9433…`), and each was read on its page. The header is held at `~/.cache/aet-4400h/src/ap/libraries/AP_HAL_ChibiOS/hwdef/common/stm32h7_mcuconf.h`. Its sha256, `67f48e5f…`, is the one `ardupilot-h7-clock.tsv` names.

**A correction:** my 00:07Z post and stop commit `e0a24fb9` said 67. That was wrong. The probe ran with no `citations.tsv` beside its output, so it re-listed the 61 that `1219` had already resolved.

## A3 · `spike/5101/run.sh`: its scratch line and header comment differ from `1219`'s

The scratch path is `~/.cache/aet-5101`, and lines 2–3 of the header comment name AET-WO-5101 and that path (the architect's fix 5, 2026-12-25T02:20Z). The output, `$here/out`, is already `spike/5101/out`. The reader, `$here/reader.py`, is now the A1 copy. The architect's ruling supersedes the WO's "`$here/../1219/reader.py`".

## A4 · "Changed" reads the value set, not its bookkeeping

**Why:** the WO defines a changed entry by its `json`, `variants` or `rust_type`, and says a moved `at` line is neither. Each variant in the inventory also carries its own `at` and a `used` list, which names every committed specification that uses it. Both move without any change to the value set. Between `1219` and the base, the committed current specifications grew from 34 to 51, so a whole-object comparison flags 32 entries. Only four of them have a different value set, name or type.

**The rule:** `delta.py` compares each variant's JSON name and Rust name, and ignores its `at` and `used`. The four changed entries are listed in `NEW.md` §2. A literal reading would have re-classed 28 more entries for a moved line or a new fixture.

## A5 · Step 3 reads non-test code, and tallies test modules

**Why:** `spike/5100/CLASSES.md` §1 says test code (`#[cfg(test)]` modules, `tests/`, `fixtures/`) is "tallied, not classed", and step 3 classes by `CLASSES.md`, unchanged. The ruling of 2026-12-25T00:45Z quoted the five files' full length, 24,765 lines. Of those, 6,929 are `#[cfg(test)]` modules.

**What was read:** the readers read 17,836 lines of non-test code, item by item. These are the files, with the test lines that were tallied, not classed:

| File | Non-test lines read | Test lines tallied |
|---|---|---|
| `svd-hal/src/board.rs` | 1–9,070 | 9,071–10,818 (1,748) |
| `cli/src/renode.rs` | 1–4,768 | 4,769–9,317 (4,549) |
| `ir/src/solve.rs` | 1–2,856 | 2,857–3,327 (471) |
| `ir/src/board.rs` | all 836 | none |
| `eda/src/board.rs` | 1–306 | 307–467 (161) |

`items.py` lists every item with its span, 541 non-test items in all, and every reader returned one row per item with an evidence line (`lens1/read-r*.tsv`).

## A6 · Lens 2's input is salted and opaque; agreement is on class

- **The input:** lens 2 is given every row lens 1 classed S or flagged `?` (IR units), or found as a place (step 3), plus 5100's 55 single-lens rows, all under opaque ids (`Q001`…). These are mixed with a seeded sample (seed 5101) of rows lens 1 left neutral: 30 IR rows classed N, V or D, and 20 items read as neutral. Shown only the rows lens 1 had flagged, lens 2 could tell what lens 1 thought; the salt prevents that, and it also measures lens 1's misses. The key is `lens2/places-key.tsv`.
- **Agreement:** two lenses agree when their **class** matches. A `?` either lens raised is kept on the final row, with lens 2's doubt text if it gave one. Disagreements on class are ruled in `overrides.tsv`.
- **A ruled-up row's seam:** a 5100 row that lens 2 classed N (seam `text`), and that a ruling made S or A, takes 5100's seam. This applies to one row, `L2R-12`.

## A7 · Two rulings by precedent, not by a lens

- **`H:radio:TABLE`** (lens 1 D) and **`H:ardupilot_clock:TABLE_TSV`** (lens 1 S `?`, lens 2 V) are both `include_str!` of a held file. `1219` classed `PARTS_JSON`, `POWER_PARTS_JSON` and `OUTPUT_SPEEDS_JSON` V, as plumbing, so both are V; the tables themselves are classed by their columns.
- **`RawArduPilotOscillator.spi_kernel_hz`:** lens 1 put it at S and lens 2 at N. It replaced `RawMcuArduPilot.spi_kernel_hz`, which `1219` classed N by its amendment 3, so it is N.

No amendment here changes one of `1219`'s committed classes, or a class rule.

## A8 · One id, two source items

**Why:** the reader names a source item by its module and its name. A `const` declared inside a function therefore takes the same id as a `const` of the same name in another function of that module. At the base, two ids each name two source items:
- `H:solve:RANGES`: `h1_words`'s range table at `solve.rs:1053`, which is `1219`'s, unchanged, D; and `hsi_switch_words`'s at `solve.rs:1141`, new, with a PLL1RGE code column;
- `H:supervisor:RULE`: two work-order citation strings, at `supervisor.rs:939` and `:1306`. Both are new.

`1219`'s inventory had no shared id. Matching entries by id alone therefore read `RANGES` as one changed entry and `RULE` as one new one. The first version of `NEW.md` made the same mistake, reporting 420 new and 4 changed, and a D→S move. The ruling of 2026-12-25T00:45Z limits the reader copy to three named hunks, so the reader's ids are not changed here.

**The rule:**
- **Matching:** `delta.py` matches the entries within one id by signature. An entry equal to one of `1219`'s is that entry; the rest are new. That gives 422 new and 3 changed, and the shared ids are listed in `out/delta.json` under `shared_ids`.
- **The class row:** `classes.tsv` holds one row per id, and the join gives it to every entry of the id. Where `1219` classed the id, its committed class stays. The new entry's own class goes in `out/shared-ids.tsv`, and `RESULTS.md` §1 corrects the count by hand: one H unit that `COUNT.md` counts D is S.
- **The second `RULE`:** lens 1 saw one of the two `RULE` entries, and classed it V (a citation string, plumbing). The other has the same shape, so the id's V covers both.

Giving each such entry its own id is a reader change; it is `FEEDBACK` F6's recommendation.

## A9 · The leaf check, for places found by reading

`assemble.py` checks each new place by `5100`'s leaf rule (`spike/5100/count.awk`):
- it does not duplicate a `5100` leaf, nor sit inside a `5100` `fn`;
- it contains no `5100` leaf;
- it does not nest in another new place.

`renode.rs` changed after `5100`'s base, so its `5100` rows are moved to their item's span at the base by kind and name. One cannot be moved: P139 `commands`, a name two functions share (L109–118 and L1150–1192). Neither of those spans holds a new place. The other four files are unchanged since `5100`'s base, and their rows are used as they are.

## A10 · The clock table's PLL divider columns are S; the table stays D

**Ruled:** by the architect, 2026-12-25T02:20Z (Q2), replacing my ruling of N.

**The reason, the architect's:**
- **The columns are S.** From ST's side alone (RULES rule 2), a divider column's valid value set is ST's: DIVN's range, and DIVP's even-only values.
- **The table is D.** Its rows are data, which is rule 1, unchanged.

**The rule as applied:**
- **The columns:** `overrides.tsv` puts the six columns (`pll1_divm`, `pll1_divn`, `pll1_divp`, `pll2_divm`, `pll2_divn`, `pll2_divq`) at S.
- **The table:** an `overrides.tsv` row puts it at D. RULES §3's mechanical step (a table with an S column is S) gives way to this ruling for this table, and `assemble.py` takes a table-level override where one exists.
- **The counts:** the clock table is tallied apart, not as a reader unit. So the IR counts in `COUNT.md` and `RESULTS.md` §1 do not move: the table's columns go from 2 V / 6 N to 2 V / 6 S, and the table stays D.
