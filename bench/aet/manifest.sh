# AET-WO-3311 (D): the package ELF's sha256, read from the copy of fab/sentinel-01-bench/package/MANIFEST.json the kit
# is delivered with. That copy is made at delivery and never committed in bench/aet/, so MANIFEST.json stays the one
# binding of the ELF that the kit reads (AET-WO-3310 F26: a fifth copy is one more to move). Sourced by run.sh; the
# tier-1 test bench_board_tier1.rs holds what it reads to the test's own package_elf().
#
# manifest_sha FILE NAME: print the sha256 that FILE's top-level "files" object gives NAME, and fail unless there is
# exactly one such entry and it is 64 lower-case hex digits. awk only, no interval expressions (any POSIX awk).
manifest_sha() {
  awk -v n="\"$2\": \"" '
    /^  "files": [{]$/ { on = 1; next }
    on && /^  [}]/ { on = 0 }
    on && index($0, n) == 5 {
      s = substr($0, 5 + length(n)); sub(/",?$/, "", s)
      if (length(s) == 64 && s !~ /[^0-9a-f]/) { c++; v = s } else bad = 1
    }
    END { if (c != 1 || bad) exit 1; print v }' "$1"
}
