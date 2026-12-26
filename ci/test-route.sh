#!/usr/bin/env bash
# AET-WO-1911 §1.1: the routing and the inventory guard fail each case they exist to fail, on scratch git repositories.
# No cargo, no image.
set -uo pipefail
export LC_ALL=C
here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "PASS $1"; }
bad() { echo "FAIL $1"; fail=1; }
git_() { git -c user.name=t -c user.email=t@t -c init.defaultBranch=main -c commit.gpgsign=false "$@"; }

# ---- classify: one commit's change against its parent ------------------------------------------------------------

base() {
  rm -rf "$tmp/r"; mkdir -p "$tmp/r"; cd "$tmp/r" || exit 1
  git_ init -q .
  mkdir -p docs fab/b/package crates/x/src crates/x/tests examples
  echo a >docs/a.md; echo r >README.md; echo l >LICENSE-MIT; echo b >fab/b/BENCH.md; echo o >fab/b/ORDER.md; echo p >fab/b/package/FAB-NOTES.md
  echo s >crates/x/src/lib.rs; echo c >crates/x/README.md; echo e >examples/e.json
  git_ add -A; git_ commit -qm base
}
# class NAME WANT: commit the working tree's changes, classify against HEAD^, expect WANT
class() {
  local name=$1 want=$2 got
  git_ add -A; git_ commit -qm change --allow-empty
  git diff --raw --no-renames -z HEAD^ HEAD >"$tmp/raw"
  got=$(bash "$here/route.sh" classify "$tmp/raw" | sed -n 's/^class=//p')
  [ "$got" = "$want" ] && ok "classify: $name -> $want" || bad "classify: $name: got '$got', want $want"
}

base; echo more >>docs/a.md; class "a document edited" docs
base; echo more >>README.md; echo x >CLAUDE.md; echo m >>LICENSE-MIT; class "root README, a new root .md, a root LICENSE" docs
base; echo more >>fab/b/ORDER.md; class "fab/**/*.md outside package/" docs
base; echo more >>fab/b/BENCH.md; class "a bench sheet is code (AET-WO-3308: a test binds its ELF)" code
base; echo h >fab/b/ORDERED.sha256; class "an ordered-files list is code" code
base; git rm -q docs/a.md; class "a document deleted" docs
base; mkdir -p "docs/with space"; printf 'n\n' >"docs/with space/new
line.md"; class "a document whose path holds a space and a newline" docs
base; echo more >>fab/b/package/FAB-NOTES.md; class "fab/**/package/** is code" code
base; echo more >>crates/x/README.md; class "a crate README is code (README* is root-only)" code
base; mkdir -p crates/x/data; echo l >crates/x/data/LICENSE.md; class "a nested LICENSE.md is code" code
base; echo more >>examples/e.json; class "examples/ is code" code
base; mkdir -p .github/workflows ci; echo w >.github/workflows/ci.yml; echo s >ci/SHARDS; class "a workflow and ci/ are code" code
base; echo more >>docs/a.md; echo more >>crates/x/src/lib.rs; class "docs and code together" code
base; git mv crates/x/src/lib.rs docs/lib.md; class "a source renamed into docs/ (its old path is code)" code
base; git mv docs/a.md crates/x/src/a.rs; class "a document renamed into a crate" code
base; ln -s ../crates/x/src/lib.rs docs/link.md; class "a symlink under docs/" code
base; rm docs/a.md; ln -s ../crates/x/src/lib.rs docs/a.md; class "a document replaced by a symlink" code
base; chmod +x docs/a.md; class "a document made executable" code
base; class "an empty diff (unknown is code)" code

