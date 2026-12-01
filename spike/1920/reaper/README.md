# The reaper flake (`cli_backlog_tier1::a_verify_that_stops_early_leaves_no_lane_gate_and_no_late_file`), reproduced

2026-11-30, host (Furnace), `main` 4463cf3c merged, the test binary built on the host.

## Reproduction

| Condition | Runs | Failures |
|---|---|---|
| the one test alone, 25 % CPU quota | 40 | 0 |
| the one test alone, pinned to two cores with four CPU hogs | 60 | 0 |
| the whole binary (14 tests, 4 threads), four cores, four hogs | 20 + 40 + 57 | 1 + 3 + 1 |

It fails only when other tests of the same binary run beside it, as on CI's `gates` (#444, run 46392977980 attempt 1) and in `4416`'s Furnace gate.

## Cause: the test matches another test's process, by a string prefix

- `processes_of` keeps a process when its command line *contains* the test's toolbox path, its scratch path or its marker (`cmd.contains(p)`).
- The toolbox is `Scratch::new("1607-tb-{next()}")`, numbered by a counter shared across the binary's tests. So this test's `/tmp/aet-test-<pid>-1607-tb-3` is a prefix of a concurrent test's `/tmp/aet-test-<pid>-1607-tb-39`.
- Run e57 (`repro-e57.log`, a local-only diagnostic, reverted): `matched tb=true scratch=false marker=false; own tb …-1607-tb-3`; the process is the reaper of another test's `check drc` (its parent is the test binary, not `verify`), with `--ro /tmp/aet-test-<pid>-1607-tb-39`.
- CI's failure (`ci-46392977980-a1-panic.txt`) has the same shape: a reaper carrying `--ro …-1607-tb-31`, which another test's toolbox `tb-3` prefixes.
- `verify`'s `stop_lanes` was clean in every traced failure (`stop_lanes-trace-1444027.txt`, a local-only trace, reverted): its last sweep and a sweep after the lanes joined both found nothing.

So no product race was shown, and `verify.rs` needs no change. The fix is the test's matcher: a path matches an argument only as itself or as a directory prefix ending in `/`, never as a string prefix. The test then stays exactly as strict about its own processes and stops seeing other tests'.
