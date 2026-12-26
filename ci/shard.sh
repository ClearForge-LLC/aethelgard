#!/usr/bin/env bash
# AET-WO-1907: shard the `tools` job's tests. Bash and awk only (RUL-12); no Python.
#
# Entry: one line per listed test occurrence, `suite<TAB>binary<TAB>test`.
#   suite   `ws` (the workspace) or `bridge` (the analog bridge, outside it).
#   binary  what cargo printed after `Running`, e.g. `tests/board_tier2.rs`.
# A test NAME is the unit of assignment: `--exact` selects by name across every binary of a
# suite, so two binaries holding one name run it in the same shard, and the shard must see as
# many passes as there are occurrences. A shard file is `suite<TAB>name<TAB>occurrences`.
#
# Job steps (run from the repository root, inside the image; the cargo commands are the job's own):
#   shard.sh plan OUT       list every test, assign them to the shards (ci/SHARDS), run the guard
#   shard.sh run OUT K      run shard K's tests, every binary even after a red one (--no-fail-fast, AET-WO-4426), then
#                           check the passes against the assignment; the tests' ANSWER lines
#                           go to OUT/answers.log (AET_ANSWERS), printed after the tests (AET-WO-1920 F1)
# AET-WO-1911 §1.2, build once and test many (the cargo commands stay the shards' own; only where the build happens moves):
#   shard.sh build          the `tools-build` job, in the image with the network: every test binary the shards run
#   shard.sh pack DIR       on the runner: target/ (less incremental/) as DIR/target.tar.zst, and DIR/stamp binding it to
#                           this checkout's tree, container/IMAGE and the archive's sha256
#   shard.sh unpack DIR     on a shard's runner: refuse unless DIR/stamp names this checkout's tree, container/IMAGE and
#                           the archive's sha256; date every checked-out file and directory 2000-01-01 so cargo reads the
#                           build as fresh; extract. With every mtime the same, cargo cannot see content: the stamp's tree
#                           is the stale-binary guard.
#   plan and run refuse any `Compiling` line cargo prints before a test binary runs (compiled_in LOG): a shard compiles nothing.
# Pure functions over files, each refusing with a message and a nonzero exit (INV-06):
#   parse SUITE LOG                a `cargo test -- --list` log -> entries on stdout
#   assign N WEIGHTS ENTRIES OUTDIR [BASE0 [COLOCATE [LOCKED]]]
#                                  LPT assignment -> OUTDIR/shard-K.tsv
#   guard N ENTRIES OUTDIR         the shard lists are disjoint and their union is the list
#   names SHARDFILE SUITE          the names a shard runs in a suite, one per line
#   result K SHARDFILE WSLOG BRIDGELOG TIER2_RE [WEIGHTS [COLOCATE]]
#                                  over `run`'s stamped logs: passes equal the assignment; with WEIGHTS, no test
#                                  with no row ran past libtest's 60 s line (AET-WO-1910 P2) or took P3_SECONDS or
#                                  more by its stamps (AET-WO-1914 P3); prints the result line
#   heavy_unweighted LOG WEIGHTS COLOCATE
#                                  the tests P2 refuses, one per line
#   times STAMPEDLOG THREADS       each test's seconds by its stamps, `binary<TAB>test<TAB>seconds` (P3)
#   aggregate DIR N TIER2_MIN [WEIGHTS COLOCATE]
#                                  across the shards' artifacts: nothing missing, floor held, every unit within its row's
#                                  threshold (AET-WO-4426 item 4; the rows default to ci/'s)
#   times_units LOG THREADS COLOCATE LOCKED
#                                  what each weighed unit of a stamped log took (REFIT RULE 5): the shard's times.tsv
#   over TIMES WEIGHTS COLOCATE    the units past max(2 x row, row + 300 s)
#   refit DIR...                   the rows at their worst over green runs' artifacts, in place; `git diff` is the review
set -euo pipefail
export LC_ALL=C
here=$(cd "$(dirname "$0")" && pwd)
TAB=$(printf '\t')

# ci/test-weights.tsv holds CI seconds directly (AET-WO-1908): each test run alone on a GitHub
# runner in the pinned image. A test it does not list gets DEFAULT_WEIGHT, the measured mean of
# the 927 tests under 0.5 s (0.042 s), rounded up: stated, not hidden.
DEFAULT_WEIGHT=0.05
#
# REFIT RULE (AET-WO-1908 §8): refresh the weights when any tools-shard job passes 20 minutes, start to end,
# or when ONE SHARD IS PERSISTENTLY HEAVY (AET-WO-1916 D1, ruled 2026-11-23 06:35Z): over three runs of one plan (the same
# `planned` line for every shard), that shard's mean of ln(step / the run's median step) passes ln 1.25, where `step` is the
# shard's `shard.sh run` step, start to end. It replaced "the spread passes 6 minutes on two runs in a row", which fired on
# runner noise: a runner's speed moves every test it runs together (sd about 0.155 in ln), and on noise alone that clause fired
# with P 0.49-0.57 at a 744 s mean step. Modelled from seven runs (spike/1916/persist.py, measurement.md): on noise alone this
# clause fires with P 0.06-0.09; it catches a shard 20 % heavy with P 0.30-0.33, 30 % with P 0.61, 40 % with P 0.84-0.85.
#  1. In a throwaway commit on the PR, change `run` so each name runs in its own invocation:
#       RUSTC_BOOTSTRAP=1 cargo test ... -- -Z unstable-options --report-time --test-threads=1 --exact NAME
#     (RUSTC_BOOTSTRAP=1 lets the pinned stable toolchain take libtest's nightly-only flag; it makes
#     cargo rebuild once, a minute). Print each test's `ok <seconds>` with its name. A test that spawns
#     a tool can interleave its output with the result line: take the time from a later `ok <t>` line
#     and the name from the last `test NAME ...` line, never from one line.
#  2. Read the times from the job logs (`gh run view --job ID --log`), write `binary<TAB>test<TAB>seconds`
#     for every test of 0.5 s or more into ci/test-weights.tsv, and revert the commit. Never weigh a
#     test from a shared-process run: tests that take a lock (board_tier2) read as their queue time.
#  3. Set a binary whose tests overlap in ONE process (attribute_seeded) in ci/colocate.tsv to the
#     worst in-process wall time of the block over recent runs, not the sum of its alone times.
#  4. ci/SHARDS is 20 (AET-WO-1918 (3), ruled (i) 2026-11-25T06:37Z: every weight at its worst sample over seven runs and the
#     throwaway's alone pass; 20 is the count at which every unit but two blocks plans under 783 s, the test step a 20-minute
#     job leaves after the worst setup measured, 411 s; the two over it, against_fab_tier2 and four_layer_fab_tier2, are named
#     floors in AET-WO-1918 FEEDBACK §3). It was 12 (AET-WO-1911 §1.3, measured at 8, 12 and 16 shards, lone and three pull requests at once; ruled D1 by
#     the architect on the builders' bus, 2026-11-19 22:10 UTC, for PR #242; it replaces Scotty's 2026-11-14 "stays 8"). When
#     measured, before AET-WO-3303b's schedule split, the slowest shard from 11 up was one indivisible block (four_layer_fab_tier2,
#     about 1,400 s), so 16 bought no wall time over 12 (31.6 min lone against 31.4). After the split that block is 582 s and the
#     plan is balanced at every count (1911 FEEDBACK, F8), so whether 16 now pays is unmeasured. Each shard costs a job against the
#     account's ceiling (consistent with 60 concurrent jobs; GitHub does not report it). Change the count only from a new
#     measurement of the same kind. Rebalance with each block whole (ci/colocate.tsv), and check the plan
#     with `bash ci/shard.sh plan DIR`, which prints each shard's planned seconds: a shard planned above the mean only because one
#     indivisible block alone exceeds the mean is the floor, not an imbalance.
#  5. (AET-WO-4300b, architect's ruling on PR #152, comment 6903399822, Q10.) A CPU-heavy test (Kani, verify,
#     board_tier2, the colocated blocks, twin_tier2's timing test) is weighed at its WORST IN-SHARD time over the
#     measured normal runs, not its alone time: cargo runs test binaries one after another and a binary's tests in
#     parallel threads, so a block's in-shard time is its libtest `finished in`; a test serialized behind a lock
#     (board_tier2) is its `ok` timestamp less the previous lock-holder's; any other
#     CPU-heavy test is its `ok` timestamp less its binary's `Running` line (an upper bound).
#     The clause: plan every shard's test step at or under 1006 s, and the head's final run green with every shard
#     under 20 min; if one shard is over while the plan holds, ONE re-run of the same head decides; a shard over on
#     both runs is real and needs a refit.

