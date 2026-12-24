#!/usr/bin/env bash
# AET-WO-3310 (1): collect every no-hands row, its prediction exactly as written, and the ELF it needs, into rows.tsv.
# Cells are cut from the sheets by script, never retyped: each row names the file and line it came from.
#
#   collect.sh REF_ROWS   REF_ROWS is main's reference bench rows (ledger_tier1's AET_LEDGER_DUMP, spike/3310/
#                         ref-bench-rows-153.md); 4230's cached 120 (ref-bench-rows-120.md) tag each row in-120 or not.
#
# rows.tsv columns: id, elf, source (file:line), register, address, mask, expected, kind, pre, in120, note.
#   kind  judge   (raw & mask) against expected
#         record  not predicted on silicon (the sheet says so); the raw word is recorded, never judged
#   pre   none | bor-unprogrammed (the part as delivered, BOR_LEV 00) | bor-programmed (after bench/aet/bor.sh)
# Bash and awk only (RUL-12).
set -euo pipefail
export LC_ALL=C
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
S3304=docs/work-orders/AET-WO-3304.bench.md
ref=${1:?usage: collect.sh REF_ROWS}
c120=$here/ref-bench-rows-120.md
cd "$root"

# The sheet's ELF (AET-WO-3304.bench.md §1) and main's reference ELF (spike/3310/build-elfs.sh).
E3304=sentinel-02-bench.elf
EREF=sentinel-01-minimal.elf
# The TXTF fix's ELF, built from this branch (ruled 2026-12-24T21:30Z), and main's pre-fix build as its control (ruled
# 22:09Z), each with its predictions.
E3310=sentinel-02-bench-txtfc.elf
S3310=spike/3310/TXTFC-PREDICTIONS.md
ECTL=sentinel-02-bench-main.elf
SCTL=spike/3310/CONTROL-PREDICTIONS.md

# line N of FILE that is the first after the line matching START to match PAT; dies if absent.
line_of() { # line_of FILE START PAT
  awk -v s="$2" -v p="$3" 'index($0, s) { on = 1 } on && index($0, p) { print NR; exit }' "$1" | grep . \
    || { echo "collect: no line '$3' after '$2' in $1" >&2; exit 1; }
}
hex() { grep -oE '0x[0-9a-fA-F]{8}' | head -n 1 | tr 'A-F' 'a-f'; }
cell() { sed -n "${2}p" "$1" | awk -F'|' -v c="$3" '{ x = $(c + 1); gsub(/^ +| +$/, "", x); print x }'; }

printf 'id\telf\tsource\tregister\taddress\tmask\texpected\tkind\tpre\tin120\tnote\n'

# --- 3304 B2: the register image and the SPI controller (two tables of Register | Address | Mask | Expected | Source).
n=0
table() { # table START: every row of the first table after START
  local start=$1 first i
  first=$(line_of "$S3304" "$start" '|---')
  i=$((first + 1))
  while sed -n "${i}p" "$S3304" | grep -q '^| '; do
    local reg addr mask exp src pre=none
    reg=$(cell "$S3304" "$i" 1); addr=$(cell "$S3304" "$i" 2 | hex)
    mask=$(cell "$S3304" "$i" 3 | hex); exp=$(cell "$S3304" "$i" 4 | hex); src=$(cell "$S3304" "$i" 5)
    case $reg in "brown-out word"*) pre=bor-unprogrammed ;; esac
    n=$((n + 1))
    printf '3304-B2-%02d\t%s\t%s:%d\t%s\t%s\t%s\t%s\tjudge\t%s\t-\t%s\n' \
      "$n" "$E3304" "$S3304" "$i" "$reg" "$addr" "$mask" "$exp" "$pre" "$src"
    i=$((i + 1))
  done
}
table '### The register image'
table '**The SPI controller: `3302` B8'"'"'s rows'

# --- 3304 B2 "Not stored by the twin": two words read for the record, each with its value stated.
l=$(line_of "$S3304" '**Not stored by the twin**' '`GPIOB.OTYPER` (`0x58020404`)')
v=$(sed -n "${l}p" "$S3304" | grep -oE '0x[0-9a-fA-F]{8}' | tr 'A-F' 'a-f' | tr '\n' ' ')
set -- $v   # address, mask, expected, in the line's order
printf '3304-B2-OT\t%s\t%s:%d\tGPIOB.OTYPER (PB6, PB7 open-drain; PB5 push-pull)\t%s\t%s\t%s\tjudge\tnone\t-\tignored-by-model; repeat of 3302\n' \
  "$E3304" "$S3304" "$l" "$1" "$2" "$3"
l=$(line_of "$S3304" '**Not stored by the twin**' '`I2C1.TIMINGR` (`0x40005410`)')
v=$(sed -n "${l}p" "$S3304" | grep -oE '0x[0-9a-fA-F]{8}' | tr 'A-F' 'a-f' | tr '\n' ' ')
set -- $v   # address, word
printf '3304-B2-TI\t%s\t%s:%d\tI2C1.TIMINGR (the solved Fast400k word)\t%s\t0xffffffff\t%s\tjudge\tnone\t-\tgenerator, read back\n' \
  "$E3304" "$S3304" "$l" "$1" "$2"

