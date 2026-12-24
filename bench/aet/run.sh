#!/usr/bin/env bash
# AET-WO-3310 (2): run the Nucleo bench's no-hands rows on silicon from a remote shell, with no tty, and print one
# result line per row in the sheets' result format, with the verdict agree, disagree or unclear (never a guess toward
# agree), or `record` for a row the sheet does not predict.
#
#   run.sh --all-unattended   every row of rows.tsv, in its order (3304's, then the reference's)
#   run.sh ROW...             the rows named (ids as rows.tsv writes them; `run.sh --list` prints them)
#   run.sh --list
#
# Each ELF the rows need, once per run, in the order of its first row:
#   1. its sha256 against SHA256SUMS beside this script (a mismatch refuses the ELF: its rows are `unclear`);
#   2. `probe-rs download`, with `--verify` when this probe-rs's `download --help` offers it, else `probe-rs verify`
#      after it when that command exists (the header says which ran);
#   3. `probe-rs reset`, then BENCH_SETTLE seconds (default 3: the sheets ask for at least 2 s after reset);
#   4. one `probe-rs read b32 ADDRESS 1` per distinct address. A read halts nothing the firmware needs: probe-rs 0.32's
#      `read` attaches, reads and resumes the core (cmd/read.rs, `resume_all_cores`).
#   Every row is then judged from its address's word: agree only when a whole 32-bit word was parsed and
#   (word & mask) equals the expected value; disagree when it was parsed and differs; unclear when no word was parsed,
#   the ELF was refused, the flash or reset failed, or the row's precondition is not met. Two preconditions:
#   - the boot word: an ELF's rows are judged only when its boot word (BOOT below) reads BOOT_MAGIC; otherwise each
#     is `unclear`, its raw word still printed (the firmware did not reach the state the sheet predicts). An ELF with no
#     BOOT entry is never judged. A row at the boot word's own address is judged whatever it reads;
#   - BOR_LEV: a row marked bor-programmed is judged only after bor.sh has programmed this part (bor.done beside this
#     script); one marked bor-unprogrammed, only before.
#
# Output: a markdown header and table on stdout, copied to results-<UTC>.md in BENCH_RESULTS (default beside this
# script). Exit 0 when every judged row agrees, 1 when any is disagree or unclear, 2 on a usage error.
# Environment: PROBE_RS (default probe-rs, else ~/.local/bin/probe-rs), PROBE_RS_CHIP (default STM32H753ZITx),
# BENCH_ELF (default ./elf), BENCH_SETTLE, BENCH_RESULTS. Needs bash, coreutils and probe-rs 0.32 (RUL-12: no other).
set -uo pipefail
export LC_ALL=C
here=$(cd "$(dirname "$0")" && pwd)
ROWS=$here/rows.tsv
SUMS=$here/SHA256SUMS
ELFDIR=${BENCH_ELF:-$here/elf}
OUT=${BENCH_RESULTS:-$here}
SETTLE=${BENCH_SETTLE:-3}
# Each ELF's boot word: address and BOOT_MAGIC. Every firmware links `.aethelgard_boot` first in RAM, at 0x20000000
# (the generated firmware/link.x), and writes 0x2100B007 there last (aethelgard-svd-hal board/firmware.rs:62); 3304's
# B2-01 predicts the same word, and the TXTF fix's ELF and its control write it too (spike/3310/TXTFC-PREDICTIONS.md,
# CONTROL-PREDICTIONS.md).
declare -A BOOT=([sentinel-02-bench.elf]="0x20000000 0x2100b007" [sentinel-01-minimal.elf]="0x20000000 0x2100b007"
  [sentinel-02-bench-txtfc.elf]="0x20000000 0x2100b007" [sentinel-02-bench-main.elf]="0x20000000 0x2100b007")
. "$here/probe.sh"
die() { echo "run.sh: $*" >&2; exit 2; }

