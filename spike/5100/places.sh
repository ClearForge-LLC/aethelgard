#!/usr/bin/env bash
# AET-WO-5100: the candidate scan (CLASSES.md §5). bash, rg and awk only (RUL-12). Reads; writes stdout only.
#
#   places.sh rust    one row per non-test Rust item (fn, const, static, struct, enum, type, impl, mod) whose own
#                     lines hold an ST token: path<TAB>line<TAB>kind<TAB>name<TAB>token-lines<TAB>in-code<TAB>in-literal<TAB>in-comment<TAB>tokens<TAB>last-line
#                     (a nested item's lines count to the innermost item; #[cfg(test)] modules and tests/ are skipped)
#   places.sh all     as rust, but every non-test item, flagged or not (the recall check, CLASSES.md amendment 2)
#   places.sh files   one row per non-Rust file outside test and output trees that holds an ST token:
#                     path<TAB>token-lines
#   places.sh tests   one row per test file or #[cfg(test)] module region holding ST tokens: path<TAB>token-lines
#   places.sh tokens  print the token pattern
set -euo pipefail
export LC_ALL=C
cd "$(git rev-parse --show-toplevel)"

# CLASSES.md §5 and amendment 1: case-insensitive, word-bounded; the crate names svd-hal and hwdef are not tokens.
TOK='\b(stm32[a-z0-9]*|h7[0-9a-z]*|rm0433|ds12117|es0392|an[0-9]{4}|rcc|moder|ospeedr|pupdr|afr[lh]?|bsrr|idr|odr|dmamux[0-9]*|exti|pwr|syscfg|bor_lev|vos[0-9]?|timingr|brr|af[0-9]{1,2}|p[a-k](1[0-5]|[0-9])|hse|hsi|csi|lse|pll[0-9]?[a-z]?|nucleo|chibios|hwdef|cmsis|svd|ldo|smps|bor|ft[a-z]?|tt[a-z]?|optsr|ccmr[12]?|ccer|bdtr|psc|0x5[0-9a-f]{7}|0x4[0-9a-f]{7})\b|\.repl\b'

