## data/p32-1.tsv

| stage | s | counts |
|---|---|---|
| S1_validate_design_stack | 0.02 | parts=141 |
| S2_placed | 0.06 | outline_mm=85x99 |
| S3_extract_lines | 0.03 |  |
| S13a_ladder_record | 0.00 |  |
| S13b_sheet_bom | 0.01 |  |
| ladder_total | 126.53 | rung=7 pour=Some(1) |
| emit_moved_total | 126.63 | project=sentinel-03 moves=0 ruled=true |

| step | threads wall s | serial judge s |
|---|---|---|
| s0 | 51.85 | 4.83 |
| s1 | 64.87 | 4.94 |

| rung | S4 | S5 | S6 | S7 | S8 | S9a | S9b | S9c | S9d | S5 | S10 | S11 | S12 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| s0r0 | 0.01 | 0.06 | 0.00 | 51.72 | 0.01 | 0.01 | 0.02 | 0.02 | 0.00 | 51.83 | 0.01 | 0.06 | 0.55 |
| s0r1 | 0.01 | 0.06 | 0.00 | 36.84 | 0.01 | 0.01 | 0.02 | 0.02 | 0.00 | 36.95 | 0.01 | 0.06 | 0.55 |
| s0r2 | 0.01 | 0.06 | 0.00 | 30.54 | 0.01 | 0.01 | 0.02 | 0.02 | 0.00 | 30.65 | 0.01 | 0.06 | 0.56 |
| s0r3 | 0.01 | 0.06 | 0.00 | 12.80 | 0.01 | 0.01 | 0.01 | 0.01 | 0.00 | 12.91 | 0.01 | 0.05 | 0.56 |
| s0r4 | 0.01 | 0.06 | 0.00 | 29.86 | 0.01 | 0.01 | 0.02 | 0.02 | 0.00 | 29.97 | 0.01 | 0.06 | 0.52 |
| s0r5 | 0.01 | 0.06 | 0.00 | 27.47 | 0.01 | 0.01 | 0.02 | 0.02 | 0.00 | 27.58 | 0.01 | 0.06 | 0.55 |
| s0r6 | 0.01 | 0.06 | 0.00 | 34.70 | 0.01 | 0.01 | 0.02 | 0.02 | 0.00 | 34.81 | 0.01 | 0.06 | 0.54 |
| s0r7 | 0.01 | 0.06 | 0.00 | 18.83 | 0.01 | 0.01 | 0.02 | 0.02 | 0.00 | 18.94 | 0.01 | 0.05 | 0.55 |
| s1r0 | 0.01 | 0.06 | 0.00 | 12.73 | 0.01 | 0.01 | 0.02 | 0.02 | 0.00 | 12.84 | 0.01 | 0.05 | 0.66 |
| s1r1 | 0.01 | 0.06 | 0.00 | 19.66 | 0.01 | 0.01 | 0.02 | 0.02 | 0.00 | 19.76 | 0.01 | 0.06 | 0.65 |
| s1r2 | 0.01 | 0.06 | 0.00 | 22.97 | 0.01 | 0.01 | 0.02 | 0.02 | 0.00 | 23.08 | 0.01 | 0.06 | 0.66 |
| s1r3 | 0.01 | 0.06 | 0.00 | 64.78 | 0.01 | 0.01 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| s1r4 | 0.01 | 0.06 | 0.00 | 33.04 | 0.01 | 0.01 | 0.02 | 0.02 | 0.00 | 33.15 | 0.01 | 0.06 | 0.65 |
| s1r5 | 0.01 | 0.06 | 0.00 | 30.13 | 0.01 | 0.01 | 0.02 | 0.02 | 0.00 | 30.24 | 0.01 | 0.06 | 0.65 |
| s1r6 | 0.01 | 0.06 | 0.00 | 31.03 | 0.01 | 0.01 | 0.02 | 0.02 | 0.00 | 31.13 | 0.01 | 0.06 | 0.65 |
| s1r7 | 0.01 | 0.06 | 0.00 | 38.50 | 0.01 | 0.01 | 0.02 | 0.01 | 0.00 | 38.60 | 0.01 | 0.06 | 0.63 |
| sum | 0.14 | 0.96 | 0.00 | 495.59 | 0.11 | 0.09 | 0.25 | 0.24 | 0.00 | 432.45 | 0.12 | 0.83 | 8.93 |