[ -r "$ROWS" ] || die "no $ROWS"
mapfile -t ALL < <(tail -n +2 "$ROWS")
row_ids() { printf '%s\n' "${ALL[@]}" | cut -f1; }
# Lookups are arrays, never `... | grep -q` under pipefail: grep -q exits at its first match, the writer can die of
# SIGPIPE, and the pipeline then reads false (a row of the self-test's first full run went missing so).
declare -A KNOWN PICKED
for r in "${ALL[@]}"; do KNOWN[${r%%$'\t'*}]=1; done
case ${1:-} in
  --list) row_ids; exit 0 ;;
  --all-unattended) [ $# -eq 1 ] || die "--all-unattended takes nothing else"; mapfile -t PICK < <(row_ids) ;;
  ''|-*) die "usage: run.sh --all-unattended | run.sh ROW... | run.sh --list" ;;
  *) PICK=("$@"); for id in "${PICK[@]}"; do [ -n "${KNOWN[$id]+x}" ] || die "no row $id in rows.tsv"; done ;;
esac
for id in "${PICK[@]}"; do PICKED[$id]=1; done
command -v "$PROBE" >/dev/null 2>&1 || die "no probe-rs ($PROBE)"
[ -r "$SUMS" ] || die "no $SUMS"

# The flash path this probe-rs offers, read from its own help (never assumed).
help=$("$PROBE" download --help </dev/null 2>/dev/null)
if grep -qE -- '(^|[[:space:]])--verify([[:space:],]|$)' <<< "$help"; then
  FLASH="download --verify"
elif "$PROBE" verify --help </dev/null >/dev/null 2>&1; then
  FLASH="download, then verify"
else
  FLASH="download (this probe-rs offers no verify)"
fi
[ -f "$here/bor.done" ] && BOR=programmed || BOR=unprogrammed