die() { echo "shard: $*" >&2; exit 1; }
readable() { [ -r "$1" ] || die "cannot read $1"; }

# ---- parse -----------------------------------------------------------------

parse() {
  local suite=$1 log=$2
  case $suite in ws | bridge) ;; *) die "unknown suite '$suite'" ;; esac
  readable "$log"
  awk -v suite="$suite" -v lf="$log" '
    function bad(m) { print "shard: " lf ":" NR ": " m > "/dev/stderr"; bad_seen = 1; exit 1 }
    /^[ \t]*$/ { next }
    /^[ \t]*Running .* \(/ { b = $0; sub(/^[ \t]*Running /, "", b); sub(/ \(.*$/, "", b); binary = b; next }
    /^[ \t]*(Finished|Running|Doc-tests|Compiling|Fresh|Blocking|Downloaded|Downloading|Updating|Locking|Adding)([ \t]|$)/ { next }
    /^[0-9]+ tests?, [0-9]+ benchmarks?$/ { next }
    /^[^ \t]+: test$/ {
      if (binary == "") bad("a test before any `Running` line")
      name = $0; sub(/: test$/, "", name)
      print suite "\t" binary "\t" name; n++; next
    }
    { bad("unrecognised line in the test list: " substr($0, 1, 120)) }
    END { if (!bad_seen && suite == "ws" && n == 0) { print "shard: the workspace listed no tests" > "/dev/stderr"; exit 1 } }
  ' "$log"
}

# ---- the blocks (ci/colocate.tsv) -------------------------------------------

# One reader for every awk that reads ci/colocate.tsv: prepended to the program, called as colo_read(cf) in BEGIN.
# A row is `binary<TAB>seconds`, the whole binary one block, or `binary<TAB>seconds<TAB>name name ...`, one part of a
# split binary (AET-WO-4426 item 1): the named tests are one block, weighed with the board they share. A block's id is
# `binary<TAB>-` or `binary<TAB>FIRST`, its row's first name. colo_id(binary, test) is the test's block id, or "".
# Refused here: a malformed row, a binary with a whole row and another row, and a name in two parts. assign also refuses a
# part naming no listed test, and a listed test of a split binary in none of its parts.
COLO_AWK='
  function colo_bad(m) { print "shard: " m > "/dev/stderr"; exit 1 }
  function colo_read(cf,   l, f, n, m, nm, i, id, ln, r) {
    while ((r = (getline l < cf)) > 0) { ln++
      if (l ~ /^#/ || l == "") continue
      n = split(l, f, "\t")
      if (n != 2 && n != 3) colo_bad(cf ":" ln ": want binary<TAB>seconds[<TAB>names], got " n " fields")
      if (f[2] !~ /^[0-9]+([.][0-9]+)?$/) colo_bad(cf ": " f[2] " is not seconds")
      if ((f[1] in cwhole) || (n == 2 && (f[1] in cparted))) colo_bad(cf ":" ln ": " f[1] " is a whole block and has another row")
      if (n == 2) { cwhole[f[1]] = 1; id = f[1] "\t-" }
      else { m = split(f[3], nm, " "); if (m == 0) colo_bad(cf ":" ln ": a part with no names")
        id = f[1] "\t" nm[1]; cparted[f[1]] = 1
        for (i = 1; i <= m; i++) { if ((f[1] "\t" nm[i]) in cmem) colo_bad(cf ":" ln ": " f[1] " " nm[i] " is in two parts"); cmem[f[1] "\t" nm[i]] = id } }
      csec[id] = f[2]; cbin[id] = f[1] }
    if (r < 0) colo_bad("cannot read " cf)
    close(cf)
  }
  function colo_id(b, t) { if (b in cwhole) return b "\t-"; if ((b "\t" t) in cmem) return cmem[b "\t" t]; return "" }
'

# ---- assign ----------------------------------------------------------------

assign() {
  local n=$1 weights=$2 entries=$3 out=$4 base0=${5:-0} colocate=${6:-/dev/null} locked=${7:-}
  case $n in '' | *[!0-9]* | 0) die "need at least one shard" ;; esac
  readable "$weights"; readable "$entries"; readable "$colocate"
  [ -s "$entries" ] || die "$entries lists no tests"
  mkdir -p "$out"
  local units="$out/.units"
  # Pass 1: one row per member of a unit: weight, the unit's first key (suite, name), the member (suite, name),
  # its occurrences. A binary whose tests overlap when run together (they share the runner's cores) is
  # kept whole: its tests are one block of the stated CI seconds, so splitting it does not lose the overlap.
  awk -F'\t' -v wf="$weights" -v cf="$colocate" -v dflt="$DEFAULT_WEIGHT" -v locked="$locked" "$COLO_AWK"'
    function bad(m) { print "shard: " m > "/dev/stderr"; exit 1 }
    BEGIN { nl = split(locked, lk, " "); for (i = 1; i <= nl; i++) lockb[lk[i]] = 1; colo_read(cf) }
    FILENAME == wf { if ($0 ~ /^#/ || $0 == "") next
      if (NF != 3) bad(wf ":" FNR ": want 3 tab-separated fields, got " NF)
      if ($3 !~ /^[0-9]+([.][0-9]+)?$/) bad(wf ": " $3 " is not seconds")
      w[$1 "\t" $2] = $3; next }
    { if (NF != 3) bad("entries:" FNR ": want 3 tab-separated fields, got " NF)
      if ($1 != "ws" && $1 != "bridge") bad("entries: unknown suite " $1)
      ne++; es[ne] = $1; eb[ne] = $2; et[ne] = $3; listed[$2 "\t" $3] = 1; lbin[$2] = 1 }
    END {
      # AET-WO-1910 P1 (ruled D6): a row that names no listed test is a renamed or removed test, whose
      # new name would silently take DEFAULT_WEIGHT; refused by name, as is a block naming no binary.
      for (k in w) if (!(k in listed)) { split(k, kk, "\t"); bad(wf ": " kk[1] " " kk[2] " names no listed test (renamed or removed? weigh its new name)") }
      for (id in csec) if (!(cbin[id] in lbin)) bad(cf ": " cbin[id] " names no listed binary")
      for (m in cmem) if (!(m in listed)) { split(m, mm, "\t"); bad(cf ": a part of " mm[1] " names " mm[2] ", no listed test") }
      for (i = 1; i <= ne; i++) if ((eb[i] in cparted) && colo_id(eb[i], et[i]) == "") bad(cf ": " eb[i] " " et[i] " is in none of its binary'"'"'s parts (a split binary lists every test)")
      # A test of a lock-serialised binary waits in its queue past the libtest 60 s line, which P2 would read as an unweighted heavy test:
      # each carries a row (AET-WO-1910 D6, the ruling; adversarial L4 asked that it be enforced).
      for (i = 1; i <= ne; i++) if ((eb[i] in lockb) && colo_id(eb[i], et[i]) == "" && !((eb[i] "\t" et[i]) in w)) bad(wf ": " eb[i] " " et[i] " has no row; every test of a lock-serialised binary carries one")
      for (i = 1; i <= ne; i++) { k = es[i] "\t" et[i]; occ[k]++
        id = colo_id(eb[i], et[i]); if (id != "" && !(k in bl)) bl[k] = id }
      for (i = 1; i <= ne; i++) { k = es[i] "\t" et[i]
        if (k in bl) continue
        wt[k] += ((eb[i] "\t" et[i]) in w) ? w[eb[i] "\t" et[i]] : dflt }
      for (k in bl) { b = bl[k]; if (!(b in rep) || k < rep[b]) rep[b] = k }
      for (k in wt) printf "%.6f\t%s\t%s\t%d\n", wt[k], k, k, occ[k]
      for (k in bl) printf "%.6f\t%s\t%s\t%d\n", csec[bl[k]], rep[bl[k]], k, occ[k]
    }' "$weights" "$entries" >"$units" || exit 1
  # A total order: heaviest first, then by the unit's first key, then the member.
  LC_ALL=C sort -t "$TAB" -k1,1gr -k2,2 -k3,3 -k4,4 -k5,5 "$units" >"$units.sorted"
  # Pass 2: heaviest first onto the lightest shard, ties to the lowest index.
  awk -F'\t' -v n="$n" -v base0="$base0" -v out="$out" '
    function flush(   j, best, i) {
      if (gid == "") return
      best = 0
      for (j = 1; j < n; j++) if (load[j] < load[best]) best = j
      load[best] += gw
      for (i = 1; i <= gm; i++) print mem[i] > (out "/.raw-" best)
      cnt[best] += gm
      gm = 0
    }
    BEGIN { for (j = 0; j < n; j++) { load[j] = (j == 0) ? base0 : 0; printf "" > (out "/.raw-" j) } }
    { id = $2 "\t" $3
      if (id != gid) { flush(); gid = id; gw = $1 }
      mem[++gm] = $4 "\t" $5 "\t" $6 }
    END { flush()
      for (j = 0; j < n; j++) { close(out "/.raw-" j); printf "shard %d: %d tests, planned %.0f s\n", j, cnt[j], load[j] } }
  ' "$units.sorted" || exit 1
  local j
  for ((j = 0; j < n; j++)); do
    LC_ALL=C sort -t "$TAB" -k1,1 -k2,2 "$out/.raw-$j" >"$out/shard-$j.tsv"
    rm -f "$out/.raw-$j"
  done
  rm -f "$units" "$units.sorted"
}

# ---- guard -----------------------------------------------------------------

guard() {
  local n=$1 entries=$2 out=$3 files=() j
  for ((j = 0; j < n; j++)); do readable "$out/shard-$j.tsv"; files+=("$out/shard-$j.tsv"); done
  readable "$entries"
  awk -F'\t' -v n="$n" -v ef="$entries" '
    function bad(m) { print "shard: guard: " m > "/dev/stderr"; done = 1; exit 1 }
    BEGIN { for (k = 2; k < ARGC; k++) idx[ARGV[k]] = k - 2 }
    FILENAME == ef { if (NF != 3) bad(ef ":" FNR ": want 3 fields"); occ[$1 "\t" $3]++; ne++; next }
    { if (NF != 3) bad(FILENAME ":" FNR ": want 3 fields")
      i = idx[FILENAME]; key = $1 "\t" $2; cnt[i]++
      if (key in seen) { if (seen[key] == i) bad(FILENAME " lists " $1 " " $2 " twice"); bad($1 " " $2 " is in shard " seen[key] " and shard " i) }
      seen[key] = i
      if ($3 !~ /^[0-9]+$/ || $3 < 1) bad(FILENAME ": bad occurrence count " $3)
      if (!(key in occ)) { extra++; if (extra == 1) firstextra = $1 " " $2; next }
      if (occ[key] != $3) bad($1 " " $2 ": shard " i " says " $3 " occurrence(s), the list has " occ[key]) }
    END {
      if (done) exit 1
      if (ne == 0) bad("the full list is empty")
      for (i = 0; i < n; i++) if (cnt[i] == 0) bad("shard " i " lists nothing")
      for (k in occ) if (!(k in seen)) { miss++; if (miss == 1 || k < firstmiss) firstmiss = k }
      if (miss) { gsub(/\t/, " ", firstmiss); bad(miss " test(s) in no shard, first: " firstmiss) }
      if (extra) bad(extra " assigned test(s) not in the list, first: " firstextra)
      names = 0; for (k in occ) { names++; total += occ[k] }
      printf "guard ok: %d test names, %d listed occurrences, %d shards\n", names, total, n }
  ' "$entries" "${files[@]}"
}

names() {
  local shardfile=$1 suite=$2
  readable "$shardfile"
  awk -F'\t' -v s="$suite" '$1 == s { print $2 }' "$shardfile"
}

# ---- result ----------------------------------------------------------------

# passed failed ignored tier2 of a cargo test log; a doc-test result is never credited to the
# last tier-2 binary.
tally() {
  local log=$1 re=$2
  readable "$log"
  awk -v re="$re" '
    /^ +Running / { file = $2; next }
    /^ +Doc-tests / { file = ""; next }
    /^test result: [A-Za-z]+\. [0-9]+ passed; [0-9]+ failed; [0-9]+ ignored/ {
      p += $4; f += $6; i += $8; if (file != "" && file ~ re) t += $4 }
    END { printf "%d %d %d %d\n", p, f, i, t }
  ' "$log"
}

# heavy_unweighted LOG WEIGHTS COLOCATE: each test libtest itself reports as running for over 60 seconds
# that has no row in WEIGHTS and is in no binary of COLOCATE, as `binary<TAB>test`.
heavy_unweighted() {
  local log=$1 weights=$2 colocate=$3
  readable "$log"
  awk '
    /^ +Running / { split($0, f, " "); binary = f[2]; if (f[3] ~ /^src\//) binary = f[2] " " f[3]; next }
    /^ +Doc-tests / { binary = ""; next }
    # A tool line can precede the libtest warning on one line (board_ui, trybuild): match its end.
    match($0, /(^| )test [^ ]+ has been running for over 60 seconds$/) {
      name = substr($0, RSTART, RLENGTH); sub(/^ /, "", name); sub(/^test /, "", name)
      sub(/ has been running for over 60 seconds$/, "", name)
      if (binary != "") print binary "\t" name }
  ' "$log" | unweighted "$weights" "$colocate"
}

# unweighted WEIGHTS COLOCATE: the lines of stdin, `binary<TAB>test[<TAB>...]`, whose test has no row in WEIGHTS and
# whose binary is in no block of COLOCATE (P2 and P3's one rule for a weighed test).
unweighted() {
  readable "$1"; readable "$2"
  awk -F'\t' -v wf="$1" -v cf="$2" "$COLO_AWK"'
    BEGIN { colo_read(cf) }
    FILENAME == wf { if ($0 !~ /^#/ && NF == 3) w[$1 "\t" $2] = 1; next }
    colo_id($1, $2) == "" && !(($1 "\t" $2) in w)
  ' "$1" -
}

# AET-WO-1914 P3. `run` stamps every line of a shard's log `seconds.micro<TAB>line` ($EPOCHREALTIME, as read).
# times LOG THREADS: each test's seconds, as `binary<TAB>test<TAB>seconds`. libtest starts a binary's tests in name
# order on THREADS threads and each completion starts the next, so the j-th by name (j > THREADS) starts at the
# (j - THREADS)-th completion; a test's seconds are its result line's stamp less that start. A line with no stamp,
# a stamp that goes back, or a binary whose results are not all timed is refused (fail closed, not skipped).
# libtest writes `test NAME ... ` and its result as two writes, so a tool's output can land between them (AET-WO-1917
# D6). Read: `TOOL test NAME ... ok`; or `TOOL test NAME ... TOOL` held PENDING until the next line that is exactly
# `ok`, `FAILED` or `ignored`, whose stamp is the test's. A lone result with nothing pending (trybuild's) is no test.
# Refused by name: a second libtest name, or a `test result:` line, while one is pending; a log ending with one pending.
times() {
  local log=$1 threads=$2 raw=${3:-}
  readable "$log"
  case $threads in '' | *[!0-9]* | 0) die "the test thread count '$threads' is not a positive integer" ;; esac
  awk -v lf="$log" -v T="$threads" -v raw="$raw" '
    function bad(m) { print "shard: " lf ":" NR ": " m > "/dev/stderr"; failed = 1; exit 1 }
    function record(x) { if (x in at) bad(x " has two results"); n++; nm[n] = x; tc[n] = t; at[x] = t; ci[x] = n }
    function flush(   i, j, x, s, st) {
      for (i = 1; i <= n; i++) { x = nm[i]; for (j = i - 1; j >= 1 && ("" s[j]) > ("" x); j--) s[j + 1] = s[j]; s[j + 1] = x }
      for (j = 1; j <= n; j++) { st = (j <= T) ? t0 : tc[j - T]; x = s[j]
        # raw (AET-WO-4426 item 4): also the gap to the previous completion in the binary, and the time since its
        # `running` line.
        if (raw != "") printf "%s\t%s\t%.3f\t%.3f\t%.3f\n", binary, x, at[x] - st, at[x] - (ci[x] > 1 ? tc[ci[x] - 1] : t0), at[x] - t0
        else printf "%s\t%s\t%.3f\n", binary, x, at[x] - st }
      split("", at); split("", ci); n = 0; open = 0
    }
    { tab = index($0, "\t"); ts = substr($0, 1, tab - 1)
      if (tab == 0 || ts !~ /^[0-9]+[.][0-9]+$/) bad("a line with no time stamp: " substr($0, 1, 80))
      t = ts + 0; line = substr($0, tab + 1); gsub(/\033\[[0-9;]*[A-Za-z]/, "", line)
      if (t < last) bad("the time stamp goes back"); last = t }
    line ~ /^ +Running / { split(line, f, " "); binary = f[2]; if (f[3] ~ /^src\//) binary = f[2] " " f[3]; next }
    line ~ /^ +Doc-tests / { binary = line; sub(/^ +/, "", binary); next }
    line ~ /^running [0-9]+ tests?$/ { if (open) bad("a second `running` line before the result"); split(line, r, " ")
      want = r[2]; t0 = t; n = 0; open = 1; next }
    # A tool line can precede the result on one line: match its end. A libtest name is a Rust path.
    open && match(line, /test [A-Za-z0-9_:]+( - should panic)? [.][.][.] (ok|FAILED|ignored)$/) {
      x = substr(line, RSTART + 5); sub(/ .*$/, "", x)
      if (pending != "") bad(x " opened while " pending " is awaiting its result")
      record(x); next }
    # A name with other text after it: its result is the next line that is exactly a result.
    open && match(line, /test [A-Za-z0-9_:]+( - should panic)? [.][.][.] /) {
      x = substr(line, RSTART + 5); sub(/ .*$/, "", x)
      if (pending != "") bad(x " opened while " pending " is awaiting its result")
      pending = x; next }
    open && pending != "" && line ~ /^(ok|FAILED|ignored)$/ { x = pending; pending = ""; record(x); next }
    line ~ /^test result: / { if (!open) bad("a result with no `running` line")
      if (pending != "") bad("a `test result:` line while " pending " is awaiting its result")
      if (n != want) bad(binary ": timed " n " of its " want " tests"); flush(); next }
    END { if (failed) exit 1; if (pending != "") bad("the log ends while " pending " is awaiting its result")
      if (open) bad("the log ends inside " binary) }
  ' "$log"
}

# The seconds at or over which a test must carry a row (AET-WO-1910 D6, P3): no upper bound, so a test past 60 s whose
# libtest warning was split by a tool line is refused too.
P3_SECONDS=10

result() {
  local k=$1 shardfile=$2 wslog=$3 bridgelog=$4 re=$5 weights=${6:-} colocate=${7:-/dev/null}
  readable "$shardfile"
  [ -s "$shardfile" ] || die "shard $k lists nothing; a shard that runs nothing fails"
  local suite log expect total=0 tier2=0 expected=0 p f ig t2 tmp threads=${RUST_TEST_THREADS:-$(nproc)}
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' RETURN
  for suite in ws bridge; do
    if [ "$suite" = ws ]; then log=$wslog; else log=$bridgelog; fi
    expect=$(awk -F'\t' -v s="$suite" '$1 == s { n += $3 } END { print n + 0 }' "$shardfile")
    expected=$((expected + expect))
    if [ "$expect" -eq 0 ]; then
      [ ! -e "$log" ] || die "$log ran though shard $k has no $suite tests"
      continue
    fi
    # Every line is stamped (AET-WO-1914): the log's per-test times, then the log without its stamps.
    times "$log" "$threads" >"$tmp/times" || exit 1
    cut -f2- "$log" >"$tmp/log"
    read -r p f ig t2 < <(tally "$tmp/log" "$re")
    { [ "$f" -eq 0 ] && [ "$ig" -eq 0 ]; } || die "$suite: $f failed, $ig ignored"
    [ "$p" -eq "$expect" ] || die "$suite: $p passed, the assignment is $expect"
    total=$((total + p))
    tier2=$((tier2 + t2))
    # AET-WO-1910 P2 (ruled D6): the plan gave a test with no row DEFAULT_WEIGHT; one libtest reports
    # running past 60 s is heavy, and is refused by name (a test queued behind a lock reads the same, so
    # every test of a lock-serialised binary carries a row).
    if [ -n "$weights" ]; then
      local heavy
      heavy=$(heavy_unweighted "$tmp/log" "$weights" "$colocate") || exit 1
      [ -z "$heavy" ] || die "$suite: ran over 60 s with no row in $(basename "$weights") (the plan gave each $DEFAULT_WEIGHT s; weigh it by the REFIT RULE): $(tr '\t\n' ' ;' <<<"$heavy")"
      # AET-WO-1914 P3: the same, for a test that took P3_SECONDS or more by its stamps.
      # belt-and-suspenders: P2 above reads libtest's own 60 s clock; P3 reconstructs from the thread count. Each covers the
      # other's failure: P2 a wrong thread count, P3 a warning line split by a tool.
      heavy=$(awk -F'\t' -v lim="$P3_SECONDS" '$3 + 0 >= lim' "$tmp/times" | unweighted "$weights" "$colocate") || exit 1
      [ -z "$heavy" ] || die "$suite: took $P3_SECONDS s or more with no row in $(basename "$weights") (the plan gave each $DEFAULT_WEIGHT s; weigh it by the REFIT RULE): $(tr '\t\n' ' ;' <<<"$heavy")"
    fi
  done
  echo "shard=$k expected=$expected passed=$total tier2=$tier2"
}

# ---- the weights held to the runs (AET-WO-4426 item 4) ----------------------

# unit_times LOG THREADS COLOCATE LOCKED: what each weighed unit of a stamped `run` log took, by REFIT RULE 5, as
#   test<TAB>binary<TAB>name<TAB>seconds   a test in no block: its stamps (`times`); in a LOCKED binary, the least of that
#                                          and the gap to the binary's previous completion (a test serialised behind a lock
#                                          is its result less the previous lock-holder's, never its queue)
#   block<TAB>binary<TAB>PART<TAB>seconds  a block (COLOCATE; PART its row's first name, `-` for a whole binary): its last
#                                          member's result less its first member's start (`times`' thread order). For a
#                                          whole binary that is libtest's `finished in`, from the `Running` line; a part
#                                          starts when libtest reaches its first test, not when the shard's other parts
#                                          of the binary began
times_units() {
  local log=$1 threads=$2 colocate=$3 locked=$4
  readable "$colocate"
  times "$log" "$threads" raw | awk -F'\t' -v cf="$colocate" -v locked="$locked" "$COLO_AWK"'
    BEGIN { n = split(locked, lk, " "); for (i = 1; i <= n; i++) lockb[lk[i]] = 1; colo_read(cf) }
    { id = colo_id($1, $2) }
    id != "" { if (!(id in bt) || $5 + 0 > bt[id]) bt[id] = $5 + 0; if (!(id in b0) || $5 - $3 < b0[id]) b0[id] = $5 - $3; next }
    { v = $3; if (($1 in lockb) && $4 + 0 < v + 0) v = $4; printf "test\t%s\t%s\t%.3f\n", $1, $2, v }
    END { for (id in bt) printf "block\t%s\t%.3f\n", id, bt[id] - b0[id] }'
}

# The check's threshold (Q1, ruled 2026-12-25T20:55Z: fail): a unit is over its row when it took more than
# max(OVER_FACTOR x row, row + OVER_SECONDS). Runner speed moves a shard by about 0.155 in ln (AET-WO-1916 D1); 2x is ln 0.69
# above a row that is already a worst-of, and the 300 s keeps a fast test's noise from failing a run.
OVER_FACTOR=2
OVER_SECONDS=300

# over TIMES WEIGHTS COLOCATE: the units of TIMES (times_units rows, any number of shards) past the threshold, one line each:
# unit, its row, its time. A test with no row is weighed at DEFAULT_WEIGHT, as the plan weighed it; a block with no row
# is refused (the colocate.tsv the shards ran is the one checked).
over() {
  readable "$1"; readable "$2"; readable "$3"
  awk -F'\t' -v wf="$2" -v cf="$3" -v dflt="$DEFAULT_WEIGHT" -v fct="$OVER_FACTOR" -v add="$OVER_SECONDS" "$COLO_AWK"'
    BEGIN { colo_read(cf) }
    FILENAME == wf { if ($0 !~ /^#/ && NF == 3) w[$1 "\t" $2] = $3; next }
    NF != 4 || ($1 != "test" && $1 != "block") { colo_bad(FILENAME ":" FNR ": not a times.tsv row") }
    { if ($1 == "block") { if (!(($2 "\t" $3) in csec)) colo_bad("block " $2 " " $3 " has no row in " cf)
        row = csec[$2 "\t" $3]; name = "block " $2 ($3 == "-" ? "" : " (part " $3 ")") }
      else { row = (($2 "\t" $3) in w) ? w[$2 "\t" $3] : dflt; name = $2 " " $3 }
      lim = row * fct; if (row + add > lim) lim = row + add
      if ($4 + 0 > lim) printf "%s: %.1f s against its row of %s s (over %.1f)\n", name, $4, row, lim }
  ' "$2" "$1"
}

# refit DIR...: each DIR one green run's tools artifacts (shard-K/{result.txt,entries.tsv,times.tsv}, as the `tools` job
# downloads them). A row of ci/test-weights.tsv or ci/colocate.tsv whose unit the runs measured above it is raised to its
# worst over them, rounded up to 0.1 s; a row is never lowered (a row is a worst-of, and a shared-process run is one sample of
# it: run 51811844924's 20 shards would have lowered 455 of 588 rows), and a comment line citing the runs is appended to each
# file it changes. Refused: a run with a shard missing, red (passed is not expected), or without times.tsv; runs, or
# shards, that listed different tests. Prints each changed row; `git diff` is the review.
refit() {
  [ "$#" -gt 0 ] || die "refit: name at least one run's artifacts"
  local d k f first="" runs="" tmp
  tmp=$(mktemp -d); trap 'rm -rf "$tmp"' RETURN
  : >"$tmp/times"
  shard_count
  for d in "$@"; do
    for ((k = 0; k < SHARD_N; k++)); do
      f=$d/shard-$k
      [ -d "$f" ] || die "refit: $d holds no shard-$k (ci/SHARDS is $SHARD_N: a run with a shard missing is never refit from)"
      [ -f "$f/result.txt" ] || die "refit: $f left no result (a red or cancelled run is never refit from)"
      [ "$(field passed "$f/result.txt")" = "$(field expected "$f/result.txt")" ] || die "refit: $f: passed is not expected (a red run)"
      [ -f "$f/times.tsv" ] || die "refit: $f left no times.tsv"
      [ -f "$f/entries.tsv" ] || die "refit: $f left no list"
      if [ -z "$first" ]; then first=$f/entries.tsv
      else cmp -s "$f/entries.tsv" "$first" || die "refit: $f listed different tests from $first (refit runs of one list)"; fi
      cat "$f/times.tsv" >>"$tmp/times"
    done
    runs="${runs:+$runs, }$(basename "$d")"
  done
  awk -F'\t' -v OFS='\t' -v wf="$here/test-weights.tsv" -v cf="$here/colocate.tsv" -v wo="$tmp/w" -v co="$tmp/c" -v runs="$runs" "$COLO_AWK"'
    function up(x) { return int(x * 10 + 0.999999) / 10 }
    function raise(k, row, what) { if (!(k in m) || up(m[k]) <= row + 0) return 0; printf "refit: %s: %s -> %.1f\n", what, row, up(m[k]); return 1 }
    FILENAME == ARGV[1] { k = $1 "\t" $2 "\t" $3; if (!(k in m) || $4 + 0 > m[k]) m[k] = $4 + 0; next }
    FILENAME == wf { if ($0 !~ /^#/ && NF == 3 && raise("test\t" $1 "\t" $2, $3, $1 " " $2)) { $3 = sprintf("%.1f", up(m["test\t" $1 "\t" $2])); nw++ }
      print > wo; next }
    FILENAME == cf { if ($0 !~ /^#/ && (NF == 2 || NF == 3)) { split($3, nm, " "); id = $1 "\t" (NF == 2 ? "-" : nm[1])
        if (raise("block\t" id, $2, "block " $1 (NF == 2 ? "" : " (part " nm[1] ")"))) { $2 = sprintf("%.1f", up(m["block\t" id])); nc++ } }
      print > co; next }
    END { if (nw) print "# shard.sh refit (AET-WO-4426 item 4): " nw " row(s) raised to their worst over runs " runs ", rounded up to 0.1 s." > wo
      if (nc) print "# shard.sh refit (AET-WO-4426 item 4): " nc " block(s) raised to their worst over runs " runs ", rounded up to 0.1 s." > co
      printf "refit: %d rows and %d blocks raised\n", nw, nc }
  ' "$tmp/times" "$here/test-weights.tsv" "$here/colocate.tsv" || exit 1
  cp "$tmp/w" "$here/test-weights.tsv"; cp "$tmp/c" "$here/colocate.tsv"
}

# ---- aggregate -------------------------------------------------------------

# field NAME FILE: the value of NAME in a `a=1 b=2` result line
field() { awk -v k="$1" '{ for (i = 1; i <= NF; i++) { split($i, kv, "="); if (kv[1] == k) print kv[2] } }' "$2"; }

aggregate() {
  local d=$1 n=$2 floor=$3 weights=${4:-$here/test-weights.tsv} colocate=${5:-$here/colocate.tsv}
  local i base e p t expected=0 passed=0 tier2=0 tmp names occurrences g
  case $n in '' | *[!0-9]* | 0) die "need at least one shard" ;; esac
  case $floor in '' | *[!0-9]*) die "the floor is not a number" ;; esac
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' RETURN
  : >"$tmp/times"
  for ((i = 0; i < n; i++)); do
    base=$d/shard-$i
    [ -f "$base/result.txt" ] || die "shard $i left no result (it did not finish)"
    [ "$(field shard "$base/result.txt")" = "$i" ] || die "shard $i: the result names shard '$(field shard "$base/result.txt")'"
    e=$(field expected "$base/result.txt"); p=$(field passed "$base/result.txt"); t=$(field tier2 "$base/result.txt")
    case $e$p$t in '' | *[!0-9]*) die "shard $i: the result is malformed" ;; esac
    [ "$p" -eq "$e" ] || die "shard $i: $p passed of $e assigned"
    { [ -f "$base/entries.tsv" ] && [ -f "$base/shard.tsv" ]; } || die "shard $i left no list"
    cmp -s "$base/entries.tsv" "$d/shard-0/entries.tsv" || die "shard $i listed different tests"
    [ "$(awk -F'\t' '{ n += $3 } END { print n + 0 }' "$base/shard.tsv")" -eq "$e" ] || die "shard $i: $e assigned in its result, its own list says otherwise"
    cp "$base/shard.tsv" "$tmp/shard-$i.tsv"
    # AET-WO-4426 item 4: what each unit took; a shard without it is refused, never skipped.
    [ -f "$base/times.tsv" ] || die "shard $i left no times.tsv (each shard keeps what its units took)"
    cat "$base/times.tsv" >>"$tmp/times"
    expected=$((expected + e)); passed=$((passed + p)); tier2=$((tier2 + t))
  done
  # Re-run the guard over what the shards themselves ran, from their own files.
  g=$(guard "$n" "$d/shard-0/entries.tsv" "$tmp") || exit 1
  names=$(sed -n 's/^guard ok: \([0-9]*\) test names, \([0-9]*\) listed.*/\1/p' <<<"$g")
  occurrences=$(sed -n 's/^guard ok: \([0-9]*\) test names, \([0-9]*\) listed.*/\2/p' <<<"$g")
  { [ "$expected" -eq "$occurrences" ] && [ "$passed" -eq "$occurrences" ]; } \
    || die "$passed passed and $expected assigned across the shards; the list has $occurrences"
  echo "ANSWER tools_total_passed=$passed names=$names"
  echo "ANSWER tier2_tests_passed=$tier2 floor=$floor"
  [ "$tier2" -ge "$floor" ] || die "only $tier2 tier-2 tests passed across the shards, the floor is $floor"
  # AET-WO-4426 item 4 (Q1, ruled: fail): every weighed unit against its row.
  local o
  o=$(over "$tmp/times" "$weights" "$colocate") || exit 1
  [ -z "$o" ] || die "$(grep -c . <<<"$o") unit(s) ran past their rows (max($OVER_FACTOR x row, row + $OVER_SECONDS s)); refit them from green runs' artifacts with \`bash ci/shard.sh refit DIR...\` and review the diff:
$o"
  echo "weights: every unit within its row's threshold"
}

# ---- the job's steps -------------------------------------------------------

FEATURES=(--locked --offline --features aethelgard-cli/with-tools)
BRIDGE=(--manifest-path bridge/Cargo.toml --locked --offline)
# The archive's epoch (AET-WO-1911): every checked-out path's mtime on a shard, older than any build.
EPOCH=946684800
# Canary files (AET-WO-1900): the tier-2 test binaries, as cargo prints them.
TIER2_RE='^tests/(with_tools|twin_tier2|board_tier2|verify_2k2_tier2|against_fab_tier2|four_layer_fab_tier2|verify_47k_tier2|campaign_tier2|models_tier2|attribute_seeded|adversarial_1301_tools|adversarial_1302_tools|doctor_tier1)[.]rs$'
# The binaries whose tests serialise on one lock (ONE_AT_A_TIME, RENODE_TURN): every test of one carries a weight row (AET-WO-1910 D6).
LOCKED='tests/board_tier2.rs tests/against_fab_tier2.rs tests/twin_tier2.rs'
# Fixed work shard 0 does besides tests (the in-image cargo fmt and clippy), in seconds, measured on CI: 30-37 s over the four
# 12-shard runs of AET-WO-1911 (44585686986, 44605214137, 44605212605, 44605218028), weighed at the worst.
BASE0=${SHARD0_FIXED_SECONDS:-37}

# compiled_in LOG: the `Compiling` lines cargo printed before the first test binary ran (a tool a test runs may print
# its own later); none on a shard. A line of `run`'s log is read past its time stamp.
compiled_in() {
  readable "$1"
  awk '{ sub(/^[0-9]+[.][0-9]+\t/, ""); gsub(/\033\[[0-9;]*[A-Za-z]/, "") } /^ +Running / { exit } /^ +Compiling / { print; n++ } END { exit (n > 0) }' "$1" \
    && return 0
  die "$1: this shard compiled; it must run the tools-build job's binaries (a stale or partial archive?)"
}

# The build the shards share: what `plan` and `run` invoke, so each finds every unit fresh.
build_all() {
  local net=${1:-}
  cargo test --workspace --locked $net --features aethelgard-cli/with-tools --no-run
  cargo build --manifest-path bridge/Cargo.toml --locked $net
  cargo test --manifest-path bridge/Cargo.toml --locked $net --no-run
}

stamp() {
  # A checkout with any change or untracked file is not the tree its hash names (adversarial C4).
  [ -z "$(git status --porcelain --untracked-files=all)" ] || die "the checkout is not clean: $(git status --porcelain --untracked-files=all | head -3 | tr '\n' ' ')"
  printf 'tree=%s\nimage=%s\n' "$(git rev-parse 'HEAD^{tree}')" "$(tr -d '[:space:]' <"$here/../container/IMAGE")"
}

pack() {
  local dir=$1
  mkdir -p "$dir"
  [ -d target/debug ] || die "no target/debug to pack"
  tar -cf - --exclude=target/debug/incremental --exclude=target/ci-shard target | zstd -q -T0 -3 -o "$dir/target.tar.zst" \
    || die "packing target/ failed"
  { stamp; printf 'sha256=%s\n' "$(sha256sum "$dir/target.tar.zst" | cut -d' ' -f1)"; } >"$dir/stamp"
  cat "$dir/stamp"; ls -l "$dir/target.tar.zst"
}

unpack() {
  local dir=$1 want got sum
  readable "$dir/stamp"; readable "$dir/target.tar.zst"
  [ ! -e target ] || die "target/ exists before the archive is unpacked"
  want=$(grep -v '^sha256=' "$dir/stamp"); got=$(stamp)
  [ "$want" = "$got" ] || die "the archive was built from another tree or image: archive [$(tr '\n' ' ' <<<"$want")], this checkout [$(tr '\n' ' ' <<<"$got")]"
  sum=$(sha256sum "$dir/target.tar.zst" | cut -d' ' -f1)
  [ "sha256=$sum" = "$(grep '^sha256=' "$dir/stamp")" ] || die "the archive's sha256 $sum is not its stamp's"
  find . -path ./.git -prune -o -print0 | xargs -0 touch -h -d "@$EPOCH"
  zstd -q -dc "$dir/target.tar.zst" | tar -xf - || die "unpacking the archive failed"
  echo "unpacked: $(tr '\n' ' ' <"$dir/stamp")"
}

# shard_count: SHARD_N from ci/SHARDS, the one place it is read (plan, refit).
shard_count() {
  SHARD_N=$(tr -d '[:space:]' <"$here/SHARDS")
  case $SHARD_N in '' | *[!0-9]* | 0) die "ci/SHARDS must hold a positive integer" ;; esac
}

plan() {
  local out=$1 n
  shard_count; n=$SHARD_N
  # The shared build, found fresh (AET-WO-1911 §1.2): the commands it ran, offline, compile nothing.
  build_all --offline >"$out/fresh.log" 2>&1 || { cat "$out/fresh.log"; die "the shared build is not usable offline"; }
  compiled_in "$out/fresh.log"
  # stderr carries the `Running` lines the parser needs; both streams, in order.
  cargo test --workspace "${FEATURES[@]}" -- --list >"$out/list-ws.log" 2>&1 \
    || { cat "$out/list-ws.log"; die "the workspace test list failed"; }
  cargo test "${BRIDGE[@]}" -- --list >"$out/list-bridge.log" 2>&1 \
    || { cat "$out/list-bridge.log"; die "the bridge test list failed"; }
  compiled_in "$out/list-ws.log"; compiled_in "$out/list-bridge.log"
  { parse ws "$out/list-ws.log"; parse bridge "$out/list-bridge.log"; } >"$out/entries.tsv"
  assign "$n" "$here/test-weights.tsv" "$out/entries.tsv" "$out" "$BASE0" "$here/colocate.tsv" "$LOCKED"
  guard "$n" "$out/entries.tsv" "$out"
}

# stamp_lines: each line of stdin as `seconds.micro<TAB>line`, stamped as read (AET-WO-1914 P3); a last line with no
# newline is kept.
stamp_lines() {
  local l
  while IFS= read -r l || [ -n "$l" ]; do printf '%s\t%s\n' "$EPOCHREALTIME" "$l"; done
}

run() {
  local out=$1 k=$2 shard="$1/shard-$2.tsv" ws br status=0 log
  readable "$shard"
  cp "$shard" "$out/shard.tsv"
  rm -f "$out/test-ws.log" "$out/test-bridge.log" "$out/result.txt" "$out/times.tsv"
  # AET-WO-1920 F4: no test depends on the caller's TMPDIR (ci/gates.sh run says why).
  unset TMPDIR
  # AET-WO-1920 F1: the tests' ANSWER lines go to their own file, never into the stamped logs `times` reads; printed
  # after the tests, before any refusal.
  AET_ANSWERS=$(cd "$out" && pwd)/answers.log; export AET_ANSWERS
  : >"$AET_ANSWERS"
  # AET-WO-4426 item 3: every red in one push. `--no-fail-fast` runs every binary after a failed one, and the bridge suite
  # runs after a failed workspace run; the step still fails, before `result`.
  # An empty name list would make --exact run every test: refuse it per suite.
  mapfile -t ws < <(names "$shard" ws)
  mapfile -t br < <(names "$shard" bridge)
  if [ "${#ws[@]}" -gt 0 ]; then
    set +e
    cargo test --workspace "${FEATURES[@]}" --no-fail-fast -- --exact "${ws[@]}" 2>&1 | stamp_lines | tee "$out/test-ws.log"
    [ "${PIPESTATUS[0]}" -eq 0 ] || status=1
    set -e
  fi
  if [ "${#br[@]}" -gt 0 ]; then
    set +e
    cargo test "${BRIDGE[@]}" --no-fail-fast -- --exact "${br[@]}" 2>&1 | stamp_lines | tee "$out/test-bridge.log"
    [ "${PIPESTATUS[0]}" -eq 0 ] || status=1
    set -e
  fi
  echo "shard $k: the tests' ANSWER lines ($(grep -c . "$AET_ANSWERS" || true)):"
  cat "$AET_ANSWERS"
  for log in "$out/test-ws.log" "$out/test-bridge.log"; do [ ! -e "$log" ] || compiled_in "$log"; done
  [ "$status" -eq 0 ] || die "shard $k: a test run failed"
  result "$k" "$shard" "$out/test-ws.log" "$out/test-bridge.log" "$TIER2_RE" "$here/test-weights.tsv" "$here/colocate.tsv" | tee "$out/result.txt"
  # AET-WO-4426 item 4: what each unit took, kept beside the result for the aggregate's check and for `refit`.
  for log in "$out/test-ws.log" "$out/test-bridge.log"; do
    [ ! -e "$log" ] || times_units "$log" "${RUST_TEST_THREADS:-$(nproc)}" "$here/colocate.tsv" "$LOCKED" || exit 1
  done >"$out/times.tsv"
}

cmd=${1:?usage: shard.sh parse|assign|guard|names|result|times|times_units|over|aggregate|refit|plan|run|build|pack|unpack ...}
shift
case $cmd in
  parse | assign | guard | names | result | aggregate | tally | heavy_unweighted | times | times_units | over | refit) "$cmd" "$@" ;;
  plan) mkdir -p "$1"; plan "$@" ;;
  run) run "$@" ;;
  build) build_all ;;
  pack | unpack | compiled_in) "$cmd" "$@" ;;
  *) echo "usage: shard.sh parse|assign|guard|names|result|times|times_units|over|aggregate|refit|plan|run|build|pack|unpack" >&2; exit 2 ;;
esac
