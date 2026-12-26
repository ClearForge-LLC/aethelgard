#!/usr/bin/env bash
# AET-WO-3311 step 0 item 5: rank each bench row (ledger::bench_rows, as dumped) by the bench decision a disagreement
# would change (roadmap.md:1576). Bash and awk only (RUL-12). Mechanical, so the ranking can be checked:
#   R1  a pass line in fab/sentinel-01-bench/BENCH.md or a FAB-NOTES procedure:
#       - the row's address is a B2 register row's (BENCH.md:170-217, cut by line) and its mask meets that row's mask.
#         For a GPIO register only the pins the package ELF configures count (step 0 item 1: PA0, PA5-PA7, PA9, PA10,
#         PB6, PB7, PB10, PB11), and only on a Sentinel-01 build (sentinel-01, sentinel-01-minimal), whose pins they are:
#         B2's whole-word GPIO masks (OTYPER, PUPDR) would otherwise rank every pin of a port as a pass line;
#       - or it is a field a named pass line reads: FLASH.OPTSR_CUR BOR_LEV (B3, and FAB-NOTES' procedure),
#         FLASH.ACR LATENCY / WRHIGHFREQ and PWR.CSR1 ACTVOSRDY (B2's package rows, BENCH.md:238), PWR.D3CR VOSRDY
#         (B-2, :236), SPI1.SR MODF and SPI1.CFG2 MASTER (B4, :256-257), RCC.CR PLL1ON / PLL1RDY (B10, :406).
#   R2  otherwise, a row whose ledger class is ignored-by-model or silicon-only: a twin model could make it observed.
#   R3  otherwise (same-source): recorded evidence only.
# usage: rank.sh BENCH.md DUMP.bench-rows.md...   (prints one TSV line per row: spec, rank, register, address, mask,
# expected, the ledger's reason column)
set -euo pipefail
bench=$1; shift
[ "$(sed -n 168p "$bench")" = "  | Register | Address | Mask | Expected | Source |" ] || { echo "rank.sh: BENCH.md:168 is not B2's header" >&2; exit 2; }
for d in "$@"; do
  spec=$(basename "$d" .bench-rows.md)
  awk -F'|' -v spec="$spec" '
    function clean(s) { gsub(/[` ]/, "", s); return s }
    BEGIN { split("A0 A5 A6 A7 A9 A10 B6 B7 B10 B11", u, " "); for (i in u) used[u[i]] = 1 }
    FNR == NR { if (FNR >= 170 && FNR <= 217) { a = clean($3); b2[a] = b2[a] " " clean($4) } next }
    FNR > 2 && NF > 5 {
      reg = $2; gsub(/`/, "", reg); gsub(/^ +| +$/, "", reg)
      a = clean($3); m = clean($4); e = clean($5); why = $7; gsub(/^ +| +$/, "", why)
      r = ""
      if (a in b2) { n = split(b2[a], ms, " "); for (i = 1; i <= n; i++) if (and(strtonum(ms[i]), strtonum(m)) != 0) r = "R1" }
      if (r == "R1" && reg ~ /^GPIO/) {
        port = substr(reg, 5, 1); pin = reg; sub(/^[^(]*\([A-Z]+/, "", pin); sub(/\).*$/, "", pin)
        if (spec !~ /^sentinel-01(-minimal)?$/ || !((port pin) in used)) r = ""
      }
      if (r == "" && reg ~ /^(FLASH\.OPTSR_CUR \(BOR_LEV\)|FLASH\.ACR \((LATENCY|WRHIGHFREQ)\)|PWR\.CSR1 \(ACTVOSRDY\)|PWR\.D3CR \(VOSRDY\)|SPI1\.SR \(MODF\)|SPI1\.CFG2 \(MASTER\)|RCC\.CR \((PLL1ON|PLL1RDY)\))$/) r = "R1"
      # The reason column is the text of the ledger class (ledger::bench_rows): two classes are R2, one is R3, and any
      # other text is refused, never ranked by guess.
      if (why == "the model stores or acts on none of it" || why == "no model: the twin presents the declared value") cls = "R2"
      else if (why == "no independent rule judges it, and the model does not react") cls = "R3"
      else { print "rank.sh: " FILENAME ":" FNR ": unknown reason: " why > "/dev/stderr"; bad = 1; next }
      if (r == "") r = cls
      print spec "\t" r "\t" reg "\t" a "\t" m "\t" e "\t" why
    }
    END { exit bad }' "$bench" "$d"
done
