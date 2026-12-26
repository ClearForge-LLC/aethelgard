#!/usr/bin/env bash
# AET-WO-4426 step 0 (5), item 5's question: over the last N commits on main's first-parent line, does each squash's tree
# equal the tree its pull request's last green `ci` run tested? Bash, jq and git over `gh api` REST (RUL-12). Read-only.
#
# usage: spike/4426/merges.sh OUT.tsv [N [FROM]]   (run from a clone whose origin is the repository; it fetches PR heads)
#   FROM: the commit the first-parent walk starts at (default origin/main), so a sample can be re-taken as it was
# For each commit C, one row:
#   parents       C's parent count (a squash has one)
#   prs           the merged pull requests whose merge_commit_sha is C (commits/{C}/pulls)
#   head          that pull request's final head
#   last_run      the last completed `ci` run on its final head (event pull_request), with that run's head and conclusion
#   tested        the merge commit and first parent the run's route job printed (`route: the merge commit X against its
#                 first parent Y`, ci/route.sh decide)
#   tested_tree   `git merge-tree --write-tree Y head`, and X^{tree} itself when X can still be fetched
#   equal         yes when one PR, one parent, the last run green on the final head, and tested_tree = C^{tree}
#   main_runs     C's own `ci` push runs: each conclusion, `none` when no job of it started (cancelled while pending)
#   run_class     `code` when the last PR run's tools-build ran and passed (the full suite ran on the tested tree), else `docs`
#   parent_main   C's first parent's own `ci` push runs, each `id:conclusion:completed_at` (whether a docs-only squash
#                 could be proven by its parent's green full run), and C's own first main run's created_at
set -euo pipefail
export LC_ALL=C
R=ClearForge-LLC/aethelgard
GH=${GH:-$HOME/bin/gh}
out=${1:?usage: merges.sh OUT.tsv [N]}
n=${2:-10}
from=${3:-origin/main}
api() { "$GH" api "repos/$R/$1"; }
git fetch -q origin main
printf 'commit\tparents\tprs\tpr\thead\tlast_run\tlast_run_head\tlast_run_conclusion\ttested_merge\ttested_base\ttested_tree\tgithub_merge_tree\tsquash_tree\tequal\tmain_runs\trun_class\tparent_main\tmain_created\n' >"$out"
for c in $(git rev-list --first-parent -n "$n" "$from"); do
  parents=$(($(git rev-list --parents -n 1 "$c" | wc -w) - 1))
  pulls=$(api "commits/$c/pulls" | jq -c --arg c "$c" '[.[] | select(.merged_at != null and .merge_commit_sha == $c)]')
  nprs=$(jq 'length' <<<"$pulls")
  pr="" head="" lr="" lrh="" lrc="" tm="" tb="" tt="" gt="" eq=no cls=""
  if [ "$nprs" -eq 1 ]; then
    pr=$(jq -r '.[0].number' <<<"$pulls"); head=$(jq -r '.[0].head.sha' <<<"$pulls")
    # The PR's runs are found by its final head's sha: a merged PR's runs may list no pull request, and a branch name
    # can be reused by a later PR. The newest completed run on that head is the last one (re-runs keep the run's id).
    run=$(api "actions/workflows/ci.yml/runs?event=pull_request&status=completed&per_page=20&head_sha=$head" \
      | jq -c '.workflow_runs | sort_by(.created_at) | last')
    if [ "$run" != null ]; then
      lr=$(jq -r '.id' <<<"$run"); lrh=$(jq -r '.head_sha' <<<"$run"); lrc=$(jq -r '.conclusion' <<<"$run")
      jobs=$(api "actions/runs/$lr/jobs?per_page=100")
      job=$(jq -r '.jobs[] | select(.name == "route") | .id' <<<"$jobs")
      cls=$(jq -r 'if any(.jobs[]; .name == "tools-build" and .conclusion == "success") then "code" else "docs" end' <<<"$jobs")
      line=$("$GH" api "repos/$R/actions/jobs/$job/logs" 2>/dev/null | grep -o 'route: the merge commit [0-9a-f]* against its first parent [0-9a-f]*' | head -1 || true)
      tm=$(awk '{ print $5 }' <<<"$line"); tb=$(awk '{ print $NF }' <<<"$line")
      if [ -n "$tb" ]; then
        git fetch -q origin "pull/$pr/head" 2>/dev/null || true
        git cat-file -e "$tb^{commit}" 2>/dev/null || git fetch -q origin "$tb" 2>/dev/null || true
        tt=$(git merge-tree --write-tree "$tb" "$head" 2>/dev/null | head -1 || true)
        if git fetch -q origin "$tm" 2>/dev/null || git cat-file -e "$tm^{commit}" 2>/dev/null; then gt=$(git rev-parse "$tm^{tree}" 2>/dev/null || true); fi
      fi
    fi
  fi
  st=$(git rev-parse "$c^{tree}")
  if [ "$parents" -eq 1 ] && [ "$nprs" -eq 1 ] && [ "$lrh" = "$head" ] && [ "$lrc" = success ] && [ -n "$tt" ] && [ "$tt" = "$st" ]; then eq=yes; fi
  mr=$(api "actions/workflows/ci.yml/runs?event=push&head_sha=$c" | jq -r '[.workflow_runs[] | "\(.id):\(.conclusion // .status)"] | join(",")')
  mains=""
  for r in ${mr//,/ }; do
    id=${r%%:*}
    started=$(api "actions/runs/$id/jobs?per_page=100" | jq '[.jobs[] | select(.started_at != null and .conclusion != "skipped")] | length')
    [ "$started" -gt 0 ] || r="$id:none"
    mains="${mains:+$mains,}$r"
  done
  pm=$(api "actions/workflows/ci.yml/runs?event=push&head_sha=$(git rev-parse "$c^1")" | jq -r '[.workflow_runs[] | "\(.id):\(.conclusion // .status):\(.updated_at)"] | join(",")')
  mc=$(api "actions/workflows/ci.yml/runs?event=push&head_sha=$c" | jq -r '[.workflow_runs[].created_at] | sort | first // ""')
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "${c:0:8}" "$parents" "$nprs" "$pr" "${head:0:8}" "$lr" \
    "${lrh:0:8}" "$lrc" "${tm:0:8}" "${tb:0:8}" "${tt:0:8}" "${gt:0:8}" "${st:0:8}" "$eq" "$mains" "$cls" "$pm" "$mc" >>"$out"
done
awk -F'\t' 'NR > 1 { k++; if ($14 == "yes") { y++; if ($16 == "code") yc++; else yd++ }; if ($15 ~ /:none/ || $15 == "") p++ }
  END { printf "merges: %d; squash tree equal to the tested tree: %d (%d after a full code run, %d after a docs-only run); no main run of their own (cancelled while pending, or none): %d\n", k, y, yc, yd, p }' "$out"