| rung | counts |
|---|---|
| s0r0 | S10.bytes=940353 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=185714509 S7_.net_routes=709 S7_.ripups=384 S7_.rounds=1 S7_.searches=18491 S7_.work=285098539 S8_.fill_searches=0 S8_.work=987017 S9a.judge_work=5699248 S9a.segments=2299 S9a.vias=466 S9d.work_total=291784804 |
| s0r1 | S10.bytes=926140 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=137377802 S7_.net_routes=481 S7_.ripups=249 S7_.rounds=1 S7_.searches=10902 S7_.work=194602135 S8_.fill_searches=0 S8_.work=989568 S9a.judge_work=5377689 S9a.segments=2222 S9a.vias=448 S9d.work_total=200969392 |
| s0r2 | S10.bytes=920184 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=121858354 S7_.net_routes=427 S7_.ripups=218 S7_.rounds=1 S7_.searches=9366 S7_.work=169629898 S8_.fill_searches=0 S8_.work=991502 S9a.judge_work=5250813 S9a.segments=2193 S9a.vias=439 S9d.work_total=175872213 |
| s0r3 | S10.bytes=883535 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=48549438 S7_.net_routes=251 S7_.ripups=106 S7_.rounds=1 S7_.searches=6440 S7_.work=80233911 S8_.fill_searches=0 S8_.work=999308 S9a.judge_work=4490710 S9a.segments=1996 S9a.vias=396 S9d.work_total=85723929 |
| s0r4 | S10.bytes=926088 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=105375183 S7_.net_routes=461 S7_.ripups=229 S7_.rounds=1 S7_.searches=13813 S7_.work=181062634 S8_.fill_searches=0 S8_.work=988304 S9a.judge_work=5386646 S9a.segments=2219 S9a.vias=453 S9d.work_total=187437584 |
| s0r5 | S10.bytes=915985 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=98570552 S7_.net_routes=418 S7_.ripups=201 S7_.rounds=1 S7_.searches=12632 S7_.work=168234677 S8_.fill_searches=0 S8_.work=990175 S9a.judge_work=5173438 S9a.segments=2163 S9a.vias=444 S9d.work_total=174398290 |
| s0r6 | S10.bytes=932090 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=130793601 S7_.net_routes=492 S7_.ripups=257 S7_.rounds=1 S7_.searches=12132 S7_.work=192325589 S8_.fill_searches=0 S8_.work=990433 S9a.judge_work=5509027 S9a.segments=2268 S9a.vias=443 S9d.work_total=198825049 |
| s0r7 | S10.bytes=905312 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=87217432 S7_.net_routes=262 S7_.ripups=123 S7_.rounds=1 S7_.searches=4038 S7_.work=104359953 S8_.fill_searches=0 S8_.work=989855 S9a.judge_work=4960521 S9a.segments=2093 S9a.vias=446 S9d.work_total=110310329 |
| s1r0 | S10.bytes=911569 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=58860513 S7_.net_routes=212 S7_.ripups=84 S7_.rounds=1 S7_.searches=3575 S7_.work=75959632 S8_.fill_searches=0 S8_.work=985751 S9a.judge_work=5100969 S9a.segments=2110 S9a.vias=470 S9d.work_total=82046352 |
| s1r1 | S10.bytes=918244 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=88375728 S7_.net_routes=265 S7_.ripups=127 S7_.rounds=1 S7_.searches=4172 S7_.work=108005416 S8_.fill_searches=0 S8_.work=983983 S9a.judge_work=5243227 S9a.segments=2149 S9a.vias=475 S9d.work_total=114232626 |
| s1r2 | S10.bytes=916589 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=113962068 S7_.net_routes=271 S7_.ripups=123 S7_.rounds=1 S7_.searches=3204 S7_.work=128270533 S8_.fill_searches=0 S8_.work=983186 S9a.judge_work=5221867 S9a.segments=2133 S9a.vias=483 S9d.work_total=134475586 |
| s1r3 | S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=237810946 S7_.net_routes=817 S7_.ripups=463 S7_.rounds=1 S7_.searches=20242 S7_.work=347351972 S8_.fill_searches=0 S8_.work=982520 S9a.judge_work=6219087 S9a.segments=2426 S9a.vias=488 |
| s1r4 | S10.bytes=956781 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=124642882 S7_.net_routes=445 S7_.ripups=229 S7_.rounds=1 S7_.searches=10860 S7_.work=182302646 S8_.fill_searches=0 S8_.work=979232 S9a.judge_work=6091809 S9a.segments=2365 S9a.vias=509 S9d.work_total=189373687 |
| s1r5 | S10.bytes=917451 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=99196916 S7_.net_routes=481 S7_.ripups=244 S7_.rounds=1 S7_.searches=14342 S7_.work=176141389 S8_.fill_searches=0 S8_.work=986040 S9a.judge_work=5220461 S9a.segments=2150 S9a.vias=468 S9d.work_total=182347890 |
| s1r6 | S10.bytes=917187 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=110493033 S7_.net_routes=454 S7_.ripups=220 S7_.rounds=1 S7_.searches=10828 S7_.work=167045041 S8_.fill_searches=0 S8_.work=985812 S9a.judge_work=5209246 S9a.segments=2143 S9a.vias=471 S9d.work_total=173240099 |
| s1r7 | S10.bytes=924177 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=127649191 S7_.net_routes=542 S7_.ripups=286 S7_.rounds=1 S7_.searches=15322 S7_.work=207233312 S8_.fill_searches=0 S8_.work=984501 S9a.judge_work=5369690 S9a.segments=2186 S9a.vias=477 S9d.work_total=213587503 |