# --- 3304 B2 "The records, nothing wired": status and value words per step. Predicted cells as the sheet writes them.
rec() { # rec ID STEP ADDRESS EXPECTED|- WHAT
  local l kind=judge exp=$4
  l=$(line_of "$S3304" '### The records, nothing wired' "| $2 |")
  [ "$exp" = - ] && kind=record
  printf '3304-B2-%s\t%s\t%s:%d\t%s\t%s\t%s\t%s\t%s\tnone\t-\t%s\n' "$1" "$E3304" "$S3304" "$l" "$2: $5" "$3" \
    "$([ "$kind" = judge ] && echo 0xffffffff || echo -)" "$exp" "$kind" "$(cell "$S3304" "$l" 4)"
}
rec U7I.S 'U7 BMP581 identity' 0x20000008 0x22020001 status
rec U7I.V 'U7 BMP581 identity' 0x2000000c 0x00000000 value
rec U7C.S 'U7 configure' 0x20000010 0x22020001 status
rec U7C.V 'U7 configure' 0x20000014 0x00000000 value
rec U5I.S 'U5 ICM identity' 0x20000018 0x22020000 status
rec U5I.V 'U5 ICM identity' 0x2000001c - 'value (silicon not predicted)'
rec U5C1.S 'U5 configure 1, 2, 3' 0x20000020 0x22020000 'status, configure 1'
rec U5C1.V 'U5 configure 1, 2, 3' 0x20000024 0x00000000 'value, configure 1'
rec U5C2.S 'U5 configure 1, 2, 3' 0x20000028 0x22020000 'status, configure 2'
rec U5C2.V 'U5 configure 1, 2, 3' 0x2000002c 0x00000000 'value, configure 2'
rec U5C3.S 'U5 configure 1, 2, 3' 0x20000030 0x22020000 'status, configure 3'
rec U5C3.V 'U5 configure 1, 2, 3' 0x20000034 0x00000000 'value, configure 3'
rec U7D.S 'U7 data' 0x20000038 0x22020001 status
rec U7D.V1 'U7 data' 0x2000003c 0x00000000 'value, word 1'
rec U7D.V2 'U7 data' 0x20000040 0x00000000 'value, word 2'
rec U5D.S 'U5 data' 0x20000044 0x22020000 status
rec U5D.V1 'U5 data' 0x20000048 - 'value, word 1 (silicon not predicted)'
rec U5D.V2 'U5 data' 0x2000004c - 'value, word 2 (silicon not predicted)'

# --- 3304 B1: read for the record (the sheet predicts none; 3302 read DBGMCU_IDC 0x20036450, rev V).
l=$(line_of "$S3304" '## B1. Flash' 'DBGMCU_IDC')
printf '3304-B1-IDC\t%s\t%s:%d\tDBGMCU_IDC (3302 read 0x20036450, rev V)\t0x5c001000\t-\t-\trecord\tnone\t-\tB1 records it; no prediction\n' \
  "$E3304" "$S3304" "$l"

# --- The reference's ledger rows (main's 153; 4230's cached 120 a subset by value), in the dump's order.
awk -F'|' -v f="$ref" -v e="$EREF" -v c120="$c120" '
  function t(x) { gsub(/^ +| +$/, "", x); gsub(/`/, "", x); return x }
  FILENAME == c120 { if (FNR > 2) in120[t($2) SUBSEP t($3) SUBSEP t($4) SUBSEP t($5)] = 1; next }
  FNR > 2 {
    reg = t($2); addr = t($3); mask = t($4); ex = t($5); why = t($7)
    k = reg SUBSEP addr SUBSEP mask SUBSEP ex
    pre = (reg ~ /^FLASH\.OPTSR_CUR/) ? "bor-programmed" : "none"
    printf "REF-%03d\t%s\t%s:%d\t%s\t%s\t%s\t%s\tjudge\t%s\t%s\t%s\n", ++n, e, f, FNR, reg, addr, mask, ex, pre,
      (k in in120) ? "yes" : "no", why
  }' "$c120" "$ref"

# --- The TXTF fix's rows, then its control's (each sheet's one table), after every other row so none of theirs moves.
sheet() { # sheet PREFIX ELF FILE
  local first i id reg addr mask exp kind
  first=$(line_of "$3" '## The rows' '|---')
  i=$((first + 1))
  while sed -n "${i}p" "$3" | grep -q '^| '; do
    id=$(cell "$3" "$i" 1); reg=$(cell "$3" "$i" 2); addr=$(cell "$3" "$i" 3 | hex)
    mask=- exp=- kind=record
    if [ "$(cell "$3" "$i" 4)" != - ]; then
      mask=$(cell "$3" "$i" 4 | hex); exp=$(cell "$3" "$i" 5 | hex); kind=judge
    fi
    printf '%s-%s\t%s\t%s:%d\t%s\t%s\t%s\t%s\t%s\tnone\t-\t%s\n' \
      "$1" "$id" "$2" "$3" "$i" "$reg" "$addr" "$mask" "$exp" "$kind" "$(cell "$3" "$i" 6)"
    i=$((i + 1))
  done
}
sheet 3310-T "$E3310" "$S3310"
sheet 3310-C "$ECTL" "$SCTL"
