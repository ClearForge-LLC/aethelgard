## data/p31-1.tsv

| stage | s | counts |
|---|---|---|
| S1_validate_design_stack | 0.01 | parts=141 |
| S2_placed | 0.18 | outline_mm=85x99 |
| S3_extract_lines | 0.03 |  |
| S13a_ladder_record | 0.00 |  |
| S13b_sheet_bom | 0.01 |  |
| ladder_total | 90.21 | rung=7 pour=Some(1) |
| emit_moved_total | 90.42 | project=sentinel-03 moves=0 ruled=true |

| step | threads wall s | serial judge s |
|---|---|---|
| s0 | 22.31 | 4.73 |
| s1 | 57.76 | 5.37 |

| rung | S4 | S5 | S6 | S7 | S8 | S9a | S9b | S9c | S9d | S5 | S10 | S11 | S12 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| s0r0 | 0.01 | 0.06 | 0.00 | 15.20 | 0.01 | 0.01 | 0.01 | 0.01 | 0.00 | 15.30 | 0.01 | 0.06 | 0.55 |
| s0r1 | 0.01 | 0.06 | 0.00 | 18.09 | 0.01 | 0.01 | 0.02 | 0.01 | 0.00 | 18.20 | 0.01 | 0.05 | 0.54 |
| s0r2 | 0.01 | 0.06 | 0.00 | 8.62 | 0.01 | 0.01 | 0.01 | 0.01 | 0.00 | 8.72 | 0.01 | 0.05 | 0.55 |
| s0r3 | 0.01 | 0.06 | 0.00 | 22.18 | 0.01 | 0.01 | 0.01 | 0.01 | 0.00 | 22.28 | 0.01 | 0.05 | 0.54 |
| s0r4 | 0.01 | 0.06 | 0.00 | 12.05 | 0.01 | 0.01 | 0.02 | 0.01 | 0.00 | 12.16 | 0.01 | 0.05 | 0.54 |
| s0r5 | 0.01 | 0.06 | 0.00 | 9.38 | 0.01 | 0.01 | 0.01 | 0.01 | 0.00 | 9.49 | 0.01 | 0.05 | 0.55 |
| s0r6 | 0.01 | 0.06 | 0.00 | 10.62 | 0.01 | 0.01 | 0.01 | 0.01 | 0.00 | 10.73 | 0.01 | 0.05 | 0.54 |
| s0r7 | 0.01 | 0.06 | 0.00 | 7.07 | 0.01 | 0.01 | 0.01 | 0.01 | 0.00 | 7.18 | 0.01 | 0.05 | 0.51 |
| s1r0 | 0.01 | 0.06 | 0.00 | 9.35 | 0.01 | 0.01 | 0.02 | 0.01 | 0.00 | 9.45 | 0.01 | 0.05 | 0.62 |
| s1r1 | 0.01 | 0.06 | 0.00 | 9.47 | 0.01 | 0.01 | 0.02 | 0.01 | 0.00 | 9.58 | 0.01 | 0.05 | 0.63 |
| s1r2 | 0.01 | 0.06 | 0.00 | 35.05 | 0.01 | 0.01 | 0.02 | 0.02 | 0.00 | 35.16 | 0.01 | 0.06 | 0.56 |
| s1r3 | 0.01 | 0.06 | 0.00 | 16.35 | 0.01 | 0.01 | 0.02 | 0.01 | 0.00 | 16.45 | 0.01 | 0.05 | 0.62 |
| s1r4 | 0.01 | 0.06 | 0.00 | 13.99 | 0.01 | 0.01 | 0.01 | 0.01 | 0.00 | 14.09 | 0.01 | 0.05 | 0.64 |
| s1r5 | 0.01 | 0.06 | 0.00 | 32.76 | 0.01 | 0.01 | 0.02 | 0.02 | 0.00 | 32.87 | 0.01 | 0.06 | 0.63 |
| s1r6 | 0.01 | 0.06 | 0.00 | 57.62 | 0.01 | 0.01 | 0.02 | 0.02 | 0.00 | 57.73 | 0.01 | 0.06 | 0.63 |
| s1r7 | 0.01 | 0.06 | 0.00 | 14.52 | 0.01 | 0.01 | 0.02 | 0.01 | 0.00 | 14.62 | 0.01 | 0.05 | 0.62 |
| sum | 0.15 | 0.96 | 0.00 | 292.32 | 0.11 | 0.08 | 0.24 | 0.23 | 0.00 | 294.01 | 0.12 | 0.85 | 9.25 |

