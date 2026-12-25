# AET-WO-3310: the probe-rs calls run.sh and bor.sh share; sourced, never run. Each call is `probe-rs CMD --chip CHIP
# ARGS...` with no tty (stdin /dev/null) and a time limit; its stderr is kept for the note. Bash and coreutils only.
CHIP=${PROBE_RS_CHIP:-STM32H753ZITx}
PROBE=${PROBE_RS:-probe-rs}
# A user install puts it in ~/.local/bin, which a non-interactive shell may not have on PATH (the bench, 2026-12-24).
command -v "$PROBE" >/dev/null 2>&1 || { [ -z "${PROBE_RS:-}" ] && [ -x "$HOME/.local/bin/probe-rs" ] && PROBE=$HOME/.local/bin/probe-rs; }
# With two probes attached and no PROBE_RS_PROBE, probe-rs 0.32 would prompt on stdin (common_options.rs L266-271);
# non-interactive, it fails with MultipleProbesFound instead, which the note prints. A dry run reads a mocked core
# (L279), whose words no verdict may come from.
export PROBE_RS_NON_INTERACTIVE=${PROBE_RS_NON_INTERACTIVE:-true}
case ${PROBE_RS_DRY_RUN:-} in '' | false | 0 | no | off) ;; *) echo "refused: PROBE_RS_DRY_RUN is set ($PROBE_RS_DRY_RUN)" >&2; exit 2 ;; esac
probe_err=$(mktemp) || exit 2
trap 'rm -f "$probe_err"' EXIT
# probe SECONDS CMD ARGS...
probe() { local t=$1 c=$2; shift 2; timeout "$t" "$PROBE" "$c" --chip "$CHIP" "$@" </dev/null 2>"$probe_err"; }
err() { tail -n 1 "$probe_err" 2>/dev/null | tr -d '\r|' | cut -c1-160; }
# read_word ADDRESS: prints the word as 0x%08x, or fails. probe-rs 0.32's default output is its hex table
# ("<address>: <word>", cmd/read.rs write_hex_table); a bare word is taken too. Exactly one such line, and an address
# prefix, when present, must be the one asked for.
read_word() {
  local out line a w
  out=$(probe 30 read b32 "$1" 1) || return 1
  # A refusal names what probe-rs printed, as the last line of its stderr, for the note.
  bad() { printf 'read printed "%s" (%s)\n' "$(printf '%s' "$out" | tr -d '\r' | tr '\n' ' ' | cut -c1-80)" "$1" >> "$probe_err"; return 1; }
  line=$(printf '%s\n' "$out" | tr -d '\r' | grep -E '^([0-9a-fA-F]{8}: )?[0-9a-fA-F]{8} *$') || { bad "no word"; return 1; }
  [ "$(printf '%s\n' "$line" | wc -l)" -eq 1 ] || { bad "more than one word"; return 1; }
  case $line in *:*) a=${line%%:*}; [ $((16#$a)) -eq $(($1)) ] || { bad "another address"; return 1; } ;; esac
  w=$(printf '%s' "$line" | awk '{ print $NF }')
  printf '0x%08x\n' $((16#$w))
}
# write_word ADDRESS WORD: one 32-bit word, one call (a list would go to the following addresses: cmd/write.rs).
write_word() { probe 30 write b32 "$1" "$2" >/dev/null; }