# decide: the event and the merge commit
base; git_ checkout -qb pr; echo more >>docs/a.md; git_ commit -qam pr; git_ checkout -q main; echo e2 >>examples/e.json; git_ commit -qam main
git_ merge -q --no-ff -m merge pr
prhead=$(git rev-parse pr)
got=$(PR_HEAD_SHA=$prhead bash "$here/route.sh" decide pull_request | sed -n 's/^class=//p'); [ "$got" = docs ] && ok "decide: a docs-only PR's merge commit, main having moved -> docs" || bad "decide: merge: got '$got'"
got=$(bash "$here/route.sh" decide pull_request | sed -n 's/^class=//p'); [ "$got" = code ] && ok "decide: no PR head given -> code" || bad "decide: no head: got '$got'"
got=$(PR_HEAD_SHA=$(git rev-parse main^) bash "$here/route.sh" decide pull_request | sed -n 's/^class=//p'); [ "$got" = code ] && ok "decide: a second parent that is not the PR head (parents swapped, say) -> code" || bad "decide: wrong head: got '$got'"
got=$(PR_HEAD_SHA=$prhead bash "$here/route.sh" decide push | sed -n 's/^class=//p'); [ "$got" = code ] && ok "decide: a push runs everything" || bad "decide: push: got '$got'"
got=$(bash "$here/route.sh" decide workflow_dispatch | sed -n 's/^class=//p'); [ "$got" = code ] && ok "decide: a dispatch runs everything" || bad "decide: dispatch: got '$got'"
git_ checkout -qb pr2 main; echo p2 >>docs/a.md; git_ commit -qam pr2
git_ checkout -qb third main; echo t >third.md; git_ add -A; git_ commit -qm third
git_ checkout -qb octo main; git_ merge -q --no-ff -m octopus pr2 third
[ "$(git rev-list --parents -n 1 HEAD | wc -w)" -eq 4 ] || bad "decide: the octopus fixture has no three parents"
got=$(PR_HEAD_SHA=$(git rev-parse HEAD^2) bash "$here/route.sh" decide pull_request | sed -n 's/^class=//p'); [ "$got" = code ] && ok "decide: an octopus merge whose second parent is the PR head -> code" || bad "decide: octopus: got '$got'"
git_ checkout -q pr
got=$(PR_HEAD_SHA=$prhead bash "$here/route.sh" decide pull_request | sed -n 's/^class=//p'); [ "$got" = code ] && ok "decide: a HEAD that is not a merge -> code" || bad "decide: no merge: got '$got'"

# decide on a push to main (AET-WO-4426 item 5 (ii)): docs only when the one commit's diff is docs-only and every ci push run
# on its parent concluded success. A stub curl answers from $STUB_RUNS (a file), or fails as curl -f does on an HTTP error.
mkdir -p "$tmp/stub"
cat >"$tmp/stub/curl" <<'STUB'
#!/usr/bin/env bash
for a in "$@"; do case $a in *Bearer*) echo "the token is in argv" >&2; exit 2 ;; esac; done
echo "$*" >>"$STUB_LOG"
[ -n "${STUB_RUNS:-}" ] || { echo "curl: (22) The requested URL returned error: ${STUB_HTTP:-500}" >&2; exit 22; }
cat "$STUB_RUNS"
STUB
chmod +x "$tmp/stub/curl"
base; echo more >>docs/a.md; git_ commit -qam docs-push
parent=$(git rev-parse HEAD^)
# runs SHA STATUS CONCLUSION [EVENT BRANCH PATH]: one run's answer.
runs() { printf '{"total_count":1,"workflow_runs":[{"id":7,"head_sha":"%s","event":"%s","head_branch":"%s","path":"%s","status":"%s","conclusion":"%s"}]}\n' \
  "$1" "${4:-push}" "${5:-main}" "${6:-.github/workflows/ci.yml}" "$2" "$3" >"$tmp/runs.json"; }
