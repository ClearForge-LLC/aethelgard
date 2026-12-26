#!/usr/bin/env bash
# AET-WO-4426 step 0 (1): CI's wall clock per run, re-taken on this branch's base. Bash and jq over `gh api` REST (RUL-12).
#
# usage: spike/4426/runs.sh OUTDIR [N] [RUN_ID...]
#   With no RUN_ID: the last N (default 10) completed `ci` runs on pull requests, the last N on pushes to main, and every
#   completed `tools-image` run created between the first of those and the last one's end.
#   With RUN_IDs: exactly those runs (the after-measurement: the PR head's last three green runs).
# Writes OUTDIR/jobs.tsv (one row per job that ran), OUTDIR/runs.tsv (one row per run) and OUTDIR/summary.txt, and keeps
# each run's API answers in OUTDIR/raw/. Times are minutes, from the API's own stamps:
#   wall        the last job's completed_at less the run's created_at
#   queue       a job's started_at less its created_at; run: its completed_at less its started_at
#   test step   a shard's `cargo test inside the image, this shard's tests` step, start to end
#   waiting     the most jobs of the sampled runs that were created and not yet started at one instant (other repositories'
#               jobs, Tviburi's and Farfield's, share the ceiling and are not seen here); running likewise, started and not done
set -euo pipefail
export LC_ALL=C
R=ClearForge-LLC/aethelgard
GH=${GH:-$HOME/bin/gh}
out=${1:?usage: runs.sh OUTDIR [N] [RUN_ID...]}
n=${2:-10}
shift $(($# >= 2 ? 2 : 1))
case $n in '' | *[!0-9]* | 0) echo "runs: N must be a positive integer" >&2; exit 2 ;; esac
mkdir -p "$out/raw"

api() { "$GH" api "repos/$R/$1"; }

ids=()
if [ "$#" -gt 0 ]; then
  ids=("$@")
else
  for q in 'event=pull_request' 'event=push&branch=main'; do
    mapfile -t -O "${#ids[@]}" ids < <(api "actions/workflows/ci.yml/runs?status=completed&per_page=$n&$q" \
      | jq -r '.workflow_runs[].id')
  done
  # The tools-image runs that overlap the sample.
  lo=$(for id in "${ids[@]}"; do api "actions/runs/$id" | jq -r '.created_at'; done | sort | head -1)
  mapfile -t -O "${#ids[@]}" ids < <(api "actions/workflows/tools-image.yml/runs?status=completed&per_page=50" \
    | jq -r --arg lo "$lo" '.workflow_runs[] | select(.created_at >= $lo) | .id')
fi
[ "${#ids[@]}" -gt 0 ] || { echo "runs: no runs" >&2; exit 1; }

: >"$out/jobs.tsv.tmp"
for id in "${ids[@]}"; do
  api "actions/runs/$id" >"$out/raw/run-$id.json"
  # Every job of the run's latest attempt (at most 100; a run here has 28 at most).
  api "actions/runs/$id/jobs?per_page=100" >"$out/raw/jobs-$id.json"
  [ "$(jq '.total_count' "$out/raw/jobs-$id.json")" -le 100 ] || { echo "runs: run $id has over 100 jobs" >&2; exit 1; }
  jq -r --slurpfile run "$out/raw/run-$id.json" '
    def t: if . == null then null else fromdateiso8601 end;
    $run[0] as $r
    | .jobs[] | select(.conclusion != "skipped" and .started_at != null and .completed_at != null)
    | (.steps // [] | map(select(.name == "cargo test inside the image, this shard'"'"'s tests")) | first) as $s
    | [ $r.id, $r.name, $r.event, $r.head_branch, ($r.head_sha[0:8]), $r.run_attempt, $r.conclusion,
        .name, .conclusion, .created_at, .started_at, .completed_at,
        ((.started_at | t) - (.created_at | t)), ((.completed_at | t) - (.started_at | t)),
        (if $s == null or $s.started_at == null or $s.completed_at == null then "" else ($s.completed_at | t) - ($s.started_at | t) end) ]
    | @tsv' "$out/raw/jobs-$id.json" >>"$out/jobs.tsv.tmp"
done
{
  printf 'run\tworkflow\tevent\tbranch\thead\tattempt\trun_conclusion\tjob\tconclusion\tcreated\tstarted\tcompleted\tqueue_s\trun_s\ttest_step_s\n'
  sort -t "$(printf '\t')" -k1,1n -k11,11 "$out/jobs.tsv.tmp"
} >"$out/jobs.tsv"
rm -f "$out/jobs.tsv.tmp"

# One row per run, every sampled run included: a run cancelled before any job started (a pending run that a newer one
# replaced) has no job and its class is `none`. A shard is a job named `tools-shard (K)` (ci) or `shard (K)`
# (tools-image); a code run is one whose shards ran. The aggregating jobs (`tools`, `shards`) wait on the others, so
# `last_work_job` is the last job to end that is not one of them. Medians of an even count are the mean of the middle two.
jq -R -s -r --slurpfile runs <(cat "$out"/raw/run-*.json | jq -s 'sort_by(.created_at)') '
  def t: fromdateiso8601;
  def med: sort | length as $n | if $n == 0 then null elif $n % 2 == 1 then .[($n - 1) / 2] else (.[$n / 2 - 1] + .[$n / 2]) / 2 end;
  def m: if . == null then "" else (. / 60 * 10 | round / 10) end;
  def isshard: test("^(tools-shard|shard) [(][0-9]+[)]$");
  def isagg: . == "tools" or . == "shards";
  (split("\n") | .[1:] | map(select(. != "") | split("\t")
      | {run: .[0], job: .[7], completed: .[11], queue: (.[12] | tonumber), dur: (.[13] | tonumber),
         step: (if .[14] == "" then null else (.[14] | tonumber) end)})) as $all
  | (["run", "workflow", "event", "branch", "head", "attempt", "conclusion", "class", "created", "wall_min", "last_job",
      "last_work_job", "last_work_end_min", "tools_build_min", "shards", "slowest_shard", "slowest_step_min",
      "median_step_min", "ratio", "shard_queue_median_min", "shard_queue_max_min", "slowest_job_queue"] | @tsv),
    ($runs[0][] | . as $r | ($r.id | tostring) as $id | ($all | map(select(.run == $id))) as $jobs
      | ($r.created_at | t) as $c0
      | if ($jobs | length) == 0 then
          [$r.id, $r.name, $r.event, $r.head_branch, $r.head_sha[0:8], $r.run_attempt, $r.conclusion, "none", $r.created_at,
           ((($r.updated_at | t) - $c0) | m), "", "", "", "", 0, "", "", "", "", "", "", ""] | @tsv
        else
          ($jobs | max_by(.completed | t)) as $last
          | ($jobs | map(select(.job | isagg | not)) | max_by(.completed | t)) as $work
          | ($jobs | map(select(.job | isshard))) as $sh
          | ($sh | map(select(.step != null))) as $st
          | ($st | max_by(.step)) as $slow
          | ($jobs | map(select(.job == "tools-build")) | first) as $tb
          | [ $r.id, $r.name, $r.event, $r.head_branch, $r.head_sha[0:8], $r.run_attempt, $r.conclusion,
              (if ($sh | length) > 0 then "code" else "docs" end), $r.created_at,
              ((($last.completed | t) - $c0) | m), $last.job, $work.job, ((($work.completed | t) - $c0) | m),
              (if $tb == null then "" else ($tb.dur | m) end), ($sh | length),
              (if $slow == null then "" else $slow.job end), (if $slow == null then "" else ($slow.step | m) end),
              ($st | map(.step) | med | m),
              (if $slow == null then "" else (($slow.step / ($st | map(.step) | med)) * 100 | round / 100) end),
              ($sh | map(.queue) | med | m), ($sh | map(.queue) | max | m),
              ($jobs | max_by(.queue) | "\(.job) \(.queue | m)") ]
          | @tsv
        end)' "$out/jobs.tsv" >"$out/runs.tsv"

# Jobs waiting (created, not started) and running (started, not done) at once, over every sampled job: a sweep over the
# events, a start before a creation at one instant.
sweep() {
  awk -F'\t' -v a="$1" -v b="$2" 'NR > 1 { print $a "\t1"; print $b "\t-1" }' "$out/jobs.tsv" | sort -t "$(printf '\t')" -k1,1 -k2,2n \
    | awk -F'\t' '{ c += $2; if (c > m) { m = c; at = $1 } } END { printf "%d at %s", m, at }'
}

# stats WORKFLOW: over that workflow's green code runs.
stats() {
  awk -F'\t' -v wf="$1" 'NR > 1 && $2 == wf && $8 == "code" && $7 == "success" {
      k++; w[k] = $10; s[k] = $17; md[k] = $18; r[k] = $19; b[k] = $14; q[k] = $20; mx[k] = $21
      last[$12 ~ /^(tools-shard|shard) / ? "a shard" : $12]++ }
    function lo(a,  i, x) { x = a[1]; for (i = 2; i <= k; i++) if (a[i] + 0 < x + 0) x = a[i]; return x }
    function hi(a,  i, x) { x = a[1]; for (i = 2; i <= k; i++) if (a[i] + 0 > x + 0) x = a[i]; return x }
    function mid(a,  i, j, t, c) { for (i = 1; i <= k; i++) c[i] = a[i] + 0
      for (i = 2; i <= k; i++) { t = c[i]; for (j = i - 1; j >= 1 && c[j] > t; j--) c[j + 1] = c[j]; c[j + 1] = t }
      return (k % 2) ? c[(k + 1) / 2] : (c[k / 2] + c[k / 2 + 1]) / 2 }
    function mean(a,  i, x) { for (i = 1; i <= k; i++) x += a[i]; return x / k }
    END { if (k == 0) { printf "%s: no green code run in the sample\n", wf; exit }
      printf "%s, green code runs: %d\n", wf, k
      printf "  wall: %s-%s min, median %.1f, mean %.1f\n", lo(w), hi(w), mid(w), mean(w)
      printf "  last to end, the aggregating job aside:"; for (j in last) printf " %s %d;", j, last[j]; printf "\n"
      printf "  slowest shard test step: %s-%s min; median shard step: %s-%s; ratio %s-%s\n", lo(s), hi(s), lo(md), hi(md), lo(r), hi(r)
      if (wf == "ci") printf "  tools-build: %s-%s min\n", lo(b), hi(b)
      printf "  median shard queue per run: %s-%s min, median %.1f, mean %.1f; worst single shard %s\n", lo(q), hi(q), mid(q), mean(q), hi(mx) }' "$out/runs.tsv"
}

{
  echo "runs: $(tail -n +2 "$out/runs.tsv" | wc -l) ($(tail -n +2 "$out/runs.tsv" | cut -f2,3,8 | sort | uniq -c | awk '{ printf "%s%s %s %s %s", s, $1, $2, $3, $4; s = ", " }'))"
  echo "runs with no job started (cancelled while pending): $(awk -F'\t' 'NR > 1 && $8 == "none" { printf "%s%s %s %s", s, $1, $3, $5; s = ", " }' "$out/runs.tsv")"
  echo "most jobs waiting at once: $(sweep 10 11); running at once: $(sweep 11 12) (this repository's sampled runs only)"
  stats ci
  stats tools-image
} | tee "$out/summary.txt"
