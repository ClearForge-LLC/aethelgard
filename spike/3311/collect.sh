#!/usr/bin/env bash
# AET-WO-3311 build item 2: spike/3310/collect.sh, copied (3310's stays as its record) and extended. Every row of
# 3310's rows.tsv comes out byte for byte first; the new sets follow, so no old row moves. Cells are cut from the sheets
# and the ledger dumps by script, never retyped: each row names the file and line it came from.
#
#   collect.sh REF_ROWS   REF_ROWS is main's reference bench rows (ledger_tier1's AET_LEDGER_DUMP, spike/3310/
#                         ref-bench-rows-153.md); 4230's cached 120 (spike/3310/ref-bench-rows-120.md) tag each row
#                         in-120 or not. The new ledger sets read spike/3311/dumps/<spec>.bench-rows.md, which
#                         bench_board_tier1.rs's kit_binding writes with AET_KIT_DUMP=<dir>; the rank is
#                         spike/3311/rank.sh's, written beside rows.tsv as rank.tsv (`collect.sh REF_ROWS rank`).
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
ref=${1:?usage: collect.sh REF_ROWS [rank]}
c120=$root/spike/3310/ref-bench-rows-120.md
cd "$root"
# AET-WO-3311: the package sheet, the ledger dumps, and the package ELF (copied from fab/ at delivery, never rebuilt;
# its sha256 is read from the delivered MANIFEST.json by bench/aet/manifest.sh, never written here).
SB=fab/sentinel-01-bench/BENCH.md
D=spike/3311/dumps
EPKG=sentinel-01-bench.elf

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

# `collect.sh REF_ROWS rank`: rank.tsv, not rows.tsv (the end of this file).
if [ "${2:-}" != rank ]; then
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

# ==== AET-WO-3311: the new sets, after every 3310 row so none of theirs moves. ====