mp() { # want name [env...]: decide push on refs/heads/main
  local want=$1 name=$2; shift 2
  got=$(env PATH="$tmp/stub:$PATH" STUB_LOG="$tmp/curl.log" GITHUB_REF=refs/heads/main GITHUB_REPOSITORY=o/r GH_TOKEN=t PUSH_BEFORE="$parent" STUB_RUNS="$tmp/runs.json" "$@" bash "$here/route.sh" decide push 2>&1)
  [ "$(sed -n 's/^class=//p' <<<"$got")" = "$want" ] && ok "main push: $name -> $want" || bad "main push: $name: $(grep '^route: main push' <<<"$got" | tail -1)"
}
runs "$parent" completed success
: >"$tmp/curl.log"
mp docs "a docs-only commit on a parent whose ci run concluded success"
grep -q "runs?head_sha=$parent&event=push&branch=main" "$tmp/curl.log" && ok "main push: asks for the parent's ci push runs on main" || bad "main push: the query: $(cat "$tmp/curl.log")"
runs "$parent" completed failure; mp code "the parent's run failed (plant)"
runs "$parent" in_progress null; mp code "the parent's run is pending (plant)"
runs "$parent" queued null; mp code "the parent's run is queued"
runs "$parent" completed cancelled; mp code "the parent's run was cancelled"
runs "$parent" completed success; echo s2 >>crates/x/src/lib.rs; git_ commit -qam one-code-path; parent=$(git rev-parse HEAD^); runs "$parent" completed success
mp code "a diff touching one non-docs path, on a green parent (plant)"
base; echo more >>docs/a.md; git_ commit -qam docs-push; parent=$(git rev-parse HEAD^)
runs "$(git rev-parse HEAD)" completed success; mp code "a run on another sha"
runs "$parent" completed success workflow_dispatch; mp code "a green run that is a dispatch, not a push"
runs "$parent" completed success push other; mp code "a green run on another branch"
runs "$parent" completed success push main .github/workflows/tools-image.yml; mp code "a green run of another workflow"
printf '{"total_count":0,"workflow_runs":[]}\n' >"$tmp/runs.json"; mp code "no run on the parent (it never had its own)"
printf '{"total_count":2,"workflow_runs":[{"id":1,"head_sha":"%s","event":"push","head_branch":"main","path":".github/workflows/ci.yml","status":"completed","conclusion":"success"},{"id":2,"head_sha":"%s","event":"push","head_branch":"main","path":".github/workflows/ci.yml","status":"completed","conclusion":"failure"}]}\n' "$parent" "$parent" >"$tmp/runs.json"
mp code "two runs on the parent, one red"
printf '{"total_count":3,"workflow_runs":[{"id":1,"head_sha":"%s","event":"push","head_branch":"main","path":".github/workflows/ci.yml","status":"completed","conclusion":"success"}]}\n' "$parent" >"$tmp/runs.json"
mp code "more runs than the answer lists"
printf 'not json\n' >"$tmp/runs.json"; mp code "an answer that is not JSON"
printf '{"message":"Not Found"}\n' >"$tmp/runs.json"; mp code "an answer with no run list"
runs "$parent" completed success
mp code "the API answers 403" STUB_RUNS= STUB_HTTP=403
mp code "the API answers 404" STUB_RUNS= STUB_HTTP=404
mp code "the API answers 500" STUB_RUNS= STUB_HTTP=500
mp code "no token" GH_TOKEN=
# Several commits in one push: two docs commits on a green parent, so only `before` differs from the case that routes docs.
base; echo m1 >>docs/a.md; git_ commit -qam m1; echo m2 >>docs/a.md; git_ commit -qam m2; parent=$(git rev-parse HEAD^); runs "$parent" completed success
before=$(git rev-parse HEAD~2); [ -n "$before" ] && [ "$before" != "$parent" ] || bad "main push: the several-commits fixture has no before older than the parent"
mp docs "several commits' control: the same tree pushed one commit at a time"
mp code "a push of several commits (the before is not the parent)" PUSH_BEFORE="$before"
mp code "a push with no before" PUSH_BEFORE=
mp code "a push to another branch" GITHUB_REF=refs/heads/other
git_ checkout -qb side HEAD^; echo s >docs/side.md; git_ add -A; git_ commit -qm side; git_ checkout -q main; git_ merge -q --no-ff -m merge-on-main side
[ "$(git rev-list --parents -n 1 HEAD | wc -w)" -eq 3 ] || bad "main push: the merge fixture has no two parents"
parent=$(git rev-parse HEAD^1); runs "$parent" completed success
mp code "a merge commit with two parents pushed to main"
base; echo a >>docs/a.md; git_ commit -qam a; git_ revert --no-edit HEAD >/dev/null; parent=$(git rev-parse HEAD^); runs "$parent" completed success
mp docs "a revert of a document, on a green parent"
base; echo s3 >>crates/x/src/lib.rs; git_ commit -qam code; git_ revert --no-edit HEAD >/dev/null; parent=$(git rev-parse HEAD^); runs "$parent" completed success
mp code "a revert of code"
got=$(env PATH="$tmp/stub:$PATH" STUB_LOG="$tmp/curl.log" GITHUB_REF=refs/heads/main GH_TOKEN=t GITHUB_REPOSITORY=o/r PUSH_BEFORE="$parent" STUB_RUNS="$tmp/runs.json" bash "$here/route.sh" decide workflow_dispatch | sed -n 's/^class=//p')
[ "$got" = code ] && ok "main push: a dispatch on main runs everything" || bad "main push: dispatch: got '$got'"

