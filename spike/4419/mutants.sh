#!/usr/bin/env bash
# AET-WO-4419: one mutant per guard this work order adds, each run against the tests it lives in. Line numbers are
# those of the commit the run names (HEAD, passed in: the worktree's git directory is not in the container); each
# mutant is applied to the clean file, which is copied back after (a fresh mtime, so cargo rebuilds). Prints `MUTANT <id> killed|SURVIVED <wall s> <tests>`.
# Run in the pinned image only, inside a capped container: M1, M2 and M9 fork a chain a thousand deep.
#   mutants.sh HEAD ["M3 M4"]   (only those ids)
set -uo pipefail
[ -e /run/.containerenv ] || { echo "mutants.sh: not in a container; refusing" >&2; exit 2; }
cd /repo
echo "MUTANTS at ${1:?the commit}"
R=crates/aethelgard-cli/src/run.rs
T="cargo test --offline --locked -p aethelgard-cli"
# id % file % line % perl substitution % test command (`%`: the patterns hold `|`)
mutants=(
  "M1 depth: the walk down holds one generation%$R%1553%s/stack\.push\(c\);//%$T --test sandbox_tier1"
  "M2 N1: waitpid(None) for wait%$R%1600-1640%s/\bwait\(WaitOptions::NOHANG\)/rustix::process::waitpid(None, WaitOptions::NOHANG)/g%$T --test sandbox_tier1 a_thousand"
  "M3 symlink: no NO_SYMLINKS, no NOFOLLOW%$R%1263-1265%s/ \| ResolveFlags::NO_SYMLINKS//; s/ \| OFlags::NOFOLLOW//%$T --test tools_tier1 -- a_report_that_is_a_symlink netlist"
  "M4 FIFO: no O_NONBLOCK%$R%1263%s/ \| OFlags::NONBLOCK//%$T --test tools_tier1 -- a_report_that_is_a_fifo"
  "M5 cap: the over-cap check never fires%$R%1277%s/> cap \{/> cap + 1 {/%$T --test tools_tier1 -- a_report_over_the_cap"
  "M6 S3x: no control-character check%crates/aethelgard-cli/src/input.rs%200%s/if rel\.chars\(\)\.any\(char::is_control\)/if false/%$T --bin aethelgard -- input::"
  "M7 N3: no count cap%crates/aethelgard-cli/src/main.rs%2451%s/if names\.len\(\) > renode::CAPTURE_MAX_FILES/if false/%$T --bin aethelgard -- capture_directory"
  "M8 N6: analog opens blocking%crates/aethelgard-cli/src/analog.rs%117%s/rustix::fs::OFlags::NONBLOCK\.bits\(\) as i32/0/%$T --bin aethelgard -- analog::tests::a_library_named"
  "M9 pin: a kept parent not re-checked alive after the child's read%$R%1632%s/\.is_some_and\(\|parent\| pidfd_send_signal\(parent, Signal::KILL\)\.is_ok\(\)\)/.is_some()/%$T --test sandbox_tier1 a_thousand"
  "M10 fence: a new direct read%crates/aethelgard-cli/src/kicad.rs%0%s/^(fn read_report\(dir: &Path, path: &Path\) -> Result<Value, Stop> \{)$/\$1\n    let _probe = std::fs::read(path);/%$T --test reader_fence"
  "M11 N6: tree_sha256 without its is_file check%crates/aethelgard-cli/src/campaign.rs%0%s/^(\s+)if !f$/\$1if false \&\& !f/%$T --bin aethelgard -- campaign::"
)
for m in "${mutants[@]}"; do
  IFS='%' read -r id file lines sub cmd <<<"$m"
  if [ -n "${2:-}" ] && ! [[ " $2 " == *" ${id%% *} "* ]]; then continue; fi
  cp "$file" /tmp/clean
  if [ "$lines" = 0 ]; then perl -i -pe "$sub" "$file"; else
    lo=${lines%-*} hi=${lines#*-}
    perl -i -pe "$sub if \$. >= $lo && \$. <= $hi" "$file"
  fi
  if cmp -s "$file" /tmp/clean; then echo "MUTANT $id NOT-APPLIED"; continue; fi
  t0=$(date +%s)
  timeout 900 bash -c "$cmd" >/tmp/mutant.log 2>&1
  rc=$?
  t1=$(date +%s)
  if grep -q '^error' /tmp/mutant.log && ! grep -q 'test result' /tmp/mutant.log; then verdict=NOT-COMPILED; elif [ $rc -eq 0 ]; then verdict=SURVIVED; else verdict=killed; fi
  echo "MUTANT $id $verdict $((t1 - t0))s rc=$rc load=$(cut -d' ' -f1-3 /proc/loadavg) :: $cmd"
  grep -E '^test .*FAILED|panicked at|^error' /tmp/mutant.log | head -3 | sed 's/^/    /'
  cp /tmp/clean "$file"
done
