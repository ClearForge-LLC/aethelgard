#!/bin/bash
# AET-WO-4421 (1) M5: spike/4417/sh/replay.sh (14357f4a) with two lines added ($MODEL, $AET4421_TRACE).
# AET-WO-4417 (1): replay one Renode invocation capture.sh took, inside the tools image (run by img.sh), --network none,
# in the CLI's environment (HOME and TMPDIR = the tool directory, the two DOTNET variables), without the CLI's sandbox,
# reaper or judge. Two modes:
#   stock    the captured argv and platform, unchanged (the baseline for wall and memory);
#   guarded  Tviburi v0.1.0 applied as tests/1301/replay-1301.sh's `accept` mode applies it (Tviburi 53478fa), with
#            these differences, each a consumer choice this spike measures:
#            - the overlay is the downloaded release's Tviburi.cs, after consumer-verify.sh passes on the tarball
#              against the pinned hash and /opt/renode (A1, A2), never one built from source;
#            - each restate .repl is Tviburi 53478fa's, held to its MANIFEST `source` line first (the tarball ships none);
#            - every guard's mode is $MODE (default enforcing, as a pass needs: A3), not the replay's recorded;
#            - spi1/spi2 only are retyped (B2: the release refuses any other SPI);
#            - SKIP ("timer dma"): leave those classes unrestated (option (a)); the DMAMUX restatement's routes then go
#              to the DMA the platform has (aethelgardDmaN if retype.rs declared it, else the stock dmaN);
#            - RETYPE=drop: remove retype.rs's block (the platform's tail from its `AET-WO-4412 D4` comment), keeping
#              TIM1's declared frequency, so the Tviburi timer and DMA guards take DShot;
#            - REVISION (default V), EXTERNAL, ADC_LEVELS as replay-1301's ACCEPT_* stand-ins; no USART DMA stand-in
#              (Aethelgard's platforms carry `ReceiveDmaRequest` since AET-WO-4400i).
# Then the records: tviburi-check (Tviburi 53478fa) naming every instance this run restated; witnessed.sh against the
# whole MANIFEST and against that list; every refusal by rule, register, pc.
# Usage: replay.sh CAP N stock|guarded TAG      writes /cache/rep/CAP-N-TAG/
set -u
cap=$1; n=$2; mode=$3; tag=$4
O=/cache/rep/$cap-$n-$tag; rm -rf "$O"; mkdir -p "$O"
M=/cache/rel/x/MANIFEST; TS=/cache/tvi-src
PIN=sha256:0b9fff7e499374d5687b98da1546cdd5c563608cc9c1a6f590aaf0e689676003
rm -rf /cache/scr/$cap; mkdir -p /cache/scr/$cap; cp -r /cache/cap/$cap/$n/scr/. /cache/scr/$cap/
# AET-WO-4421 (1) M5: the DMA model the capture loaded, replaced by $MODEL when set; its trace to $O/trace.txt.
m=$(find /cache/scr/$cap -name AethelgardSTM32DMA.cs); [ -z "${MODEL:-}" ] || cp "$MODEL" "$m"; sha256sum "$m" > "$O/model-run.sha256"
mapfile -d '' args < /cache/cap/$cap/$n/argv.bin
args=("${args[@]:1}")
d=""; for i in "${!args[@]}"; do [ "${args[$i]}" = "--config" ] && d=$(dirname "${args[$((i + 1))]}"); done
plat=$d/platform-booted.repl
SKIP=" ${SKIP:-} "; skip() { case $SKIP in *" $1 "*) return 0;; esac; return 1; }
want=$(awk '$1 == "restate" || $1 == "retype" {print $2, $3}' "$M")
if [ "$mode" = guarded ]; then
  R=/cache/run-rel; rm -rf "$R"; mkdir -p "$R"
  sh $TS/spike/2100/consumer-verify.sh /cache/rel/tviburi-release.tar "$PIN" /opt/renode > "$O/consumer-verify.txt" 2>&1 \
    || { echo "replay: consumer-verify failed" >&2; cat "$O/consumer-verify.txt" >&2; exit 3; }
  tar -xf /cache/rel/tviburi-release.tar -C "$R" Tviburi.cs
  for f in $TS/model/stm32h7-*-restate.repl; do
    h=$(sha256sum "$f" | cut -d' ' -f1)
    grep -qx "source $h ${f#$TS/}" "$M" || { echo "replay: ${f#$TS/} is not the MANIFEST's" >&2; exit 3; }
  done
  MD=${MODE:-enforcing}; RV=${REVISION:-V}
  if [ "${RETYPE:-keep}" = drop ]; then
    hz=$(awk '/^aethelgardTimer1: /{f=1} f && /^    frequency:/{print $2; exit}' "$plat")
    awk '/AET-WO-4412 D4/{exit} {print}' "$plat" > "$plat.new" && cat "$plat.new" > "$plat" && rm "$plat.new"
    [ -z "$hz" ] || printf 'timer1:\n    frequency: %s\n' "$hz" >> "$plat"
    # The motor observers' restated input routes (platform.rs emit_observers) name the model too.
    sed -i 's/\baethelgardTimer\([0-9]*\)@/timer\1@/g' "$plat"
  fi
  # The GPIO restatement names the timer guards' variables (TIM1/TIM8 alternate functions): under SKIP timer they go
  # to the platform's own timer, retype.rs's model where it declared one, else the stock entry.
  tv1=timer1; grep -q '^aethelgardTimer1: ' "$plat" && tv1=aethelgardTimer1
  tv8=timer8; grep -q '^aethelgardTimer8: ' "$plat" && tv8=aethelgardTimer8
  gpio_restate() { if skip timer; then sed "s/\btviburiTimer1\b/$tv1/g; s/\btviburiTimer8\b/$tv8/g" "$1"; else cat "$1"; fi; }
  # spi1/spi2 retyped onto the guard (B2), with the mode.
  sed -i 's/^\(spi[12]\): SPI\.STM32H7_SPI @ {/\1: Tviburi.GuardedSTM32H7_SPI @ {/' "$plat"
  awk -v m="$MD" '{print} /^spi[12]: Tviburi\.GuardedSTM32H7_SPI @ \{/{s=1} s && /^    }$/{print "    mode: \"" m "\""; s=0}' "$plat" > "$plat.new" && cat "$plat.new" > "$plat" && rm "$plat.new"
  # RCC (B1, B3): registrations onto tviburiRcc, the untyped `rcc:` properties moved onto it.
  sed -i 's/^\( *\)rcc RegistrationPeripheralAlias/\1tviburiRcc RegistrationPeripheralAlias/' "$plat"
  props=$(awk '/^rcc:$/{f=1; next} f && /^ /{print; next} {f=0}' "$plat")
  awk '/^rcc:$/{f=1; next} f && /^ /{next} {f=0; print}' "$plat" > "$plat.new" && cat "$plat.new" > "$plat" && rm "$plat.new"
  # The RCC restatement re-registers every stock entry on tviburiRcc (`timer1: @ { sysbus …; tviburiRcc … }`): for a
  # name the platform cancels itself (retype.rs's `timer1: @none`), that update would declare the stock model again over
  # the platform's own (E39), so it is left out: the platform's model already registers on tviburiRcc (above).
  cancelled=$(sed -n 's/^\([A-Za-z0-9_]*\): @none$/\1/p' "$plat" | tr '\n' ' ')
  awk -v c=" $cancelled " '/^[A-Za-z0-9_]+: @ \{$/ { n = $1; sub(/:$/, "", n); if (index(c, " " n " ")) { s = 1; next } }
    s { if ($0 ~ /^    }$/) s = 0; next } { print }' $TS/model/stm32h7-rcc-restate.repl > "$O/rcc-restate.repl"
  echo "$cancelled" > "$O/rcc-skipped.txt"
  # C1: HSE (Hz), the board's crystal, on the guard's entry (never on the cancelled `rcc:`).
  if [ -n "${HSE:-}" ]; then props=$( [ -n "$props" ] && printf '%s\n' "$props"; printf '    hseFrequency: %s' "$HSE"); fi
  { echo; cat "$O/rcc-restate.repl"; printf '\ntviburiRcc:\n    mode: "%s"\n' "$MD"; [ -n "$props" ] && printf '%s\n' "$props"; echo; } >> "$plat"
  printf '%s\n' "$props" > "$O/moved-rcc.txt"
  # GPIO (B1): untyped `gpioPortX:` blocks moved after the restatement; `@`/`->` references repointed.
  awk '/^gpioPort[A-K]:$/{f=1; sub(/gpioPort/, "tviburiGpio"); print; next} f && /^ /{print; next} {f=0}' "$plat" > "$O/moved-gpio.txt"
  awk '/^gpioPort[A-K]:$/{f=1; next} f && /^ /{next} {f=0; print}' "$plat" > "$plat.new" && cat "$plat.new" > "$plat" && rm "$plat.new"
  sed -i 's/@ gpioPort\([A-K]\)/@ tviburiGpio\1/; s/-> gpioPort\([A-K]\)/-> tviburiGpio\1/g' "$plat"
  { echo; gpio_restate $TS/model/stm32h7-gpio-restate.repl; echo
    for x in A B C D E F G H I J K; do
      printf 'tviburiGpio%s:\n    mode: "%s"\n    package: "LQFP144"\n' $x "$MD"
      e=$(printf '%s\n' ${EXTERNAL:-} | grep "^P$x" | tr '\n' ' ' | sed 's/ $//')
      [ -z "$e" ] || printf '    external: "%s"\n' "$e"
      echo
    done
    cat "$O/moved-gpio.txt"; } >> "$plat"
  if ! skip timer; then
    awk '/^timer[18]:$/{f=1; sub(/timer/, "tviburiTimer"); print; next} f && /^ /{print; next} {f=0}' "$plat" > "$O/moved-timer.txt"
    awk '/^timer[18]:$/{f=1; next} f && /^ /{next} {f=0; print}' "$plat" > "$plat.new" && cat "$plat.new" > "$plat" && rm "$plat.new"
    sed -i 's/\btimer\([18]\)@/tviburiTimer\1@/g' "$plat"
    { echo; cat $TS/model/stm32h7-timer-restate.repl; echo
      printf 'tviburiTimer1:\n    mode: "%s"\n\ntviburiTimer8:\n    mode: "%s"\n\n' "$MD" "$MD"
      cat "$O/moved-timer.txt"; } >> "$plat"
  fi
  if ! skip dma; then
    { echo; cat $TS/model/stm32h7-dma-restate.repl; echo
      printf 'tviburiDma1:\n    mode: "%s"\n\ntviburiDma2:\n    mode: "%s"\n\n' "$MD" "$MD"; } >> "$plat"
  fi
  # Flash (C6): the untyped block's OPTSR_PRG word becomes `optionBytes`; the block is dropped (E29).
  awk '/^flashController:$/{f=1; print; next} f && /^ /{print; next} {f=0}' "$plat" > "$O/moved-flash.txt"
  ob=$(awk '$1 == "WriteDoubleWord" && $2 == "0x20" {print $3}' "$O/moved-flash.txt" | tail -n 1)
  awk '/^flashController:$/{f=1; next} f && /^ /{next} {f=0; print}' "$plat" > "$plat.new" && cat "$plat.new" > "$plat" && rm "$plat.new"
  { echo; cat $TS/model/stm32h7-flash-restate.repl; echo
    printf 'tviburiFlash:\n    mode: "%s"\n' "$MD"; [ -z "$ob" ] || printf '    optionBytes: %s\n' "$ob"; echo; } >> "$plat"
  # USART (B1, B4): untyped `usartN:` blocks moved onto the guard's variable.
  if ! skip usart; then
  awk '/^(usart[1236]|uart[4578]):$/{f=1; sub(/^u/, "tviburiU"); print; next} f && /^ /{print; next} {f=0}' "$plat" > "$O/moved-usart.txt"
  awk '/^(usart[1236]|uart[4578]):$/{f=1; next} f && /^ /{next} {f=0; print}' "$plat" > "$plat.new" && cat "$plat.new" > "$plat" && rm "$plat.new"
  { echo; cat $TS/model/stm32h7-usart-restate.repl; echo
    for u in usart1 usart2 usart3 uart4 uart5 usart6 uart7 uart8; do printf 'tviburiU%s:\n    mode: "%s"\n\n' "${u#u}" "$MD"; done
    cat "$O/moved-usart.txt"; } >> "$plat"
  fi
  # I2C (B5): sensors repointed onto the guard's variable.
  grep -n '@ i2c[123]\b' "$plat" > "$O/repointed-i2c.txt" || true
  sed -i 's/@ i2c\([123]\)\b/@ tviburiI2c\1/' "$plat"
  { echo; cat $TS/model/stm32h7-i2c-restate.repl; echo
    for k in 1 2 3; do printf 'tviburiI2c%s:\n    mode: "%s"\n\n' $k "$MD"; done; } >> "$plat"
  # ADC (C2, C3): the revision and any declared levels.
  { echo; cat $TS/model/stm32h7-adc-restate.repl; echo
    for a in adcM1S2:tviburiAdc12 adc3:tviburiAdc3; do
      printf '%s:\n    mode: "%s"\n    revision: "%s"\n' "${a#*:}" "$MD" "$RV"
      lv=$(printf '%s\n' ${ADC_LEVELS:-} | sed -n "s/^${a%%:*}://p" | tr '\n' ' ' | sed 's/ $//')
      [ -z "$lv" ] || printf '    levels: "%s"\n' "$lv"
      echo
    done; } >> "$plat"
  # DMAMUX1 (B7): every `-> dmamux1@N` repointed; under SKIP dma its routes go to the platform's own DMA.
  if ! skip dmamux; then
  sed -i 's/-> dmamux1@/-> tviburiDmamux1@/g' "$plat"
  if skip dma; then
    dv=dma; grep -q '^aethelgardDma1: ' "$plat" && dv=aethelgardDma
    sed "s/tviburiDma\([12]\)/$dv\1/g" $TS/model/stm32h7-dmamux-restate.repl > "$O/dmamux-restate.repl"
    # A `dmaN:` untyped block naming the stock entry carries no constructor property, so `dmamux` goes on it as an update.
  else
    cp $TS/model/stm32h7-dmamux-restate.repl "$O/dmamux-restate.repl"
  fi
  { echo; cat "$O/dmamux-restate.repl"; echo; printf 'tviburiDmamux1:\n    mode: "%s"\n\n' "$MD"; } >> "$plat"
  fi
  # PWR (B8): the platform's own untyped `pwr:` script dropped, the guard restated with its revision.
  awk -v t="'''" '/^pwr:$/ { f = 1; q = 0; next }
    f && q { if (index($0, t)) q = 0; next }
    f && index($0, t) { if (gsub(t, "&") % 2) q = 1; next }
    f && /^[ \t]/ { next }
    { f = 0; print }' "$plat" > "$plat.new" && cat "$plat.new" > "$plat" && rm "$plat.new"
  { echo; cat $TS/model/stm32h7-pwr-restate.repl; echo; printf 'tviburiPwr:\n    mode: "%s"\n    revision: "%s"\n\n' "$MD" "$RV"; } >> "$plat"
  for i in "${!args[@]}"; do
    [ "${args[$i]}" = "-e" ] && args[$((i + 1))]=${args[$((i + 1))]/'mach create; '/"include @$R/Tviburi.cs; mach create; "}
  done
  want=$(printf '%s\n' "$want" | while read -r cls inst; do
    case $cls in Timers.STM32_Timer) skip timer && continue;; DMA.STM32DMA) skip dma && continue;;
      UART.STM32F7_USART) skip usart && continue;; Miscellaneous.STM32_DMAMUX) skip dmamux && continue;; esac
    # A `retype` instance is guarded only where the platform declares it (spi2 on a board with one SPI is stock).
    if [ "$cls" = SPI.STM32H7_SPI ] && ! grep -q "^$inst: Tviburi\.GuardedSTM32H7_SPI @" "$plat"; then continue; fi
    echo "$cls $inst"; done)
