#!/usr/bin/env bash
# AET-WO-1910 D5 (a), ruled on PR #233 (comment 6999515740): the `gates` job's tests, on the host, with every test target
# but those ci/tools-only.tsv names, which run in the `tools` job alone. Bash and jq only (RUL-12).
#
#   gates.sh targets METADATA LIST   the `--test` names gates runs, one per line, from `cargo metadata` JSON; refuses by
#                                    name a LIST row that names no test target, one whose name is the test target of a
#                                    second package (a `--test NAME` would run both), and any target of a kind neither
#                                    job runs by these flags
#   gates.sh run                     build the examples (tier 1's stand-in tools are examples), then test the libraries,
#                                    binaries and every other test target by name, then the doctests, each command to its
#                                    end and the doctests after a red first command (AET-WO-4426); TMPDIR unset, the
#                                    tests' ANSWER lines printed after (AET-WO-1920 F4, F1)
set -euo pipefail
export LC_ALL=C
here=$(cd "$(dirname "$0")" && pwd)

die() { echo "gates: $*" >&2; exit 1; }
readable() { [ -r "$1" ] || die "cannot read $1"; }

targets() {
  local meta=$1 list=$2 all moved bad
  readable "$meta"; readable "$list"
  # package<TAB>kind<TAB>name for every target of every workspace package.
  all=$(jq -r '.packages[] | .name as $p | .targets[] | "\($p)\t\(.kind | join(","))\t\(.name)\t\(.test)"' "$meta") \
    || die "$meta is not cargo metadata"
  [ -n "$all" ] || die "$meta lists no targets"
  # A kind these flags do not run (a bench, say) would run in neither job by name.
  # So would an example with `test = true`: `cargo test` runs it, `--examples` here only builds it (adversarial L3).
  bad=$(awk -F'\t' '$2 !~ /^(lib|rlib|proc-macro|bin|test|example|custom-build)$/ || ($2 == "example" && $4 == "true") { print $1 " " $3 " (" $2 ($4 == "true" ? ", test = true" : "") ")" }' <<<"$all")
  [ -z "$bad" ] || die "a target of a kind gates.sh does not run: $bad"
  moved=$(awk -F'\t' '/^#/ || NF == 0 { next } NF != 2 { print "BAD " FNR; next } { print $1 "\t" $2 }' "$list")
  if grep -q '^BAD ' <<<"$moved"; then die "$list: want package<TAB>target, line $(grep '^BAD ' <<<"$moved" | head -1 | cut -d' ' -f2)"; fi
  awk -F'\t' -v moved="$moved" '
    BEGIN { n = split(moved, m, "\n"); for (i = 1; i <= n; i++) if (m[i] != "") want[m[i]] = 1 }
    $2 == "test" { have[$1 "\t" $3] = 1; owners[$3]++; name[$1 "\t" $3] = $3 }
    END {
      for (k in want) {
        if (!(k in have)) { split(k, kk, "\t"); print "gates: tools-only names no test target: " kk[1] " " kk[2] > "/dev/stderr"; failed = 1; continue }
        if (owners[name[k]] > 1) { print "gates: tools-only " name[k] " is a test target of " owners[name[k]] " packages; --test cannot tell them apart" > "/dev/stderr"; failed = 1 }
      }
      if (failed) exit 1
      for (k in have) if (!(k in want)) { split(k, kk, "\t"); run[kk[2]] = 1 }
      # Every test target either runs here by name or is named tools-only: the union is the list by
      # construction, and the kind check above refuses a target these flags would not run.
      for (r in run) print r
    }' <<<"$all" | sort
}

run() {
  local meta args=() t
  meta=$(mktemp); trap 'rm -f "$meta"' RETURN
  cargo metadata --no-deps --format-version 1 --locked >"$meta"
  mapfile -t names < <(targets "$meta" "$here/tools-only.tsv")
  [ "${#names[@]}" -gt 0 ] || die "no test target to run"
  for t in "${names[@]}"; do args+=(--test "$t"); done
  echo "gates: ${#names[@]} test targets by name; tools only: $(grep -cv '^#' "$here/tools-only.tsv")"
  # AET-WO-1920 F4: no test depends on the caller's TMPDIR. The CLI's scratch goes to its own private default for this
  # uid; a TMPDIR under /tmp (mode 1777) is refused ScratchUnsafe.
  unset TMPDIR
  # AET-WO-1920 F1: the tests' ANSWER lines go to this file (tests/common answer()), not into libtest's stream; printed
  # after the run, failed or not.
  AET_ANSWERS=$(mktemp); export AET_ANSWERS
  trap 'answers' EXIT
  cargo build --workspace --locked --examples
  # AET-WO-4426 item 3: every red in one push. Each command runs every target after a failed one, and the doctests run
  # after a failed first command; the step fails at the end.
  local status=0
  cargo test --workspace --locked --no-fail-fast --lib --bins "${args[@]}" || status=1
  cargo test --workspace --locked --no-fail-fast --doc || status=1
  [ "$status" -eq 0 ] || die "a test run failed (every target ran, --no-fail-fast; the failures are above)"
}

# The ANSWER lines the run wrote, after it.
answers() {
  echo "gates: the tests' ANSWER lines ($(grep -c . "$AET_ANSWERS" || true)):"
  cat "$AET_ANSWERS"
  rm -f "$AET_ANSWERS"
}

cmd=${1:?usage: gates.sh targets METADATA LIST | run}
shift
case $cmd in
  targets) targets "$@" ;;
  run) run ;;
  *) echo "usage: gates.sh targets METADATA LIST | run" >&2; exit 2 ;;
esac
