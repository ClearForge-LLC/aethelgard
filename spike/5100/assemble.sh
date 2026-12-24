#!/usr/bin/env bash
# AET-WO-5100: build places.tsv from the committed lenses and decisions. bash and awk only (RUL-12). Writes stdout.
#
# Inputs, all under spike/5100/:
#   lens1/candidates.tsv   the scan's rows (id area path:line kind name n code lit comment tokens)
#   lens1/out-*.tsv        lens 1 (id path:line span class flag bug job what inv08 inv08_why)
#   lens2/l2out-*.tsv      lens 2 over every S, A and ? row (id class flag bug seam job what inv08 inv08_why)
#   lens2/l2out-r.tsv      lens 2 over the recall finds (id span class flag bug seam job what inv08 inv08_why)
#   lens2/l2-recall-in.tsv the recall finds' ids and places
#   decisions.tsv          the builder's ruling on every lens disagreement, then on the sample (id class reason);
#                          a later row for the same id overrides an earlier one
#   inv08.tsv              the builder's ruling on an inv08 cell read at source (id inv08 reason)
#
# A row's class: the builder's decision when the lenses disagree; else the lenses' common class; else lens 1's
# (an N or V row lens 1 did not flag, checked by the seeded sample, CLASSES amendment 3 (ii)). The answer cells of
# an S, A or D row come from its seam and HELD.md, never from a worker.
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")"