# ledger_set PREFIX ELF DUMP: one row per row of ledger::bench_rows, in its order (the kit_binding test holds the set
# to the ledger at HEAD, mask and expected included). FLASH.OPTSR_CUR's BOR_LEV: bor-programmed when it predicts 11
# (this Nucleo since bor.sh, AET-WO-3310 F16); a row predicting 00 is `record` (never judged; its mask and expected stay
# the ledger's), ruled 2026-12-25T10:00Z ("bor-programmed Nucleo").
ledger_set() {
  [ -r "$3" ] || { echo "collect: no $3" >&2; exit 1; }
  awk -F'|' -v p="$1" -v e="$2" -v f="$3" '
    function t(x) { gsub(/^ +| +$/, "", x); gsub(/`/, "", x); return x }
    FNR > 2 {
      reg = t($2); addr = t($3); mask = t($4); ex = t($5); why = t($7); kind = "judge"; pre = "none"
      if (reg == "FLASH.OPTSR_CUR (BOR_LEV)") {
        if (ex == "0x0000000c") pre = "bor-programmed"
        else { kind = "record"; why = "record: bor-programmed Nucleo (ruled 10:00Z): the row predicts the part as delivered; " why }
      }
      printf "%s-%03d\t%s\t%s:%d\t%s\t%s\t%s\t%s\t%s\t%s\t-\t%s\n", p, ++n, e, f, FNR, reg, addr, mask, ex, kind, pre, why
    }' "$3"
}
# (A1) ledger::bench_rows on examples/sentinel-01.json, the package ELF's specification.
ledger_set PKG-L "$EPKG" "$D/sentinel-01.bench-rows.md"

# (A2) BENCH.md's own rows, classed for the Nucleo by step 0 item 2, ruled 2026-12-25T10:00Z (spike/3311/STEP0.md §2).
# Each row names its line, and kit_binding holds the line's cells to the row, so a line shifted by an edit above it is
# refused. BI: the firmware writes the field. BI-r: it never writes the register, and the row predicts the reset value,
# which run.sh's own system reset before each ELF restores; a reset that fails leaves every row of the ELF unclear.
# The BI-r addresses: the registers no `write`/`modify` of the generated board.rs or main.rs reaches (STEP0.md §2).
# I2C2.CR2 (0x40005804) among them: I2c2::init writes only CR1 and TIMINGR, and main.rs makes no I2C2 transfer
# (adversarial pass; STEP0.md §2's correction).
BIR=" 0x40005804 0x40011008 0x580244d4 0x580244d8 0x580244dc 0x580244e4 0x580244ec 0x580244f4 0xe000e010 0xe000e100 0xe000e104 0xe000e108 0xe000e10c 0xe000e110 0x58024410 0x58024418 0x5802441c 0x5802444c 0x58024454 "
first=$(line_of "$SB" '## B2. The register image, read back' '|---')
i=$((first + 1)); n=0
while sed -n "${i}p" "$SB" | grep -q '^  | '; do
  reg=$(cell "$SB" "$i" 1); addr=$(cell "$SB" "$i" 2 | hex)
  mask=$(cell "$SB" "$i" 3 | hex); exp=$(cell "$SB" "$i" 4 | hex); src=$(cell "$SB" "$i" 5)
  case $BIR in *" $addr "*) cls=BI-r ;; *) cls=BI ;; esac
  n=$((n + 1))
  printf 'PKG-B2-%02d\t%s\t%s:%d\t%s\t%s\t%s\t%s\tjudge\tnone\t-\t%s: %s\n' "$n" "$EPKG" "$SB" "$i" "$reg" "$addr" "$mask" \
    "$exp" "$cls" "$src"
  i=$((i + 1))
done
[ "$n" -eq 48 ] || { echo "collect: B2's table has $n rows, step 0 classed 48" >&2; exit 1; }

# The records (BENCH.md "What the package ELF puts where"): word 0 is the gate, judged; word 1 bor-programmed; record
# 0, record 1's status and record 2 are `record` (ruled 10:00Z: nothing answers 0x76 or 0x48 on the Nucleo, and
# record 1's "OK whatever MISO reads" is [inferred] with PA7 on the PHY); record 1's value is not a row (BENCH.md B10).
word() { # word N KIND MASK EXPECTED NOTE
  local l addr
  l=$(line_of "$SB" '## What the package ELF puts where' "  | $1 | ")
  addr=$(cell "$SB" "$l" 2 | hex)
  printf 'PKG-W%s\t%s\t%s:%d\tword %s: %s\t%s\t%s\t%s\t%s\t%s\t-\t%s\n' "$1" "$EPKG" "$SB" "$l" "$1" "$(cell "$SB" "$l" 3)" \
    "$addr" "$3" "$4" "$2" "$([ "$1" = 1 ] && echo bor-programmed || echo none)" "$5"
}
word 0 judge 0xffffffff "$(cell "$SB" "$(line_of "$SB" '## What the package ELF puts where' '  | 0 | ')" 4 | hex)" 'BI: the gate'
word 1 judge 0x0000000c 0x0000000c 'BOR_LEV bits 3:2 = 11 after B3'"'"'s procedure (bor.sh, AET-WO-3310 F16)'
word 2 record - - 'record: board-dependent (nothing answers 0x76 on the Nucleo)'
word 3 record - - 'record: board-dependent (as word 2)'
word 4 record - - 'record: unclear on the Nucleo, ruled 10:00Z (record 1 OK is [inferred]; PA7 meets the PHY)'
word 6 record - - 'record: board-dependent (U3 absent: nothing answers 0x48)'
word 7 record - - 'record: board-dependent (as word 6)'

# The supply state after the boot (BENCH.md B2, 4240's B-2): CSR1 and D3CR judged (BI); CR3 `record`, write-once since
# power-on (ruled 10:00Z). The three power-cycle reads need a power-on reset by hand: out of this kit.
supply() { # supply NAME KIND MASK NOTE: NAME's "after the boot" row, its address from the sheet's read command
  local l c a e
  l=$(awk -v s='| Read | When | Predicted | Class |' -v n="| \`$1\`" 'index($0, s) { on = 1 }
    on && index($0, n) && index($0, "| after the boot") { print NR; exit }' "$SB" | grep .) \
    || { echo "collect: no after-the-boot row for $1 in $SB" >&2; exit 1; }
  c=$(line_of "$SB" '**The supply state' "# $1:")
  a=$(sed -n "${c}p" "$SB" | hex)
  e=$(cell "$SB" "$l" 3 | tr -d _ | hex)
  [ "$2" = record ] && e=-
  printf 'PKG-%s\t%s\t%s:%d\t%s after the boot\t%s\t%s\t%s\t%s\tnone\t-\t%s\n' "${1#PWR_}" "$EPKG" "$SB" "$l" "$1" "$a" "$3" "$e" \
    "$2" "$4"
}
supply PWR_CSR1 judge 0x0000e000 'BI: rule for ACTVOSRDY; ACTVOS 10 inferred (the sheet)'
supply PWR_D3CR judge 0xffffffff 'BI: rule'
supply PWR_CR3 record - 'record: write-once since power-on, the first writer'"'"'s word (ruled 10:00Z)'

# Main's two bench builds (step 0 item 4, spike/3311/build-elfs.sh at 24126be9, STEP0.md §4). sentinel-01-minimal moved
# (6c08709b -> ca265252: F19's IFCR fix reached its SPI driver), so it is re-cut as MIN- on its own ELF; REF's rows and
# ELF stay, unranked, as the record of what ran (AET-WO-3311 build 2). (B) main's sentinel-02-bench is byte-identical
# to the kit's sentinel-02-bench-txtfc.elf (39e38946), so its rows run on that file: one copy of those bytes.
ledger_set MIN sentinel-01-minimal-main.elf "$D/sentinel-01-minimal.bench-rows.md"
ledger_set S02 sentinel-02-bench-txtfc.elf "$D/sentinel-02-bench.bench-rows.md"
fi

# ==== rank.tsv (AET-WO-3311 (C)): id and rank for each new row, read by run.sh --all-unattended (R1 first, then R2, R3,
# then the rows no rank names: the sheets' rows that 3310 ran, and REF's, its record). A ledger set's ranks are spike/3311/rank.sh's, row by
# row in the dump's order (gawk runs there, on Furnace; the kit only reads the result). BENCH.md's own rows are its pass
# lines, so R1.
if [ "${2:-}" = rank ]; then
  printf 'id\trank\n'
  rank_set() { # rank_set PREFIX DUMP
    bash "$here/rank.sh" "$SB" "$2" | awk -F'\t' -v p="$1" '{ printf "%s-%03d\t%s\n", p, NR, $2 }'
  }
  rank_set PKG-L "$D/sentinel-01.bench-rows.md"
  rank_set MIN "$D/sentinel-01-minimal.bench-rows.md"
  rank_set S02 "$D/sentinel-02-bench.bench-rows.md"
  bash "$0" "$ref" | awk -F'\t' '$1 ~ /^PKG-(B2-|W|CSR1$|D3CR$|CR3$)/ { print $1 "\tR1" }'
fi