fi
# PACED: a diagnostic only, retype.rs's DMA models' pacedRequests replaced (e.g. "15,41"); such a run is named so.
[ -z "${PACED:-}" ] || sed -i "s/^    pacedRequests: \".*\"$/    pacedRequests: \"$PACED\"/" "$plat"
# EXTRA: monitor commands for a diagnostic run only (e.g. access logs), before the ELF loads; such a run is named so.
if [ -n "${EXTRA:-}" ]; then
  for i in "${!args[@]}"; do
    [ "${args[$i]}" = "-e" ] && args[$((i + 1))]=${args[$((i + 1))]/'sysbus LoadELF'/"$EXTRA; sysbus LoadELF"}
  done
fi
printf '%s\n' "${args[@]}" > "$O/argv.txt"
cp "$plat" "$O/platform-booted.repl"
cd "$d"
# Renode's stdin as the CLI gives it (run.rs HELD_STDIN, HELD_STDIN_LINE): a held pipe carrying `quit\n`, never /dev/null,
# whose end Renode's console queues without bound (spike/4400j §2.3).
fifo=$O/stdin.fifo; rm -f "$fifo"; mkfifo "$fifo"
( printf 'quit\n'; exec sleep 100000 ) > "$fifo" &
spid=$!
start=$(date +%s.%N)
env -i HOME="$d" TMPDIR="$d" DOTNET_EnableDiagnostics=0 DOTNET_EnableWriteXorExecute=0 AET4421_TRACE="$O/trace.txt" /usr/local/bin/renode "${args[@]}" < "$fifo" > "$O/console.txt" 2>&1 &
pid=$!
peak=0
while kill -0 $pid 2>/dev/null; do
  s=0; for p in $(pgrep -f 'enode'); do r=$(awk '/^VmRSS:/{print $2}' /proc/$p/status 2>/dev/null); s=$((s + ${r:-0}))
    h=$(awk '/^VmHWM:/{print $2}' /proc/$p/status 2>/dev/null); [ "${h:-0}" -gt "${hwm:-0}" ] && hwm=$h; done
  [ $s -gt $peak ] && peak=$s
  sleep 0.1