stamp=$(date -u +%Y%m%dT%H%M%SZ)
results=$OUT/results-$stamp.md
main() {
idc=$(read_word 0x5C001000) || idc="unread ($(err))"
optsr=$(read_word 0x5200201C) || optsr="unread ($(err))"
echo "# AET-WO-3310 bench run, $stamp"
echo
echo "- probe-rs: $("$PROBE" --version </dev/null 2>/dev/null | head -n 1) ($PROBE); chip $CHIP; flash: $FLASH"
echo "- DBGMCU_IDC: $idc; FLASH_OPTSR_CUR: $optsr; bor.sh: $BOR$([ "$BOR" = programmed ] && echo " ($(head -n 1 "$here/bor.done"))")"
echo "- kit: $(cat "$here/KIT-COMMIT" 2>/dev/null || echo 'no KIT-COMMIT'); rows: $(sha256sum "$ROWS" | cut -c1-16)…; settle ${SETTLE} s"
echo
echo "| Row | Register | Address | Mask | Expected | Bench (raw) | Bench & mask | Verdict | Note |"
echo "|---|---|---|---|---|---|---|---|---|"
bad=0

# group ELF: flash, reset, settle, read, judge every picked row of that ELF (and its boot-word row, as the gate).
group() {
  local elf=$1 path=$ELFDIR/$1 want have note= gate r f addr ex baddr= magic=
  read -r baddr magic <<< "${BOOT[$elf]:-}"
  [ -n "$baddr" ] && gate=agree || gate="no boot word known for $elf"
  local -A word
  local -a rows=()
  for r in "${ALL[@]}"; do
    IFS=$'\t' read -r -a f <<< "$r"
    [ "${f[1]}" = "$elf" ] || continue
    [ -n "${PICKED[${f[0]}]+x}" ] && rows+=("$r")
  done
  want=$(awk -v e="$elf" '$2 == e { print $1 }' "$SUMS")
  if [ -z "$want" ]; then note="no sha256 for $elf in SHA256SUMS"
  elif [ ! -r "$path" ]; then note="no ELF at $path"
  elif have=$(sha256sum "$path" | cut -d' ' -f1); [ "$have" != "$want" ]; then note="refused: $elf sha256 ${have:0:12}… is not SHA256SUMS' ${want:0:12}…"
  elif [ "$FLASH" = "download --verify" ]; then probe 180 download --verify --disable-progressbars "$path" >/dev/null || note="probe-rs download --verify failed: $(err)"
  else probe 180 download --disable-progressbars "$path" >/dev/null || note="probe-rs download failed: $(err)"
    [ -z "$note" ] && [ "$FLASH" = "download, then verify" ] && { probe 180 verify --disable-progressbars "$path" >/dev/null || note="probe-rs verify failed: $(err)"; }
  fi
  [ -z "$note" ] && { probe 30 reset >/dev/null || note="probe-rs reset failed: $(err)"; }
  [ -z "$note" ] && sleep "$SETTLE"
  if [ -z "$note" ]; then
    for r in "${rows[@]}"; do
      IFS=$'\t' read -r -a f <<< "$r"; addr=${f[4]}
      [ -n "${word[$addr]+x}" ] || word[$addr]=$(read_word "$addr") || word[$addr]="unread: $(err)"
    done
    if [ -n "$baddr" ]; then
      [ -n "${word[$baddr]+x}" ] || word[$baddr]=$(read_word "$baddr") || word[$baddr]="unread: $(err)"
      ex=${word[$baddr]}
      [[ $ex =~ ^0x[0-9a-f]{8}$ ]] && [ $((ex)) -eq $((magic)) ] || gate="boot word ${ex} is not ${magic}"
    fi
  fi
  for r in "${rows[@]}"; do
    IFS=$'\t' read -r -a f <<< "$r"
    judge "$note" "$gate" "${word[${f[4]}]:-}" "${f[@]}"
  done
}
# judge GROUP_NOTE GATE RAW id elf source register address mask expected kind pre in120 note
judge() {
  local gnote=$1 gate=$2 raw=$3 id=$4 reg=$7 addr=$8 mask=$9 ex=${10} kind=${11} pre=${12} masked=- v note
  if [ -n "$gnote" ]; then v=unclear; note=$gnote
  elif ! [[ $raw =~ ^0x[0-9a-f]{8}$ ]]; then v=unclear; note="no word read (${raw#unread: })"
  else
    [ "$kind" = judge ] && masked=$(printf '0x%08x' $((raw & mask)))
    if [ "$kind" = record ]; then v=record; note="not predicted on silicon; recorded"
    elif [ "$gate" != agree ] && [ "$addr" != "$baddr" ]; then v=unclear; note="not judged: $gate"
    elif [ "$pre" = bor-programmed ] && [ "$BOR" != programmed ]; then v=unclear; note="not judged: needs BOR_LEV programmed by bor.sh first"
    elif [ "$pre" = bor-unprogrammed ] && [ "$BOR" = programmed ]; then v=unclear; note="not judged: predicts the part as delivered, and bor.sh has run"
    elif [ $((raw & mask)) -eq $((ex)) ]; then v=agree; note=
    else v=disagree; note="differs in $(printf '0x%08x' $(((raw & mask) ^ ex)))"
    fi
  fi
  [ "$v" = agree ] || [ "$v" = record ] || bad=1
  printf '| %s | %s | `%s` | `%s` | `%s` | `%s` | `%s` | %s | %s |\n' "$id" "$reg" "$addr" "$mask" "$ex" "${raw:--}" "$masked" "$v" "$note"
}

mapfile -t ELFS < <(for id in "${PICK[@]}"; do printf '%s\n' "${ALL[@]}" | awk -F'\t' -v i="$id" '$1 == i { print $2 }'; done | awk '!s[$0]++')
for e in "${ELFS[@]}"; do group "$e"; done
echo
echo "Results: $results"
return $bad
}
main | tee "$results"
exit "${PIPESTATUS[0]}"