| rung | counts |
|---|---|
| s0r0 | S10.bytes=893220 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=59820931 S7_.net_routes=272 S7_.ripups=112 S7_.rounds=1 S7_.searches=5408 S7_.work=86718763 S8_.fill_searches=0 S8_.work=981487 S9a.judge_work=4772404 S9a.segments=2048 S9a.vias=433 S9d.work_total=92472654 |
| s0r1 | S10.bytes=889682 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=69655436 S7_.net_routes=350 S7_.ripups=159 S7_.rounds=1 S7_.searches=7688 S7_.work=110983542 S8_.fill_searches=0 S8_.work=983098 S9a.judge_work=4688662 S9a.segments=2032 S9a.vias=423 S9d.work_total=116655302 |
| s0r2 | S10.bytes=865821 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=37256950 S7_.net_routes=199 S7_.ripups=74 S7_.rounds=1 S7_.searches=4267 S7_.work=58519470 S8_.fill_searches=0 S8_.work=988715 S9a.judge_work=4215151 S9a.segments=1906 S9a.vias=393 S9d.work_total=63723336 |
| s0r3 | S10.bytes=884062 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=74014111 S7_.net_routes=377 S7_.ripups=175 S7_.rounds=1 S7_.searches=9190 S7_.work=125709388 S8_.fill_searches=0 S8_.work=987117 S9a.judge_work=4579311 S9a.segments=2021 S9a.vias=401 S9d.work_total=131275816 |
| s0r4 | S10.bytes=896918 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=54117111 S7_.net_routes=220 S7_.ripups=89 S7_.rounds=1 S7_.searches=3423 S7_.work=70150002 S8_.fill_searches=0 S8_.work=982418 S9a.judge_work=4843582 S9a.segments=2077 S9a.vias=428 S9d.work_total=75976002 |
| s0r5 | S10.bytes=864639 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=43340458 S7_.net_routes=193 S7_.ripups=73 S7_.rounds=1 S7_.searches=2868 S7_.work=55816265 S8_.fill_searches=0 S8_.work=986851 S9a.judge_work=4199051 S9a.segments=1890 S9a.vias=402 S9d.work_total=61002167 |
| s0r6 | S10.bytes=878511 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=50479859 S7_.net_routes=188 S7_.ripups=72 S7_.rounds=1 S7_.searches=2457 S7_.work=61396975 S8_.fill_searches=0 S8_.work=984130 S9a.judge_work=4470565 S9a.segments=1966 S9a.vias=417 S9d.work_total=66851670 |
| s0r7 | S10.bytes=872034 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=33687149 S7_.net_routes=163 S7_.ripups=53 S7_.rounds=1 S7_.searches=2358 S7_.work=43478763 S8_.fill_searches=0 S8_.work=986413 S9a.judge_work=4333171 S9a.segments=1933 S9a.vias=405 S9d.work_total=48798347 |
| s1r0 | S10.bytes=892661 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=43508837 S7_.net_routes=194 S7_.ripups=74 S7_.rounds=1 S7_.searches=3827 S7_.work=63022664 S8_.fill_searches=0 S8_.work=975324 S9a.judge_work=4767840 S9a.segments=2007 S9a.vias=467 S9d.work_total=68765828 |
| s1r1 | S10.bytes=888552 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=44116292 S7_.net_routes=195 S7_.ripups=75 S7_.rounds=1 S7_.searches=3835 S7_.work=63657292 S8_.fill_searches=0 S8_.work=976295 S9a.judge_work=4685950 S9a.segments=1987 S9a.vias=461 S9d.work_total=69319537 |
| s1r2 | S10.bytes=924484 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=145161093 S7_.net_routes=472 S7_.ripups=239 S7_.rounds=1 S7_.searches=9971 S7_.work=193550550 S8_.fill_searches=0 S8_.work=975347 S9a.judge_work=5429445 S9a.segments=2217 S9a.vias=467 S9d.work_total=199955342 |
| s1r3 | S10.bytes=908018 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=84741378 S7_.net_routes=246 S7_.ripups=114 S7_.rounds=1 S7_.searches=4215 S7_.work=104972946 S8_.fill_searches=0 S8_.work=978697 S9a.judge_work=5079970 S9a.segments=2131 S9a.vias=447 S9d.work_total=111031613 |
| s1r4 | S10.bytes=886390 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=64334681 S7_.net_routes=228 S7_.ripups=98 S7_.rounds=1 S7_.searches=4608 S7_.work=85770900 S8_.fill_searches=0 S8_.work=978462 S9a.judge_work=4652341 S9a.segments=1991 S9a.vias=448 S9d.work_total=91401703 |
| s1r5 | S10.bytes=917616 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=118223143 S7_.net_routes=516 S7_.ripups=260 S7_.rounds=1 S7_.searches=11925 S7_.work=174997530 S8_.fill_searches=0 S8_.work=976233 S9a.judge_work=5280411 S9a.segments=2179 S9a.vias=460 S9d.work_total=181254174 |
| s1r6 | S10.bytes=961779 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=201701670 S7_.net_routes=774 S7_.ripups=430 S7_.rounds=1 S7_.searches=18022 S7_.work=292249287 S8_.fill_searches=0 S8_.work=971253 S9a.judge_work=6262596 S9a.segments=2436 S9a.vias=491 S9d.work_total=299483136 |
| s1r7 | S10.bytes=892663 S5_.nets=182 S5_.order=65 S6_.searches=0 S6_.work=0 S7_.expands=63926556 S7_.net_routes=261 S7_.ripups=113 S7_.rounds=1 S7_.searches=6485 S7_.work=94847790 S8_.fill_searches=0 S8_.work=975618 S9a.judge_work=4776981 S9a.segments=2010 S9a.vias=467 S9d.work_total=100600389 |