# ---- the inventory guard, on a scratch tree with its own copy of route.sh ----------------------------------------

inv() {
  rm -rf "$tmp/i"; mkdir -p "$tmp/i/ci" "$tmp/i/docs" "$tmp/i/crates/d/src" "$tmp/i/crates/d/tests/common"; cd "$tmp/i" || exit 1
  cp "$here/route.sh" ci/
  printf '[package]\nname = "demo"\n' >crates/d/Cargo.toml
  echo a >docs/a.md; echo r >README.md
  printf 'fn f() { let _ = std::fs::read("../../docs/a.md"); }\n' >crates/d/tests/reads.rs
  printf '// docs/a.md in a comment\n/* README.md in a /* nested */ comment */\nfn g() { let _ = "crates/d/README.md"; }\n' >crates/d/tests/quiet.rs
  printf 'pub fn s() -> char { \x27"\x27 }\n' >crates/d/src/lib.rs
  printf 'demo\treads\t../../docs/a.md\t1\treads\n' >ci/list.tsv
  git_ init -q .; git_ add -A; git_ commit -qm t
}
expect() { # NAME WANT(ok|refused) [PATTERN...]: every pattern in the refusal
  local name=$1 want=$2 out rc p hit=1; shift 2
  git_ add -A >/dev/null 2>&1; git_ commit -qm t --allow-empty
  out=$(bash ci/route.sh check ci/list.tsv 2>&1); rc=$?
  for p in "$@"; do grep -qF -- "$p" <<<"$out" || hit=0; done
  if [ "$want" = ok ]; then [ $rc -eq 0 ] && ok "guard: $name" || bad "guard: $name: $out"
  elif [ $rc -ne 0 ] && [ $hit -eq 1 ]; then ok "guard: $name: refused ($(cut -c1-110 <<<"$out"))"
  else bad "guard: $name: rc=$rc out=$out"; fi
}
inv; expect "the listed reader passes; comments, a crate path and a char quote are ignored" ok
inv; printf 'fn h() { let _ = r#"see docs/a.md"#; let _ = format!("{root}/docs/a.md"); }\n' >crates/d/tests/more.rs
expect "a raw string and a placeholder path, unlisted, are refused by name" refused "demo more {root}/docs/a.md"
inv; printf 'fn h() { let _ = root().join("docs").join("x"); }\n' >crates/d/tests/walk.rs
expect "a join of \"docs\" is refused by name" refused "demo walk docs"
inv; printf 'fn h() { let _ = "LICENSE"; let _ = "README.md"; }\n' >crates/d/tests/bare.rs
expect "a bare root name is refused by name" refused "demo bare README.md"
inv; printf 'pub fn r() -> &str { "docs/a.md" }\n' >crates/d/tests/common/mod.rs; printf 'mod common;\n' >crates/d/tests/uses.rs
expect "a helper module's literal is charged to the binary that includes it" refused "demo uses docs/a.md"
inv; printf 'pub fn r() -> &str { "docs/a.md" }\n' >crates/d/tests/common/mod.rs
expect "a helper no binary includes is refused as unmapped" refused "unmapped! crates/d/tests/common/mod.rs" "no docs-only run can judge"
inv; printf 'pub const D: &str = include_str!(\n    "../../../docs/a.md"\n);\n' >>crates/d/src/lib.rs
expect "an include_str! of a docs-only path is refused" refused "include! crates/d/src/lib.rs docs/a.md" "no docs-only run can judge"
inv; printf '#[path = "../../../docs/gen.rs"]\npub mod gen;\npub const R: &str = "docs/a.md";\n' >>crates/d/src/lib.rs; echo 'pub fn f() {}' >docs/gen.rs
expect "production src/ naming a docs-only path (a #[path] module, a constant) is refused" refused "src! crates/d/src/lib.rs" "no docs-only run can judge"
inv; printf 'fn h() { let _ = "../../docs/a.md"; let _ = "../../docs/a.md"; }\n' >crates/d/tests/reads.rs
expect "a second use of a listed literal changes its count and is refused" refused "demo reads ../../docs/a.md 2"
inv; printf '#[path = "common/stub.rs"]\nmod stub;\n' >crates/d/tests/viapath.rs; printf 'pub fn r() -> &str { "docs/a.md" }\n' >crates/d/tests/common/stub.rs; printf 'mod common;\n' >crates/d/tests/viamod.rs
expect "a helper included by #[path] is charged to that binary too" refused "demo viapath docs/a.md"
inv; printf 'fn h() { let _ = cr"x\\"; let _ = "docs\\x2fa.md"; let _ = "\\u{64}ocs/a.md"; }\n' >crates/d/tests/esc.rs
expect "escapes decoded, cr raw strings: \\x2f and \\u{64} found" refused "demo esc docs/a.md 2"
inv; printf 'fn h() { let _ = "../../do\\\n     cs/a.md"; }\n' >crates/d/tests/cont.rs
expect "a line continuation joined" refused "demo cont ../../docs/a.md"
inv; mkdir -p fab/b; echo o >fab/b/ORDER.md; printf 'fn h() { let _ = std::fs::read_dir("../../fab/b"); }\n' >crates/d/tests/walkfab.rs
expect "a walker of a fab directory holding a document is refused" refused "demo walkfab ../../fab/b"
inv; mkdir -p boards/x/src; printf 'const R: &str = include_str!("../../../README.md");\n' >boards/x/src/lib.rs
expect "a Rust source outside crates/ naming a document is refused" refused "boards/x/src/lib.rs" "no docs-only run can judge"
inv; printf 'fn main() { println!("cargo:rerun-if-changed=../../README.md"); let _ = "../../README.md"; }\n' >crates/d/build.rs
expect "a build script naming a root document is refused" refused "build! crates/d/build.rs" "no docs-only run can judge"
inv; mkdir -p bridge/src; printf 'fn f() { let _ = "docs/a.md"; }\n' >bridge/src/main.rs
expect "the bridge naming a document is refused" refused "bridge! bridge/src/main.rs" "no docs-only run can judge"
inv; printf 'demo\tgone\tdocs/a.md\t1\treads\n' >>ci/list.tsv
expect "a row the inventory does not find is refused" refused "demo gone docs/a.md"
inv; printf 'demo\treads\t../../docs/a.md\treads\n' >ci/list.tsv
expect "a malformed row is refused" refused "want package<TAB>target<TAB>literal<TAB>occurrences<TAB>reads|cites"
# AET-WO-1917 (4), the anchored reading: a literal with a format placeholder or a trailing "/" that holds a docs-only
# anchor and matches a docs-only path, directory or name once each placeholder reads as any run of characters.
winv() { inv; mkdir -p docs/work-orders docs/reviews fab/b; echo w >docs/work-orders/W.md; echo r >docs/reviews/R.md; echo o >fab/b/ORDER.md; }
wplant() { printf 'fn f(x: &str) { let _ = %s; }\n' "$1" >crates/d/tests/w.rs; }
wrefused() { # NAME RUST-EXPRESSION LITERAL
  winv; wplant "$2"; expect "placeholder/slash: $1" refused "demo w $3"
}
wrefused "positional placeholder in a file name" 'format!("docs/work-orders/{}.md", x)' 'docs/work-orders/{}.md'
wrefused "named placeholder in a file name" 'format!("docs/work-orders/{x}.md")' 'docs/work-orders/{x}.md'
wrefused "placeholder as a directory" 'format!("docs/{}/W.md", x)' 'docs/{}/W.md'
wrefused "placeholder after docs/" 'format!("docs/{}", x)' 'docs/{}'
wrefused "prefix placeholder, docs/, placeholder" 'format!("{}/docs/{}.md", x, x)' '{}/docs/{}.md'
wrefused "../../ then a placeholder" 'format!("../../docs/reviews/{}", x)' '../../docs/reviews/{}'
wrefused "trailing slash on a docs directory" '"docs/reviews/"' 'docs/reviews/'
wrefused "trailing slash on docs" '"docs/"' 'docs/'
wrefused "../../ and a trailing slash" '"../../docs/work-orders/"' '../../docs/work-orders/'
wrefused "fab directory with a placeholder" 'format!("fab/{}/ORDER.md", x)' 'fab/{}/ORDER.md'
wrefused "fab directory, trailing slash" '"fab/b/"' 'fab/b/'
wrefused "placeholder stem of a root document" 'format!("{}.md", x)' '{}.md'
wrefused "README with a placeholder suffix" 'format!("README{}", x)' 'README{}'
wrefused "placeholders around a slash, anchored by .md" 'format!("{}/{}.md", x, x)' '{}/{}.md'
wrefused "a debug placeholder" 'format!("docs/{:?}", x)' 'docs/{:?}'
wrefused "a placeholder crossing a slash" 'format!("docs/{}.md", x)' 'docs/{}.md'
wrefused "a trailing slash run" '"docs//"' 'docs//'
winv; wplant 'format!("{}/{}", x, x)'; expect "an unanchored all-placeholder path is not reported" ok
winv; wplant '"{}"'; expect "a bare placeholder is not reported" ok
winv; wplant '"FAB-NOTES.md states {want}"'; expect "anchored by .md but matching no docs-only path is not reported" ok
winv; wplant 'format!("crates/d/{}", x)'; expect "an unanchored crate path with a placeholder is not reported" ok
winv; wplant '"crates/d/src/"'; expect "a trailing slash on a non-docs directory is not reported" ok
winv; wplant '"docs{{x}}"'; expect "escaped braces beside docs are not a placeholder" ok
winv; wplant '"docs/a{{}}.md/"'; expect "escaped braces read as literal braces, not dropped (docs/a.md is not named)" ok
winv; wplant '"docs/a{{x}}.md/"'; expect "escaped braces read as literal braces, not a placeholder run" ok
wrefused "a document name matched by its basename only" 'format!("W{}.md", x)' 'W{}.md'
wrefused "a root name stem matched by the bare name only" 'format!("LICENSE{}", x)' 'LICENSE{}'
winv; wplant '"docs/a.md{{/"'; expect "an escaped open brace is a brace, not dropped" ok
winv; wplant '"docs/a.md}}/"'; expect "an escaped close brace is a brace, not dropped" ok
winv; wplant 'format!("rs/W.md{}", x)'; expect "a match must start at the literal's start (not a suffix of a path)" ok
winv; wplant '"docs/a.m/"'; expect "a match must reach the literal's end (not a prefix of a path)" ok
winv; wplant '"docs/.{x}"'; expect "regex metacharacters in a literal are matched literally (a dot is not any character)" ok

inv; git_ rm -q docs/a.md README.md
expect "a tree with no docs-only file is refused" refused "no docs-only file"

cd "$here" || exit 1
[ "$fail" -eq 0 ] && echo "test-route: all passed" || { echo "test-route: FAILED"; exit 1; }