done
wait $pid; rc=$?
cp -r "$d/capture-input" "$O/" 2>/dev/null
kill $spid 2>/dev/null; rm -f "$fifo"
wall=$(awk -v a=$start -v b=$(date +%s.%N) 'BEGIN{printf "%.2f", b-a}')
inst=$(printf '%s\n' "$want" | awk '{print $2}' | sort -u)
chk=-; wit=-; wsub=-
if [ "$mode" = guarded ]; then
  /cache/tvi-check-target/debug/tviburi-check "$PIN" "$O/console.txt" $inst > "$O/check.txt" 2>&1; chk=$?
  bash $TS/tests/1301/witnessed.sh "$O/console.txt" "$M" > "$O/witnessed-all.txt" 2>&1; wit=$?
  printf '%s\n' "$want" | awk '{print "restate", $1, $2}' > "$O/want.manifest"
  bash $TS/tests/1301/witnessed.sh "$O/console.txt" "$O/want.manifest" > "$O/witnessed-ran.txt" 2>&1; wsub=$?
fi
python3 -I - "$O/console.txt" > "$O/records.txt" <<'PY'
import json, re, sys, collections
refs = collections.Counter(); first = {}; kinds = collections.Counter(); ends = set(); wits = {}
for line in open(sys.argv[1], errors="replace"):
    line = line.strip("\r\n")
    m = re.search(r'\] \[([A-Z]+)\] ([A-Za-z0-9_]+): (\{"tviburi":.*)$', line)
    if not m:
        continue
    try:
        r = json.loads(m.group(3))
    except Exception:
        kinds["malformed"] += 1; continue
    k = r.get("tviburi"); kinds[k] += 1
    if k == "witness": wits[m.group(2)] = r.get("mode")
    if k == "end": ends.add(m.group(2))
    if k in ("refusal", "would-refuse"):
        key = (r.get("rule"), m.group(2), r.get("register"), r.get("condition"))
        refs[key] += 1
        first.setdefault(key, (line[:21], r.get("pc"), r.get("access")))
print("kinds", dict(kinds))
print("witness_modes", sorted(set(wits.values())), "witnesses", len(wits), "ends", len(ends))
for key, c in refs.most_common():
    print("refusal", c, key, "first", first[key])
PY
err=$(grep -c '\[ERROR\]' "$O/console.txt"); lerr=$(grep -c 'There was an error executing command\|Errors during compilation' "$O/console.txt")
echo "cap=$cap n=$n mode=$mode tag=$tag rc=$rc wall_s=$wall peak_tree_vmrss_kib=$peak vmhwm_kib=${hwm:-0} error_lines=$err load_errors=$lerr check=$chk witnessed_all=$wit witnessed_ran=$wsub instances=$(printf '%s\n' "$inst" | grep -c .) load=$(cut -d' ' -f1-3 /proc/loadavg)" | tee "$O/cost.txt"
head -3 "$O/records.txt"
