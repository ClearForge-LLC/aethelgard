# AET-WO-1920: CI test cost, last three `ci.yml` runs on main that ran the tools shards

Runs (all `success`, all 2026-11-30, all with the 20 `tools-shard` jobs run; `gh run list` order newest first):

- `46439125591` head `e4b32485` (commit #446 touches only README.md, RELEASE-0.3.0.md and docs/**, yet `route` ran the shards and gates; its code is identical to 22dd6072, so these two runs are the same tree)
- `46439109392` head `22dd6072`
- `46417873412` head `fa63cd95`

Not used: 46344474694 (fda99bce) failed; 46356973827 and 46335844748 were cancelled. Older green runs (46417873412 is the third; before it 46410910289 799dcf55) are also code runs.

## Non-shard jobs (seconds)

| job | 46417873412 (fa63cd95) | 46439109392 (22dd6072) | 46439125591 (e4b32485) |
|---|---|---|---|
| tools-build | 535 | 474 | 619 |
| gates | 3676 (cargo test step 3392s) | 3078 (cargo test step 2846s) | 3846 (cargo test step 3555s) |
| bench-package | 405 | 378 | 384 |
| bench-package-s03-bound | 2485 | 2551 | 2419 |
| bench-package-s03 | 1983 | 2706 | 2680 |

gates prints no CPU model in its log (only tools-shard prints one, in the step `the runner's CPU, disk and memory...`).

## Shard durations (job start to end, s; run step = `cargo test inside the image` step; setup = job start to that step's start)

| shard | planned | 3412 total / run / setup / CPU | 9392 total / run / setup / CPU | 5591 total / run / setup / CPU |
|---|---|---|---|---|
| 0 | 234 tests planned 838 s | 924 / 613 / 306 / 9V45 | 1370 / 1008 / 357 / 8573C **>20m** | 952 / 686 / 262 / 9V45 |
| 1 | 4 tests planned 1715 s | 978 / 831 / 143 / 8370C | 1024 / 864 / 156 / 7763 | 920 / 691 / 224 / 9V45 |
| 2 | 11 tests planned 1193 s | 1898 / 1696 / 198 / 9V74 **>20m** | 1380 / 1124 / 251 / 9V45 **>20m** | 2102 / 1861 / 237 / 9V74 **>20m** |
| 3 | 2 tests planned 931 s | 939 / 718 / 216 / 7763 | 821 / 585 / 231 / 9V45 | 739 / 528 / 206 / 9V45 |
| 4 | 214 tests planned 838 s | 733 / 345 / 382 / 9V74 | 599 / 436 / 159 / 7763 | 669 / 460 / 205 / 9V74 |
| 5 | 209 tests planned 838 s | 1324 / 992 / 327 / 9V45 **>20m** | 1214 / 957 / 253 / 9V45 **>20m** | 1727 / 1580 / 143 / 7763 **>20m** |
| 6 | 225 tests planned 838 s | 2346 / 2195 / 147 / 7763 **>20m** | 1624 / 1388 / 232 / 9V45 **>20m** | 2236 / 1950 / 281 / 9V74 **>20m** |
| 7 | 214 tests planned 838 s | 1400 / 1111 / 285 / 9V45 **>20m** | 1597 / 1385 / 209 / 9V74 **>20m** | 1663 / 1435 / 224 / 9V74 **>20m** |
| 8 | 223 tests planned 838 s | 927 / 777 / 146 / 7763 | 1115 / 712 / 398 / 9V74 | 949 / 665 / 278 / 9V74 |
| 9 | 221 tests planned 838 s | 730 / 547 / 178 / 7763 | 781 / 527 / 250 / 8573C | 619 / 401 / 214 / 9V45 |
| 10 | 213 tests planned 838 s | 1203 / 836 / 362 / 7763 **>20m** | 1065 / 810 / 251 / 8573C | 1125 / 748 / 371 / 9V74 |
| 11 | 210 tests planned 838 s | 770 / 619 / 147 / 7763 | 726 / 455 / 265 / 9V45 | 879 / 605 / 268 / 7763 |
| 12 | 212 tests planned 838 s | 1106 / 854 / 247 / 9V45 | 1055 / 809 / 242 / 9V45 | 1651 / 1340 / 305 / 8573C **>20m** |
| 13 | 206 tests planned 838 s | 1064 / 917 / 144 / 7763 | 1106 / 917 / 184 / 7763 | 1178 / 920 / 253 / 7763 |
| 14 | 220 tests planned 838 s | 1624 / 1332 / 288 / 9V45 **>20m** | 2205 / 2008 / 192 / 9V74 **>20m** | 2037 / 1889 / 145 / 7763 **>20m** |
| 15 | 214 tests planned 838 s | 1088 / 869 / 215 / 7763 | 906 / 721 / 182 / 6975P | 1121 / 869 / 246 / 7763 |
| 16 | 212 tests planned 838 s | 985 / 650 / 331 / 9V45 | 1026 / 813 / 209 / 9V74 | 1036 / 888 / 145 / 7763 |
| 17 | 213 tests planned 838 s | 1145 / 834 / 306 / 8573C | 970 / 687 / 277 / 9V74 | 898 / 752 / 142 / 7763 |
| 18 | 215 tests planned 838 s | 1216 / 897 / 314 / 7763 **>20m** | 1106 / 948 / 154 / 7763 | 832 / 613 / 214 / 9V45 |
| 19 | 229 tests planned 838 s | 1230 / 1076 / 151 / 7763 **>20m** | 1308 / 843 / 459 / 6975P **>20m** | 1379 / 1171 / 202 / 8370C **>20m** |

## CPU variance (tools-shard `cargo test` step, mean s over all 60 shard-runs)

AMD EPYC 9V45 (17 runs) 811 s; AMD EPYC 7763 (21) 958 s; Xeon 8573C (5) 904 s; Xeon 8370C (2) 1001 s; Xeon 6975P-C (2) 782 s; AMD EPYC 9V74 (13) 1136 s. Shard assignment is not by CPU, so this mixes shard load with CPU: 9V74 hosted some of the heavy shards (2, 6, 14) in several runs (inferred from the table, not tested). The same shard ran 1.2-2x differently across runs (e.g. shard 2: 1861/1124/1696 s run step; shard 6: 1950/1388/2195 s), so ranking by one run is noisy. Planned seconds (838 s for the 17 even shards, 1715/1193/931 for shards 1, 2, 3) are the plan's estimate, not measured.


## Binaries

Ranked by worst run (seconds; a binary run in several shards is summed per run, so shards are machine-seconds). Top 40 each; the full data is in binaries.tsv.

### Tools shards (summed per run if split across shards)

Runs (columns): 46417873412, 46439109392, 46439125591. Sum of all binaries per run: 18634 s, 17924 s, 19974 s

| # | binary | worst s | mean s | per run s | tests | max in one shard (worst run) | shard(s) |
|---|---|---|---|---|---|---|---|
| 1 | `aethelgard-cli::tests/board_tier2.rs` | 2448.3 | 2344.0 | 2165.7 / 2417.9 / 2448.3 | 30 | 1102.0 | 0,11,12,13,15,16,17,18,4,5,7,8,9 |
| 2 | `aethelgard-cli::tests/twin_tier2.rs` | 1877.4 | 1690.2 | 1638.1 / 1555.1 / 1877.4 | 96 | 761.3 | 0,10,11,12,13,14,15,16,17,18,19,4,5,6,7,8,9 |
| 3 | `aethelgard-cli::tests/supply_tier1.rs` | 1856.2 | 1556.0 | 1691.5 / 1120.2 / 1856.2 | 11 | 1856.2 | 2 |
| 4 | `aethelgard-cli::tests/outline_tier1.rs` | 1752.8 | 1468.0 | 1752.8 / 1086.1 / 1565.2 | 13 | 1752.8 | 6 |
| 5 | `aethelgard-cli::tests/via_ring_tier1.rs` | 1559.1 | 1349.2 | 1036.8 / 1559.1 / 1451.7 | 7 | 1559.1 | 14 |
| 6 | `aethelgard-cli::tests/readiness_tier1.rs` | 1281.2 | 1237.5 | 1228.7 / 1202.6 / 1281.2 | 19 | 297.8 | 0,10,12,13,14,15,16,18,4,5,6,9 |
| 7 | `aethelgard-cli::tests/pour_ladder_tier1.rs` | 1124.2 | 834.2 | 707.9 / 670.4 / 1124.2 | 3 | 1124.2 | 5 |
| 8 | `aethelgard-cli::tests/against_fab_tier2.rs` | 860.1 | 791.5 | 827.2 / 860.1 / 687.2 | 4 | 860.1 | 1 |
| 9 | `aethelgard-cli::tests/four_layer_fab_tier2.rs` | 714.9 | 607.1 | 714.9 / 581.6 / 524.9 | 2 | 714.9 | 3 |
| 10 | `aethelgard-cli::tests/verify_2k2_tier2.rs` | 656.2 | 616.4 | 656.2 / 632.6 / 560.4 | 2 | 346.1 | 13,9 |
| 11 | `aethelgard-cli::tests/fanout_tier1.rs` | 630.2 | 578.3 | 568.4 / 536.3 / 630.2 | 2 | 447.1 | 14,15 |
| 12 | `aethelgard-cli::tests/attribute_seeded.rs` | 546.2 | 508.1 | 546.2 / 511.3 / 466.9 | 11 | 546.2 | 8 |
| 13 | `aethelgard-cli::tests/supply_four_layer_tier1.rs` | 471.7 | 368.0 | 471.7 / 302.6 / 329.8 | 3 | 471.7 | 17 |
| 14 | `aethelgard-cli::tests/campaign_tier2.rs` | 431.3 | 333.9 | 267.1 / 431.3 / 303.5 | 12 | 431.3 | 0 |
| 15 | `aethelgard-cli::tests/boot_tier1.rs` | 409.4 | 408.5 | 409.4 / 408.5 / 407.6 | 95 | 185.9 | 0,10,11,12,13,14,15,16,17,18,19,4,5,6,7,8,9 |
| 16 | `aethelgard-cli::tests/neck_tier1.rs` | 371.1 | 323.7 | 335.8 / 264.1 / 371.1 | 3 | 368.6 | 15,19,4 |
| 17 | `aethelgard-cli::tests/escape_tier1.rs` | 342.9 | 333.0 | 332.7 / 323.5 / 342.9 | 8 | 131.3 | 0,13,14,15,19,4,7 |
| 18 | `aethelgard-cli::tests/power_board_tier1.rs` | 340.5 | 297.6 | 305.9 / 246.3 / 340.5 | 16 | 340.5 | 19 |
| 19 | `aethelgard-cli::tests/emit_tier1.rs` | 334.0 | 292.4 | 303.5 / 239.8 / 334.0 | 20 | 320.3 | 0,10,11,12,13,14,16,18,19,4,6,8 |
| 20 | `aethelgard-cli::tests/hot_plug_tier1.rs` | 314.7 | 257.6 | 190.7 / 267.3 / 314.7 | 9 | 314.0 | 10,11,12,13,16,5,8 |
| 21 | `aethelgard-cli::tests/pin_device_refusals.rs` | 297.5 | 210.9 | 171.0 / 164.2 / 297.5 | 5 | 297.3 | 12,16,6,8 |
| 22 | `aethelgard-cli::tests/with_tools.rs` | 297.0 | 266.5 | 275.6 / 297.0 / 226.8 | 33 | 220.4 | 0,10,11,12,13,14,16,18,19,5,6,7,8,9 |
| 23 | `aethelgard-cli::tests/radio_tier1.rs` | 287.8 | 210.1 | 164.4 / 287.8 / 178.1 | 10 | 287.8 | 0 |
| 24 | `unittests aethelgard_eda` | 282.5 | 250.1 | 215.9 / 282.5 / 252.1 | 248 | 114.8 | 0,10,11,12,13,14,15,16,17,18,19,4,5,6,7,8,9 |
| 25 | `aethelgard-cli::tests/verify_47k_tier2.rs` | 250.7 | 228.4 | 250.7 / 193.6 / 240.8 | 2 | 250.7 | 11 |
| 26 | `aethelgard-cli::tests/battery_sag_tier1.rs` | 244.6 | 220.7 | 181.0 / 236.5 / 244.6 | 3 | 237.4 | 0,18,7 |
| 27 | `aethelgard-cli::tests/campaign_tier1.rs` | 169.4 | 166.9 | 169.4 / 162.8 / 168.6 | 73 | 122.5 | 0,10,11,12,13,14,15,16,17,18,19,4,5,6,7,8,9 |
| 28 | `aethelgard-cli::tests/doctor_tier1.rs` | 123.9 | 123.8 | 123.8 / 123.8 / 123.9 | 17 | 121.2 | 0,10,11,13,14,15,18,4,6,7,8,9 |
| 29 | `aethelgard-cli::tests/fab_tier1.rs` | 106.3 | 98.9 | 84.6 / 105.7 / 106.3 | 20 | 31.1 | 0,12,13,14,15,16,18,4,7,8,9 |
| 30 | `aethelgard-svd-hal::tests/board_ui.rs` | 93.3 | 81.9 | 61.2 / 91.1 / 93.3 | 1 | 93.3 | 14 |
| 31 | `aethelgard-cli::tests/stackups_tier1.rs` | 82.7 | 76.9 | 69.2 / 82.7 / 78.9 | 11 | 51.3 | 0,10,12,14,5,6,7,8 |
| 32 | `aethelgard-cli::tests/adversarial_1301_tools.rs` | 69.1 | 62.9 | 60.2 / 59.4 / 69.1 | 6 | 40.1 | 0,10,12,18 |
| 33 | `aethelgard-cli::tests/models_tier2.rs` | 62.5 | 61.0 | 61.2 / 59.3 / 62.5 | 12 | 9.8 | 10,12,13,17,18,19,4,5,6,9 |
| 34 | `aethelgard-cli::tests/generate_tier1.rs` | 53.3 | 53.0 | 52.7 / 52.8 / 53.3 | 13 | 27.7 | 0,10,11,13,14,15,16,6,7,8,9 |
| 35 | `aethelgard-cli,aethelgard-eda::tests/adversarial_1301.rs` | 40.1 | 35.7 | 39.0 / 28.1 / 40.1 | 9 | 33.5 | 11,12,16,19,4,9 |
| 36 | `aethelgard-cli::tests/support_tier1.rs` | 39.6 | 37.3 | 36.9 / 35.3 / 39.6 | 28 | 12.4 | 11,12,13,14,15,16,17,18,19,4,5,6,8,9 |
| 37 | `aethelgard-cli::tests/extract_tier1.rs` | 38.2 | 37.3 | 37.6 / 36.2 / 38.2 | 15 | 16.2 | 0,10,12,13,14,15,16,18,19,5,8 |
| 38 | `aethelgard-cli::tests/solve_cli.rs` | 37.7 | 31.3 | 37.7 / 25.0 / 31.3 | 18 | 36.4 | 0,12,13,14,15,16,17,18,19,4,5,6,8,9 |
| 39 | `aethelgard-cli::tests/cli_backlog_tier1.rs` | 29.1 | 28.0 | 29.1 / 28.6 / 26.3 | 14 | 29.1 | 9 |
| 40 | `aethelgard-cli::tests/ledger_tier1.rs` | 25.2 | 23.7 | 23.9 / 22.0 / 25.2 | 19 | 18.1 | 10,11,12,13,14,15,16,17,18,4,5,6,7,8,9 |

### Gates job

Runs (columns): 46417873412, 46439109392, 46439125591. Sum of all binaries per run: 3036 s, 2563 s, 3181 s

| # | binary | worst s | mean s | per run s | tests | max in one shard (worst run) | shard(s) |
|---|---|---|---|---|---|---|---|
| 1 | `aethelgard-cli::tests/fanout_tier1.rs` | 657.1 | 572.5 | 580.7 / 479.5 / 657.1 | 2 | 657.1 | gates |
| 2 | `aethelgard-cli::tests/neck_tier1.rs` | 350.6 | 314.3 | 325.9 / 266.4 / 350.6 | 3 | 350.6 | gates |
| 3 | `aethelgard-cli::tests/radio_tier1.rs` | 295.4 | 260.8 | 268.4 / 218.7 / 295.4 | 10 | 295.4 | gates |
| 4 | `aethelgard-cli::tests/emit_tier1.rs` | 290.7 | 269.8 | 290.7 / 232.9 / 285.9 | 20 | 290.7 | gates |
| 5 | `aethelgard-cli::tests/battery_sag_tier1.rs` | 282.8 | 261.0 | 276.3 / 223.8 / 282.8 | 3 | 282.8 | gates |
| 6 | `aethelgard-cli::tests/boot_tier1.rs` | 219.4 | 215.8 | 219.4 / 210.6 / 217.4 | 95 | 219.4 | gates |
| 7 | `unittests aethelgard_eda` | 152.0 | 146.0 | 152.0 / 134.0 / 152.0 | 248 | 152.0 | gates |
| 8 | `aethelgard-cli::tests/campaign_tier1.rs` | 141.0 | 137.3 | 136.7 / 134.2 / 141.0 | 73 | 141.0 | gates |
| 9 | `aethelgard-cli::tests/doctor_tier1.rs` | 121.7 | 121.6 | 121.7 / 121.6 / 121.7 | 16 | 121.7 | gates |
| 10 | `aethelgard-svd-hal::tests/board_ui.rs` | 93.9 | 85.2 | 89.5 / 72.1 / 93.9 | 1 | 93.9 | gates |
| 11 | `aethelgard-cli::tests/fab_tier1.rs` | 72.2 | 67.1 | 71.9 / 57.2 / 72.2 | 20 | 72.2 | gates |
| 12 | `aethelgard-cli::tests/stackups_tier1.rs` | 54.9 | 50.2 | 53.9 / 41.8 / 54.9 | 11 | 54.9 | gates |
| 13 | `aethelgard-cli::tests/generate_tier1.rs` | 37.7 | 35.0 | 37.0 / 30.2 / 37.7 | 13 | 37.7 | gates |
| 14 | `aethelgard-cli::tests/solve_cli.rs` | 35.9 | 32.7 | 35.9 / 27.5 / 34.8 | 18 | 35.9 | gates |
| 15 | `aethelgard-cli,aethelgard-eda::tests/adversarial_1301.rs` | 35.6 | 32.6 | 33.8 / 28.4 / 35.6 | 9 | 35.6 | gates |
| 16 | `aethelgard-cli::tests/cli_backlog_tier1.rs` | 29.0 | 28.2 | 29.0 / 26.8 / 28.9 | 14 | 29.0 | gates |
| 17 | `aethelgard-cli::tests/support_tier1.rs` | 27.0 | 25.4 | 27.0 / 22.4 / 26.9 | 28 | 27.0 | gates |
| 18 | `aethelgard-cli::tests/attribute_seeded.rs` | 22.0 | 20.5 | 21.5 / 18.0 / 22.0 | 5 | 22.0 | gates |
| 19 | `aethelgard-cli::tests/ledger_tier1.rs` | 21.5 | 18.8 | 19.1 / 15.8 / 21.5 | 19 | 21.5 | gates |
| 20 | `aethelgard-cli::tests/extract_tier1.rs` | 21.3 | 19.4 | 21.3 / 16.4 / 20.3 | 15 | 21.3 | gates |
| 21 | `aethelgard-cli::tests/orientation_tier1.rs` | 21.3 | 19.8 | 20.8 / 17.4 / 21.3 | 4 | 21.3 | gates |
| 22 | `aethelgard-cli::tests/package_built_4310_tier1.rs` | 19.4 | 17.3 | 17.6 / 14.8 / 19.4 | 3 | 19.4 | gates |
| 23 | `aethelgard-chaos::tests/bounds.rs` | 16.8 | 15.5 | 16.7 / 13.2 / 16.8 | 11 | 16.8 | gates |
| 24 | `unittests aethelgard` | 11.8 | 10.6 | 11.7 / 8.1 / 11.8 | 288 | 11.8 | gates |
| 25 | `aethelgard-cli::tests/subgrid_tier1.rs` | 10.0 | 9.3 | 10.0 / 8.2 / 9.8 | 16 | 10.0 | gates |
| 26 | `aethelgard-eda::tests/supply_libm.rs` | 9.4 | 9.1 | 9.3 / 8.6 / 9.4 | 2 | 9.4 | gates |
| 27 | `aethelgard-cli::tests/strict_tier1.rs` | 8.5 | 8.0 | 8.5 / 7.1 / 8.4 | 4 | 8.5 | gates |
| 28 | `aethelgard-ir,aethelgard-svd-hal::tests/board.rs` | 8.1 | 7.5 | 8.1 / 6.4 / 8.0 | 28 | 8.1 | gates |
| 29 | `aethelgard-cli::tests/bench_tier1.rs` | 8.1 | 6.7 | 8.1 / 5.3 / 6.7 | 14 | 8.1 | gates |
| 30 | `aethelgard-cli::tests/routing_tier1.rs` | 7.2 | 6.7 | 7.2 / 5.8 / 7.2 | 6 | 7.2 | gates |
| 31 | `aethelgard-cli::tests/connectors_tier1.rs` | 7.1 | 6.7 | 7.1 / 6.0 / 7.0 | 6 | 7.1 | gates |
| 32 | `aethelgard-cli::tests/mcp_tier1.rs` | 6.3 | 5.9 | 5.7 / 5.7 / 6.3 | 22 | 6.3 | gates |
| 33 | `aethelgard-cli,aethelgard-eda::tests/adversarial_1300.rs` | 6.1 | 5.1 | 5.3 / 4.0 / 6.1 | 18 | 6.0 | gates |
| 34 | `aethelgard-cli::tests/ardupilot_clock_tier1.rs` | 6.0 | 5.6 | 5.9 / 4.9 / 6.0 | 4 | 6.0 | gates |
| 35 | `aethelgard-cli::tests/lifecycle_tier1.rs` | 5.5 | 5.5 | 5.5 / 5.5 / 5.5 | 7 | 5.5 | gates |
| 36 | `aethelgard-cli::tests/tools_tier1.rs` | 5.1 | 4.9 | 5.1 / 4.7 / 5.1 | 129 | 5.1 | gates |
| 37 | `aethelgard-pincheck::tests/defaults.rs` | 5.1 | 4.5 | 5.1 / 3.9 / 4.6 | 10 | 5.1 | gates |
| 38 | `unittests aethelgard_svd_hal` | 4.2 | 3.7 | 3.8 / 3.2 / 4.2 | 70 | 4.2 | gates |
| 39 | `aethelgard-cli::tests/placement_tier1.rs` | 4.1 | 3.8 | 4.1 / 3.3 / 4.1 | 6 | 4.1 | gates |
| 40 | `aethelgard-cli::tests/classes_tier1.rs` | 3.6 | 3.3 | 3.6 / 2.9 / 3.5 | 10 | 3.6 | gates |

## Anything odd

- Shards over 20 min (job total): 8, 7 and 7 of 20 per run (listed in the table; max 2346 s, shard 6, run 46417873412). Shards 2, 5, 6, 7 and 14 are over 20 min in all three runs. No shard timed out; no failure or flake in these runs (all jobs `success`).
- Shard 1 is planned 1715 s for 4 tests, shard 2 1193 s for 11, shard 3 931 s for 2 (heavy singletons): measured run steps 831-864 s, 1124-1861 s, 528-718 s.
- Setup before the test step is 142-459 s per shard (checkout, docker pull of the image, artifact download, unpack, plan, fmt, clippy), about 3-4 min on every one of 20 shards. tools-build adds 8-10 min before any shard starts. Tools pipeline wall (route start to the `tools` aggregate job's end; the whole run also waits for gates, so it is longer): 46417873412 49 min, 46439109392 46 min, 46439125591 48 min, set by tools-build (8-10 min) plus the slowest shard (up to 39 min). gates is 51-64 min and bench-package-s03 33-45 min, so gates is the longest single job in every run.
- Gates `cargo test` step 2846-3555 s, of which the binaries sum to 2563-3181 s; the rest is compile (about 6 min).
- Gates binaries are in `ci/gates.sh run`'s serial order; its sum varies 2563-3181 s between the 22dd6072 and e4b32485 runs, which are the same tree (a 24 % spread from runner CPU alone).
- A binary's "finished in" inside a tools shard is in-process wall time of that process including waiting; multiple tests run in parallel inside it, so the per-binary figure is not CPU time. Summing it across shards (as asked) double counts any wall time that overlapped nothing: they ran on different runners in parallel, so the sum is machine-seconds, not elapsed time. The "max in one shard" column is the elapsed-relevant figure.

## Parsing method and caveats

- Logs: `gh run view --job ID --log` per job, 3 x 21 jobs (20 shards + gates). Three downloads failed and five came back truncated on the first pass and were refetched; every kept shard log ends with its `shard=K expected=N passed=N` line.
- Pairing of a `Running <binary>` line with its `test result: ... finished in` line is by index (k-th Running/Doc-tests line with the k-th result line), NOT by adjacency. In gates the cargo (stderr) lines run ahead of the test binary's stdout lines, so the result lines are displaced by a block (seen directly: `Running tests/archive.rs` is printed before the previous binary's tests and result). Counts of Running lines and result lines are equal in every log (gates 186; shards 196-200) and `running N tests` always equals that result's `N passed`, and the known counts (boot_tier1 95, campaign_tier1 73) match the filtered counts from the shards, so the pairing is checked. It is an inference from ordering, not printed by cargo.
- The `package_inferred` column of binaries.tsv: for `unittests` the package is in the deps path (`aethelgard_eda-<hash>`); for `tests/x.rs` cargo prints no package, so I inferred it from `crates/*/tests/x.rs` in the worktree at current HEAD (read only). `?` means no such file at the root layout (chain.rs, edges.rs, rail.rs, in the twin/bridge dirs); `aethelgard-cli,aethelgard-eda` for adversarial_1301.rs means a same-named file exists in both crates, so those two binaries are indistinguishable in the log by name.
- Each shard runs every binary, with `--exact` names; binaries with 0 tests in a shard print `0 passed ... finished in 0.00s` and are in binaries.tsv but excluded from the rankings (tests_passed == 0).
- Doc-tests rows are included in binaries.tsv.
- Files: runs.tsv (per job: duration, CPU for shards, run step / setup / planned in `notes`), binaries.tsv (12,462 rows), logs/<run>/ (raw `gh` logs, jobs.tsv, steps.tsv).
