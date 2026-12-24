#!/usr/bin/env bash
# AET-WO-4419 Q7 (a): `verify` on sentinel-01-minimal and sentinel-03, each spec at a fixed path (a verdict names its
# input's path), printing `<example> verify <exit> <sha256 of stdout> <wall s> max_capture_files=<n>`. A poller lists
# every capture directory under the run's TMPDIR every 20 ms and keeps the most regular files any one held: the
# measured count N3's cap is set from (the ruling's Q5 (a)). Run in the pinned image only, under the suite lock.
#   verify.sh BIN TAG [NAMES]   (default: sentinel-01-minimal sentinel-03)
set -euo pipefail
[ -e /run/.containerenv ] || { echo "verify.sh: not in a container; refusing" >&2; exit 2; }
bin=$1 tag=$2
work=/opt/v
mkdir -p -m 711 "$work"
for name in ${3:-sentinel-01-minimal sentinel-03}; do
  cp "/repo/examples/$name.json" "$work/$name.json"
  tmp=$work/t-$name-$tag
  mkdir -m 711 "$tmp"
  max=$work/max-$name-$tag
  echo 0 >"$max"
  (
    while :; do
      # A directory removed mid-find fails the pipeline: never the poller's end (it ran under set -e).
      n=$(find "$tmp" -type d -name 'capture*' -exec sh -c 'find "$1" -maxdepth 1 -type f | wc -l' _ {} \; 2>/dev/null | sort -n | tail -1) || true
      [ -n "$n" ] && [ "$n" -gt "$(cat "$max")" ] && echo "$n" >"$max"
      sleep 0.02
    done
  ) &
  poller=$!
  t0=$(date +%s)
  set +e
  stdout=$(TMPDIR="$tmp" "$bin" verify --spec "$work/$name.json" 2>"$work/$name.$tag.err")
  rc=$?
  set -e
  t1=$(date +%s)
  kill "$poller" 2>/dev/null || true
  wait "$poller" 2>/dev/null || true
  printf '%s verify %s %s %ss max_capture_files=%s load=%s\n' "$name" "$rc" \
    "$(printf '%s' "$stdout" | sha256sum | cut -c1-64)" "$((t1 - t0))" "$(cat "$max")" "$(cut -d' ' -f1-3 /proc/loadavg)"
  mkdir -p /repo/target/spike4419/verdicts
  printf '%s\n' "$stdout" >"/repo/target/spike4419/verdicts/$name.verify.$tag.json"
done