awk -F'\t' -v OFS='\t' '
  function crate(p) { if (p ~ /^crates\//) { split(p, x, "/"); sub(/^aethelgard-/, "", x[2]); return x[2] } split(p, x, "/"); return x[1] }
  # The area of a place the scan did not list (a recall find) or listed under two areas, by the area table of PREDICTIONS.md.
  function area(p) {
    if (p ~ /twin\/src\/tviburi\.rs|cli\/src\/tviburi\.rs|container\/TVIBURI|check-tviburi/) return "A6"
    if (p ~ /twin\/src\/(dshot|timer)\.rs/) return "A7"
    if (p ~ /aethelgard-twin|models\/renode/) return "A5"
    if (p ~ /svd-hal\/src\/board\/firmware\.rs|cli\/templates|cli\/src\/(firmware|generate)\.rs/) return "A3"
    if (p ~ /svd-hal\/data|container\/Dockerfile|IMAGE|engine\.Dockerfile/) return "A9"
    if (p ~ /aethelgard-svd-hal/) return "A2"
    if (p ~ /aethelgard-(hwdef|pincheck)|cli\/src\/(hwdef|renode|elf)|ardupilot/) return "A8"
    if (p ~ /aethelgard-ir/) return "A1"
    if (p ~ /aethelgard-(eda|kicad)/) return "A4"
    return "A11"
  }
  function span_lines(s,   a, b) { if (s !~ /^L[0-9]+-L?[0-9]+$/) return ""; split(s, a, "-"); b = a[2]; sub(/L/, "", a[1]); sub(/L/, "", b); return b - a[1] + 1 }
  function twin(w,   t) {
    t = tolower(w)
    if (t ~ /dmamux|dma/)        return "nrf52840: none: no DMA controller, EasyDMA inside each peripheral (nrf52840.repl L9, L13) | f405: STM32DMA x2, no DMAMUX (stm32f4.repl L155-L158)"
    if (t ~ /tim[0-9]|timer|psc|ccr|arr\b|dshot/) return "nrf52840: NRF52840_Timer x5, no PWM model (nrf52840.repl L60-L76) | f405: STM32_Timer, the same class (stm32f4.repl L177)"
    if (t ~ /usart|uart|serial|brr/) return "nrf52840: NRF52840_UART x2 (nrf52840.repl L8, L12) | f405: STM32_UART x5, a different model (stm32f4.repl L16-L28)"
    if (t ~ /i2c|timingr/)       return "nrf52840: NRF52840_I2C x2 (nrf52840.repl L42, L57) | f405: STM32F1_I2C x3, a different model (stm32f4.repl L143-L151)"
    if (t ~ /spi/)               return "nrf52840: NRF52840_SPI, spi2 only (nrf52840.repl L45) | f405: STM32SPI x3 (stm32f4.repl L130-L139)"
    if (t ~ /adc/)               return "nrf52840: none in nrf52840.repl | f405: none in stm32f4.repl"
    if (t ~ /rcc|hse|hsi|pll|clock|osc/) return "nrf52840: NRF_CLOCK, no RCC (nrf52840.repl L39) | f405: STM32F4_RCC (stm32f4.repl L173)"
    if (t ~ /pwr|vos|ldo|bor|supply/) return "nrf52840: none in nrf52840.repl | f405: STM32_PWR (stm32f4.repl L47)"
    if (t ~ /gpio|pin|moder|afr|pupdr|ospeedr|exti/) return "nrf52840: NRF52840_GPIO gpio0/gpio1 (nrf52840.repl L48, L50) | f405: STM32_GPIOPort, the same class (stm32f4.repl L67-L117)"
    return "nrf52840: platform nrf52840.repl held (sha256 84395ea2...); no matching fact in HELD.md | f405: stm32f4.repl held (sha256 a78bb20f...); no matching fact in HELD.md"
  }
  function answer(seam, what,   r) {
    if (seam == "eco")  return "none: no RP2350 target in the held ArduPilot fb773567 (HELD.md)\tnrf52840: none, as for the RP2350 | f405: ArduPilot STM32F405xx.py held (sha256 25aa1ea3...)"
    if (seam == "twin") return "not held: no RP2350 platform held; Renode ships none (PRIOR F7)\t" twin(what)
    return "not held (PRIOR G1)\tnrf52840: not held (PRIOR G2) | f405: not held (PRIOR G3)"
  }
  FILENAME ~ /candidates/ { A[$1] = $2; P[$1] = $3; K[$1] = $4; N[$1] = $5; TK[$1] = $10; next }
  FILENAME ~ /l2-recall-in/ { A[$1] = "R2"; P[$1] = $2; K[$1] = $4; N[$1] = $5; sub(/:$/, "", N[$1]); next }
  FILENAME ~ /lens1\/out-/ && FNR > 1 && $1 != "RECALL" && $1 != "R-A1-1" && $1 != "R-A1-2" {
    if (!($1 in P)) { P[$1] = $2; K[$1] = ($1 ~ /^X-/) ? "file" : "found"; N[$1] = "-"; split($1, x, "-"); A[$1] = x[2] }
    L1[$1] = $4; F1[$1] = $5; B1[$1] = $6; SP[$1] = $3; W1[$1] = $8; I1[$1] = $9; ids[++n] = $1; next }
  FILENAME ~ /l2out-r/ && FNR > 1 { L2[$1] = $3; F2[$1] = $4; B2[$1] = $5; S2[$1] = $6; W2[$1] = $8; I2[$1] = $9; SP[$1] = $2; ids[++n] = $1; next }
  FILENAME ~ /l2out-/ && FNR > 1 { L2[$1] = $2; F2[$1] = $3; B2[$1] = $4; S2[$1] = $5; W2[$1] = $7; I2[$1] = $8; next }
  FILENAME ~ /decisions/ && FNR > 1 { D[$1] = $2; DR[$1] = $3; next }
  FILENAME ~ /inv08/ && FNR > 1 { IV[$1] = $2; next }
  END {
    print "id", "area", "path:line", "span", "kind", "name", "class", "src", "flag", "seam", "what", "rp2350", "second", "lines", "crate", "inv08", "bug"
    for (i = 1; i <= n; i++) {
      id = ids[i]
      if (id in D) { c = D[id]; src = "decided" }
      else if ((id in L1) && (id in L2)) { c = L2[id]; src = (L1[id] == L2[id]) ? "agree" : "UNDECIDED" }
      else if (id in L2) { c = L2[id]; src = "lens2" }
      else { c = L1[id]; src = "lens1" }
      if (A[id] !~ /^A([0-9]|1[01])$/) A[id] = area(P[id])
      seam = (id in S2) ? S2[id] : ""
      if (c == "N" || c == "V") seam = "text"
      what = (id in W2) ? W2[id] : W1[id]
      flag = (id in L2) ? F2[id] : F1[id]
      inv = (id in IV) ? IV[id] : (id in L2) ? I2[id] : I1[id]
      bug = B1[id] B2[id]
      ans = (c == "S" || c == "A" || c == "D") ? answer(seam, what " " TK[id] " " N[id]) : "\t"
      print id, A[id], P[id], SP[id], K[id], N[id], c, src, flag, seam, what, ans, span_lines(SP[id]), crate(P[id]), inv, bug
    }
  }' lens1/candidates.tsv lens2/l2-recall-in.tsv lens1/out-*.tsv lens2/l2out-r.tsv lens2/l2out-[abc].tsv decisions.tsv inv08.tsv
