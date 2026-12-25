#!/usr/bin/env bash
# AET-WO-3310 (3): program BOR_LEV to 11 (brown-out level 3, the reference's mcu.bor_level) by FAB-NOTES' procedure
# (fab/sentinel-01-bench/package/FAB-NOTES.md, "Brown-out level"; RM0433 Rev 9 §4.4.3 pp. 174-175, §4.5.1, §4.9.7-
# 4.9.8 pp. 210-212). Option bytes outlive every reset and a wrong word can lock the part, so each step is guarded:
#   1. refuse a second run unless --again (bor.done beside this script records the first);
#   2. read FLASH_OPTSR_CUR; refuse unless it reads RDP 0xAA (level 0), OPT_BUSY 0 and OPTCHANGEERR 0. If BOR_LEV
#      already reads 11, change nothing;
#   3. refuse unless FLASH_OPTCR reads locked, as after reset (OPTLOCK 1, no other writable bit set);
#   4. refuse unless every other option register's _PRG equals its _CUR: OPTSTART programs every one that differs
#      (§4.4.3), and this script changes only BOR_LEV;
#   5. the two option keys to FLASH_OPTKEYR, one call each; refuse unless OPTCR then reads unlocked;
#   6. FLASH_OPTSR_PRG <- the word read in step 2 with bits 3:2 set and every other bit as read (read-modify-write of
#      the word as read, AET-WO-4230 Q-J); refuse unless it reads back exactly that word;
#   7. OPTSTART (OPTCR <- 0x2: MER, OPTCHANGEERRIE and the reserved bits 0, §4.9.7); poll OPT_BUSY to 0 (10 s);
#   8. OPTLOCK (OPTCR <- 0x1); read OPTSR_CUR and OPTCR; print both OPTSR words.
# A refusal after step 5 sets OPTLOCK again, and so does any other way out from step 5 on: an EXIT trap armed before
# the first key relocks once, whatever ends the run (#519 review, 2026-12-25T06:05Z). Every value read must be a word,
# 0x and eight hex digits, or the read fails, so no failed read reaches arithmetic. Exit 0: BOR_LEV reads 11 and no
# other bit of OPTSR_CUR moved (or it read 11 already); 1: the change ran and the read-back is wrong; 2: refused
# before OPTSTART; 3: as 0, but OPTCR does not read locked afterwards. Every read and write is printed, and copied
# to bor-<UTC>.log beside this script.
#
#   bor.sh [--again]
# Environment as run.sh's (PROBE_RS, PROBE_RS_CHIP). Bash, coreutils and probe-rs 0.32 only (RUL-12).
set -uo pipefail
export LC_ALL=C
here=$(cd "$(dirname "$0")" && pwd)
DONE=$here/bor.done
. "$here/probe.sh"

OPTKEYR=0x52002008 OPTCR=0x52002018 OPTSR_CUR=0x5200201C OPTSR_PRG=0x52002020
# _CUR and _PRG pairs other than OPTSR (RM0433 Table 18, offsets from FLASH 0x52002000): PRAR, SCAR, WPSN, BOOT
# (bank 1), PRAR, SCAR, WPSN (bank 2).
PAIRS="0x52002028:0x5200202C 0x52002030:0x52002034 0x52002038:0x5200203C 0x52002040:0x52002044
0x52002128:0x5200212C 0x52002130:0x52002134 0x52002138:0x5200213C"

again=0
case $#:${1:-} in 0:) ;; 1:--again) again=1 ;; *) echo "usage: bor.sh [--again]" >&2; exit 2 ;; esac
if [ -f "$DONE" ] && [ $again = 0 ]; then
  echo "bor.sh: refused: it ran already ($(head -n 1 "$DONE")); pass --again to run it once more" >&2; exit 2
fi