# The same pattern for gawk, which spells a word boundary \y.
TOKY=${TOK//\\b/\\y}

RUST_ROOTS=(crates/*/src bridge/src models/renode/src)

rust() {
  local f
  rg --files -g '*.rs' "${RUST_ROOTS[@]}" | rg -v '(^|/)tests?\.rs$|/tests/' | sort | while read -r f; do
    h=$(rg -n -o -i -e "$TOK" "$f") || { [ "${ALL:-0}" = 1 ] || continue; h=0:none; }
    printf '%s\n' "$h" | TOKY="$TOKY" awk -v F="$f" '
      # strip(s): the line with every string, char literal and comment removed; LX (string, raw string with RH
      # hashes, block comment depth BC) carries across lines, so braces inside a literal never count.
      function strip(s,   out, k, n, ch, nx, m) {
        out = ""; n = length(s); k = 1
        while (k <= n) {
          ch = substr(s, k, 1); nx = substr(s, k + 1, 1)
          if (BC > 0) { if (ch == "*" && nx == "/") { BC--; k += 2; continue } if (ch == "/" && nx == "*") { BC++; k += 2; continue } k++; continue }
          if (LX == "s") { if (ch == "\\") { k += 2; continue } if (ch == "\"") LX = ""; k++; continue }
          if (LX == "r") { if (ch == "\"") { m = substr(s, k + 1, RH); if (m ~ ("^#{" RH "}$") || RH == 0) { LX = ""; k += 1 + RH; continue } } k++; continue }
          if (ch == "/" && nx == "/") break
          if (ch == "/" && nx == "*") { BC = 1; k += 2; continue }
          if (ch == "\"") { LX = "s"; k++; continue }
          if (ch == "r" && (nx == "\"" || nx == "#") && substr(s, k - 1, 1) !~ /[A-Za-z0-9_]/) {
            m = substr(s, k + 1); if (match(m, /^#*"/)) { RH = RLENGTH - 1; LX = "r"; k += 1 + RLENGTH; continue } }
          if (ch == "b" && nx == "\"" && substr(s, k - 1, 1) !~ /[A-Za-z0-9_]/) { LX = "s"; k += 2; continue }
          if (ch == "\x27") { m = substr(s, k); if (match(m, /^\x27(\\u\{[0-9a-fA-F]+\}|\\.|[^\\\x27])\x27/)) { k += RLENGTH; continue } }
          out = out ch; k++
        }
        return out
      }
      FNR == NR { i = index($0, ":"); n = substr($0, 1, i - 1); t = tolower(substr($0, i + 1)); if (index(" " H[n] " ", " " t " ") == 0) H[n] = H[n] " " t; next }
      FNR == 1 { depth = 0; sp = 0; skip = -1; pend_test = 0; LX = ""; BC = 0; RH = 0; PC = 0; PT = ""; pushed = 0 }
      {
        raw = $0; line = strip(raw)
        if (skip < 0 && raw ~ /^[ \t]*#\[cfg\(test\)\]/) { pend_test = 1; next }
        if (skip < 0 && pend_test && line ~ /^[ \t]*(pub(\([a-z]+\))? )?mod [A-Za-z_0-9]+/) { skip = depth }
        if (skip < 0 && pend_test && line !~ /^[ \t]*#/) { pend_test = 0 }
        if (skip < 0 && match(line, /^[ \t]*(pub(\([a-z:]+\))? )?(const |async |unsafe )*(fn|const|static|struct|enum|type|impl|mod|trait|macro_rules!)[ <]+[A-Za-z_0-9<>:, &]*/)) {
          h = substr(line, RSTART, RLENGTH); gsub(/^[ \t]+/, "", h)
          n = split(h, w, /[ <(]+/); kind = ""; name = ""
          for (i = 1; i <= n; i++) if (w[i] ~ /^(fn|const|static|struct|enum|type|impl|mod|trait|macro_rules!)$/) { kind = w[i]; name = w[i+1]; break }
          if (kind == "const" && name == "fn") { kind = "fn"; name = w[i+2] }
          if (kind != "") {
            sp++; K[sp] = kind; N[sp] = name; L[sp] = FNR; D[sp] = depth; O[sp] = 0
            C[sp] = PC; CC[sp] = 0; CM[sp] = PC; CL[sp] = 0; T[sp] = PT; PC = 0; PT = ""; pushed = 1
          }
        }
        # amendment 2: a comment or attribute line goes to a pending buffer, credited to the next item when one
        # starts before any other code line, else to the enclosing item.
        if (skip < 0) {
          lead = (!pushed && raw ~ /^[ \t]*(\/\/|#!?\[)/)
          if (!lead && !pushed && PC > 0 && line ~ /[^ \t]/ && sp > 0) { C[sp] += PC; CM[sp] += PC; T[sp] = T[sp] PT; PC = 0; PT = "" }
          if (FNR in H) {
            m = split(H[FNR], hw, " ")
            if (lead) { PC++; for (j = 1; j <= m; j++) if (index(" " PT " ", " " hw[j] " ") == 0) PT = PT " " hw[j] }
            else if (sp > 0) {
              for (j = 1; j <= m; j++) if (index(" " T[sp] " ", " " hw[j] " ") == 0) T[sp] = T[sp] " " hw[j]
              C[sp]++; if (tolower(line) ~ ENVIRON["TOKY"]) CC[sp]++; else if (raw ~ /^[ \t]*\/\//) CM[sp]++; else CL[sp]++
            }
          }
        }
        pushed = 0
        o = gsub(/\{/, "{", line); c = gsub(/\}/, "}", line); depth += o - c
        if (skip >= 0) { if (depth <= skip && (o + c) > 0) { skip = -1; pend_test = 0 }; next }
        while (sp > 0) {
          if (depth > D[sp]) O[sp] = 1
          closed = (O[sp] && depth <= D[sp]) || (!O[sp] && depth == D[sp] && line ~ /;[ \t]*$/)
          if (!closed) break
          # amendment 2: a bodiless `mod x;` declaration is not a place; ALL=1 prints every item (recall check).
          if ((C[sp] > 0 || ENVIRON["ALL"] == 1) && !(K[sp] == "mod" && !O[sp])) { tt = T[sp]; sub(/^ /, "", tt); printf "%s\t%d\t%s\t%s\t%d\t%d\t%d\t%d\t%s\t%d\n", F, L[sp], K[sp], N[sp], C[sp], CC[sp], CL[sp], CM[sp], tt, FNR }
          sp--
        }
      }' - "$f"
  done
}

files() {
  rg -c -i -e "$TOK" --glob '!*.rs' --glob '!**/tests/**' --glob '!**/fixtures/**' --glob '!**/target/**' \
     --glob '!examples/**' --glob '!boards/**' --glob '!fab/**' --glob '!scenarios/**' --glob '!ci/expect/**' \
     --glob '!docs/**' --glob '!spike/**' --glob '!*.md' --glob '!Cargo.lock' --glob '!**/kicad-10.0.7/**' \
     crates bridge models ci container .github | sort
}

tests() {
  rg -c -i -e "$TOK" -g '*.rs' crates bridge models | rg '(^|/)tests?(\.rs|/)' | sort
  # #[cfg(test)] regions inside src files are counted by `rust` as skipped; list their files for the tally.
  rg -l '#\[cfg\(test\)\]' -g '*.rs' crates/*/src bridge/src | sort | sed 's/$/\tcfg(test)/'
}

case ${1:-} in
  rust) rust ;;
  all) ALL=1 rust ;;
  files) files ;;
  tests) tests ;;
  tokens) echo "$TOK" ;;
  *) echo "usage: places.sh rust|files|tests|tokens" >&2; exit 2 ;;
esac
