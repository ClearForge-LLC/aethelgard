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
- **The run:** `bash spike/5101/regress.sh <checkout of 8225ebd1> <scratch>` runs the copy at `8225ebd1` with `1219`'s own dump, `~/.cache/aet-1219/dump.jsonl` (sha256 `c50da70c…`).
- **The path rewrite:** the dump records `1219`'s worktree path, `/home/forge/aethelgard-1219`, which is gone. In a scratch copy of the dump, the script rewrites only that prefix.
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

## A2 · `spike/5101/citations.tsv`: six resolved rows

**Ruled:** by the architect, 2026-12-25T00:45Z (Q2: yes). These are citations, not classed rows, so they don't count toward the 600-row spend line.

**What they are:** six page-less row citations added since `1219`, each resolved from a held document whose sha256 was checked on disk. They follow `1219`'s format and method.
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

**A correction:** my 00:07Z post and stop commit `e0a24fb9` said 67. That was wrong. The probe ran with no `citations.tsv` beside its output, so it re-listed the 61 that `1219` had already resolved.

## A3 · `spike/5101/run.sh`: one line differs from `1219`'s

The scratch path is `~/.cache/aet-5101`. The output, `$here/out`, is already `spike/5101/out`. The reader, `$here/reader.py`, is now the A1 copy. The architect's ruling supersedes the WO's "`$here/../1219/reader.py`".