main() {
  local cur optcr pair c p want prg busy after optcr2 i
  say() { echo "bor.sh: $*"; }
  # A read's messages go to stderr: only the word itself is ever captured.
  rd() {
    local v
    v=$(read_word "$1") || { say "read $1 failed: $(err)" >&2; return 1; }
    # belt-and-suspenders: read_word prints only 0x%08x; this keeps any other text out of the arithmetic even so.
    [[ $v =~ ^0x[0-9a-f]{8}$ ]] || { say "read $1 gave \"$v\", not a word" >&2; return 1; }
    say "read  $1 = $v" >&2; echo "$v"
  }
  wr() { write_word "$1" "$2" || { say "write $1 <- $2 failed: $(err)"; return 1; }; say "write $1 <- $2"; }
  # Disarms the trap first, so OPTLOCK is written once on every path from step 5 on.
  relock() { trap - EXIT; wr $OPTCR 0x00000001 || true; }
  refuse() { say "refused: $*"; return 2; }

  say "$(date -u +%Y-%m-%dT%H:%M:%SZ), probe-rs $("$PROBE" --version </dev/null 2>/dev/null | head -n 1), chip $CHIP"
  cur=$(rd $OPTSR_CUR) || refuse "FLASH_OPTSR_CUR not read" || return
  [ $(((cur >> 8) & 0xff)) -eq $((0xaa)) ] || refuse "RDP reads $(printf '0x%02x' $(((cur >> 8) & 0xff))), not 0xAA (level 0)" || return
  [ $((cur & 0x1)) -eq 0 ] || refuse "OPT_BUSY reads 1: an option change is under way" || return
  [ $((cur & 0x40000000)) -eq 0 ] || refuse "OPTCHANGEERR reads 1: an earlier change failed" || return
  if [ $(((cur >> 2) & 3)) -eq 3 ]; then
    say "BOR_LEV already reads 11 in $cur: nothing to change"
    printf '%s already 11, nothing written: OPTSR_CUR %s\n' "$(date -u +%Y-%m-%dT%H:%MZ)" "$cur" > "$DONE"
    return 0
  fi
  optcr=$(rd $OPTCR) || refuse "FLASH_OPTCR not read" || return
  [ $((optcr & 0x7fffffff)) -eq 1 ] || refuse "FLASH_OPTCR reads $optcr, not locked as after reset" || return
  for pair in $PAIRS; do
    c=$(rd "${pair%%:*}") && p=$(rd "${pair##*:}") || refuse "option register $pair not read" || return
    [ "$c" = "$p" ] || refuse "_PRG ${pair##*:} reads $p, _CUR ${pair%%:*} reads $c: OPTSTART would program it too" || return
  done
  want=$(printf '0x%08x' $(((cur & ~0xc) | 0xc)))
  say "to write: OPTSR_PRG $want (OPTSR_CUR $cur with BOR_LEV 11)"
  trap relock EXIT
  wr $OPTKEYR 0x08192A3B && wr $OPTKEYR 0x4C5D6E7F || { relock; return 2; }
  optcr=$(rd $OPTCR) || { relock; refuse "FLASH_OPTCR not read after the keys"; return; }
  [ $((optcr & 1)) -eq 0 ] || { relock; refuse "FLASH_OPTCR reads $optcr after the keys: still locked"; return; }
  for pair in $PAIRS; do  # unlocked now; nothing may have moved since step 4
    c=$(rd "${pair%%:*}") && p=$(rd "${pair##*:}") && [ "$c" = "$p" ] || { relock; refuse "$pair: _PRG ${p:-?} is not _CUR ${c:-?}"; return; }
  done
  wr $OPTSR_PRG "$want" || { relock; return 2; }
  prg=$(rd $OPTSR_PRG) || { relock; refuse "FLASH_OPTSR_PRG not read back"; return; }
  [ "$prg" = "$want" ] || { relock; refuse "FLASH_OPTSR_PRG reads $prg, not $want"; return; }
  # The marker goes down before OPTSTART: a probe error, a timeout or a lost link from here on still blocks a rerun.
  printf '%s OPTSTART issued, before %s, no read-back yet\n' "$(date -u +%Y-%m-%dT%H:%MZ)" "$cur" > "$DONE"
  wr $OPTCR 0x00000002 || { relock; return 1; }
  for ((i = 0; i < 20; i++)); do
    busy=$(rd $OPTSR_CUR) && [ $((busy & 1)) -eq 0 ] && break
    sleep 0.5
  done
  [ -n "${busy:-}" ] && [ $((busy & 1)) -eq 0 ] || { say "OPT_BUSY did not clear in 10 s"; relock; return 1; }
  relock
  after=$(rd $OPTSR_CUR) || return 1
  optcr2=$(rd $OPTCR) || optcr2=unread
  say "OPTSR_CUR before $cur, after $after"
  printf '%s before %s after %s\n' "$(date -u +%Y-%m-%dT%H:%MZ)" "$cur" "$after" > "$DONE"
  if [ $(((after >> 2) & 3)) -ne 3 ] || [ $((after & ~0xd)) -ne $((cur & ~0xd)) ]; then
    say "the read-back is wrong: BOR_LEV $((((after >> 2) & 3))), or a bit other than BOR_LEV and OPT_BUSY moved"; return 1
  fi
  [ "$optcr2" != unread ] && [ $((optcr2 & 1)) -eq 1 ] || { say "FLASH_OPTCR reads $optcr2 after OPTLOCK: not locked"; return 3; }
  say "done: BOR_LEV reads 11"
}
main 2>&1 | tee "$here/bor-$(date -u +%Y%m%dT%H%M%SZ).log"
exit "${PIPESTATUS[0]}"
