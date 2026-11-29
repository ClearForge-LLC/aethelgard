# AET-WO-4414 (2): the hash list, before and after

**Verdict: identical.** Every file `emit` writes for every `examples/*.json`, its stdout, its stderr and its exit code are the same before and after. So is every router's (rung, work, rip-ups), on every board.

- **Before:** `main` `c7b975bd`, built clean from `git archive` (`bin-before-plain`).
- **After:** this branch's crate code at `9d143b42`, R1 then R2 (`bin-r2-plain`). No crate file changes after it.
- **Counts:** the same two commits with `tools/apply-counts.py`. Each `Router` logs its rung, its work and its rip-ups when it is dropped, so a rung refused at the work bound is counted too.
- **Inputs:** each emit runs from the worktree on the committed `examples/` (`tools/hashlist.sh`).
- **stdout:** the run's output directory is written as `<OUT>` before hashing, because `emit` prints the paths it wrote.
- **Check it again:** `AET4414_HL=spike/4414/hashes python3 spike/4414/tools/compare.py before after before after` exits 0. `before r1 before r1` checks R1 alone, which was also identical.
- **The two refused examples are covered by their refusals:**
  - `invalid-zero-domain` is refused by validation (exit 2);
  - `sentinel-02-bench-hse8` is refused with `DrawsNoBoard`, as a twin stand-in (exit 2).

  Their stdout and stderr are in the list.
- **`fab/` packages:**
  - **`sentinel-01-bench`** is `examples/sentinel-01.json`'s package. Its emitted `.kicad_pcb`, `.kicad_sch` and `.bom.csv` are identical below, which is what the package is derived from.
    - Its byte-for-byte proof is CI's `bench-package` job (`verify --against-fab fab/sentinel-01-bench/package`) on this PR.
    - Furnace cannot run that proof: `MANIFEST.json` binds the verdict's sandbox, so a run under another uid differs in `MANIFEST.json` alone (`FAB-NOTES.md`).
    - `ORDERED.sha256` holds 10 of 10 (checked at the head; no package file is touched).
  - **`fab/sentinel-03/`** holds only `BENCH.md`. Its package was withdrawn by `4413` D6. `bench-package-s03` asserts its two refusals on this PR, and Sentinel-03's emit is identical below.

| board | file | exit | before sha256 | after sha256 | same |
|---|---|---|---|---|---|
| invalid-zero-domain | stderr | 2 | `e3b0c44298fc1c14` | `e3b0c44298fc1c14` | yes |
| invalid-zero-domain | stdout | 2 | `091a3916fc772248` | `091a3916fc772248` | yes |
| sentinel-01 | sentinel-01-bench.bom.csv | 0 | `a0ff99dd7d61429f` | `a0ff99dd7d61429f` | yes |
| sentinel-01 | sentinel-01-bench.kicad_pcb | 0 | `465568c92d368655` | `465568c92d368655` | yes |
| sentinel-01 | sentinel-01-bench.kicad_sch | 0 | `d18ffb8232fb8d5d` | `d18ffb8232fb8d5d` | yes |
| sentinel-01 | stderr | 0 | `e3b0c44298fc1c14` | `e3b0c44298fc1c14` | yes |
| sentinel-01 | stdout | 0 | `66a08f963edfa596` | `66a08f963edfa596` | yes |
| sentinel-01-ext-bmp581 | sentinel-01-ext-bmp581.bom.csv | 0 | `d8b4ea6e8a24cdb9` | `d8b4ea6e8a24cdb9` | yes |
| sentinel-01-ext-bmp581 | sentinel-01-ext-bmp581.kicad_pcb | 0 | `a03f95dca8fdba95` | `a03f95dca8fdba95` | yes |
| sentinel-01-ext-bmp581 | sentinel-01-ext-bmp581.kicad_sch | 0 | `9bef375eb6fbeb63` | `9bef375eb6fbeb63` | yes |
| sentinel-01-ext-bmp581 | stderr | 0 | `e3b0c44298fc1c14` | `e3b0c44298fc1c14` | yes |
| sentinel-01-ext-bmp581 | stdout | 0 | `d20d0d44a34ef485` | `d20d0d44a34ef485` | yes |
| sentinel-01-minimal | sentinel-01.bom.csv | 0 | `6dfa951e4cb9a614` | `6dfa951e4cb9a614` | yes |
| sentinel-01-minimal | sentinel-01.kicad_pcb | 0 | `ee75d595e3ac623b` | `ee75d595e3ac623b` | yes |
| sentinel-01-minimal | sentinel-01.kicad_sch | 0 | `21c3275f87bf69d0` | `21c3275f87bf69d0` | yes |
| sentinel-01-minimal | stderr | 0 | `e3b0c44298fc1c14` | `e3b0c44298fc1c14` | yes |
| sentinel-01-minimal | stdout | 0 | `f7550d69e4f14bfb` | `f7550d69e4f14bfb` | yes |
| sentinel-02-bench | sentinel-02-bench.bom.csv | 0 | `0f3caa7bc70cfe6a` | `0f3caa7bc70cfe6a` | yes |
| sentinel-02-bench | sentinel-02-bench.kicad_pcb | 0 | `dad487564d67ec4b` | `dad487564d67ec4b` | yes |
| sentinel-02-bench | sentinel-02-bench.kicad_sch | 0 | `fca3deda3445360a` | `fca3deda3445360a` | yes |
| sentinel-02-bench | stderr | 0 | `e3b0c44298fc1c14` | `e3b0c44298fc1c14` | yes |
| sentinel-02-bench | stdout | 0 | `2c27b60564148bfc` | `2c27b60564148bfc` | yes |
| sentinel-02-bench-hse8 | stderr | 2 | `e3b0c44298fc1c14` | `e3b0c44298fc1c14` | yes |
| sentinel-02-bench-hse8 | stdout | 2 | `98451c44db4e173b` | `98451c44db4e173b` | yes |
| sentinel-03 | sentinel-03.bom.csv | 0 | `36eead8a09b0386a` | `36eead8a09b0386a` | yes |
| sentinel-03 | sentinel-03.kicad_pcb | 0 | `cfd948e50fd97e3d` | `cfd948e50fd97e3d` | yes |
| sentinel-03 | sentinel-03.kicad_sch | 0 | `c41c5ccf24ed6ee7` | `c41c5ccf24ed6ee7` | yes |
| sentinel-03 | stderr | 0 | `e3b0c44298fc1c14` | `e3b0c44298fc1c14` | yes |
| sentinel-03 | stdout | 0 | `e3f00db9a35a2be7` | `e3f00db9a35a2be7` | yes |

| board | routers | work, sum | rip-ups, sum | every (rung, work, rip-ups) the same |
|---|---|---|---|---|
| invalid-zero-domain | 0 | 0 | 0 | yes |
| sentinel-01 | 1 | 14,244,792 | 40 | yes |
| sentinel-01-ext-bmp581 | 1 | 20,710,479 | 46 | yes |
| sentinel-01-minimal | 1 | 8,102,490 | 18 | yes |
| sentinel-02-bench | 1 | 4,708,922 | 8 | yes |
| sentinel-02-bench-hse8 | 0 | 0 | 0 | yes |
| sentinel-03 | 16 | 2,869,178,912 | 3,543 | yes |

VERDICT: identical
