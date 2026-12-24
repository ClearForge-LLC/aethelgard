#!/usr/bin/env bash
# AET-WO-4419 stage 1: reproduces S1x and S2x with stand-in tools. Runs ONLY inside the pinned image
# under ~/bin/capped-run (a pids cap): a deep chain must never start on the bare host. Each run carries
# a marker unique to it, and survivors are counted from /proc inside the container, never by pattern
# on the host.
#
#   measure.sh s1x BIN DEPTH [storm|flea|fastflea]
#                                      check drc with a stand-in kicad-cli that leaves a DEPTH-deep setsid chain; with storm,
#                                      its tip then forks 2,000 sleeps as fast as it can; with flea or fastflea, no chain but
#                                      one process that starts its successor and exits, for ever
#   measure.sh s2x BIN PLANT [user]    check support with a stand-in that plants input.net as PLANT:
#                                      symlink | fifo | big | ok | direct (the tool copies the secret itself); "user" runs the CLI as uid 1000, not root
# Prints one `RESULT` line per run.
set -euo pipefail
[ -e /run/.containerenv ] || { echo "measure.sh: not in a container; refusing" >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd)
mode=$1 bin=$2
id="4419$(date +%s%N | tail -c 10)"
tb=/opt/tb-$id
mkdir -m 755 "$tb"
board_min=/root/in-$id/board.kicad_pcb

ms() { date +%s%3N; }

case $mode in
s1x)
  depth=$3 storm=${4:-}
  # Level n forks level n-1 in a new session and waits on it; the last sleeps. Every process's
  # cmdline holds the marker ($id). The tip marks the chain whole in the tool's TMPDIR.
  cat >"$tb/chain.sh" <<'EOF'
n=$1; m=$2
if [ "$n" -le 1 ]; then : >"$TMPDIR/ready-$m"; [ "$3" = storm ] || exec /bin/sleep "31337.$m"; i=0; while [ $i -lt 2000 ]; do /bin/sleep "31337.$m" & i=$((i + 1)); done; exec /bin/sleep "31337.$m"; fi
/usr/bin/setsid /bin/sh "$0" $((n - 1)) "$m" "$3" &
wait
EOF
  # flea: no chain. One process that starts its successor in a new session and exits at once, for ever.
  cat >"$tb/flea.sh" <<'EOF'
: >"$TMPDIR/ready-$1"
/usr/bin/setsid /bin/sh "$0" "$1" </dev/null >/dev/null 2>&1 &
EOF
  # fastflea: the same in bash with no exec: a function that forks itself and exits, so each
  # generation lives well under a millisecond (and keeps the marker in its cmdline).
  cat >"$tb/fastflea.sh" <<'EOF'
f() { f & exit 0; }
: >"$TMPDIR/ready-$1"
f
EOF
  start="/usr/bin/setsid /bin/sh $tb/chain.sh $depth $id $storm"
  [ "$storm" = flea ] && start="/usr/bin/setsid /bin/sh $tb/flea.sh $id"
  [ "$storm" = fastflea ] && start="/usr/bin/setsid /bin/bash $tb/fastflea.sh $id"
  cat >"$tb/kicad-cli" <<EOF
#!/bin/sh
if [ "\$1" = version ]; then printf '%s\n' '10.0.7'; exit 0; fi
out=; prev=
for a in "\$@"; do [ "\$prev" = -o ] && out=\$a; prev=\$a; done
$start </dev/null >/dev/null 2>&1 &
i=0; while [ ! -e "\$TMPDIR/ready-$id" ] && [ \$i -lt 1200 ]; do /bin/sleep 0.05; i=\$((i + 1)); done
[ -e "\$TMPDIR/ready-$id" ] || exit 91
cat >"\$out" <<'R'
{"\$schema":"https://schemas.kicad.org/drc.v1.json","coordinate_units":"mm","date":"2026-10-21T00:00:00+0000","ignored_checks":[],"included_severities":["error","warning"],"kicad_version":"10.0.7","source":"board.kicad_pcb","violations":[],"unconnected_items":[],"schematic_parity":[]}
R
exit 0
EOF
  chmod 755 "$tb/kicad-cli" "$tb/chain.sh" "$tb/flea.sh" "$tb/fastflea.sh"
  mkdir -m 700 -p "$(dirname "$board_min")"; mkdir -m 711 /opt/t-$id
  printf '(kicad_pcb (version 20240108))\n' >"$board_min"
  t0=$(ms)
  set +e
  out=$(env -i HOME=/root TMPDIR=/opt/t-$id PATH="$tb" "$bin" check drc --board "$board_min" 2>/root/err-$id)
  rc=$?
  set -e
  t1=$(ms)
  sleep 0.5
  n=0; ppids=; uids=
  for p in /proc/[0-9]*; do
    if tr '\0' ' ' <"$p/cmdline" 2>/dev/null | grep -q "$id"; then
      n=$((n + 1))
      ppids+="$(awk '{print $4}' "$p/stat" 2>/dev/null) "
      uids+="$(awk '/^Uid:/{print $2}' "$p/status" 2>/dev/null) "
    fi
  done
  verdict=$(printf '%s' "$out" | grep -o '"verdict":"[a-z]*"' | head -1 || true)
  echo "RESULT s1x depth=$depth${storm:+ $storm} rc=$rc $verdict ms=$((t1 - t0)) survivors=$n with_ppid_1=$(tr " " "\n" <<<"$ppids" | grep -cx 1 || true) uids=[$(tr ' ' '\n' <<<"$uids" | sort -u | xargs)] load=$(cut -d' ' -f1-3 /proc/loadavg)"
  [ "$rc" = 0 ] || head -c 600 /root/err-$id
  ;;
s2x)
  plant=$3 who=${4:-root}
  spec=/repo/examples/sentinel-01-minimal.json
  if [ "$who" = user ]; then home=/home/u-$id; else home=/root; fi
  in=$home/in-$id
  mkdir -m 755 -p "$in"
  "$bin" emit --file "$spec" --out "$in" >/dev/null
  sch=$(ls "$in"/*.kicad_sch) pcb=$(ls "$in"/*.kicad_pcb)
  # The secret: a root-only file (or, for "user", uid 1000's own file outside the tool's read set),
  # holding a netlist whose one net is named by the marker.
  mkdir -p "$home"
  secret=$home/secret-$id
  printf '(export (version "E")\n  (components (comp (ref "R1") (value "1k")))\n  (nets\n    (net (code "1") (name "SECRETNET-%s") (class "Default")\n      (node (ref "U9") (pin "1")))))\n' "$id" >"$secret"
  chmod 600 "$secret"
  case $plant in
    symlink) act="ln -s '$secret' \"\$out\"" ;;
    fifo) act="mkfifo \"\$out\"" ;;
    big) act="yes a | head -c 20971520 >\"\$out\"" ;;
    direct) act="cp '$secret' \"\$out\" || exit 0" ;;
    ok) act="cp $tb/ok.net \"\$out\"" ;;
    *) echo "unknown plant $plant" >&2; exit 2 ;;
  esac
  cp "$secret" $tb/ok.net; chmod 644 $tb/ok.net
  cat >"$tb/kicad-cli" <<EOF
#!/bin/sh
if [ "\$1" = version ]; then printf '%s\n' '10.0.7'; exit 0; fi
out=; prev=
for a in "\$@"; do [ "\$prev" = -o ] && out=\$a; prev=\$a; done
$act
exit 0
EOF
  chmod 755 "$tb/kicad-cli"
  if [ "$who" = user ]; then tmp=$home/t-$id; mkdir -m 700 -p "$tmp"; else tmp=/opt/t-$id; mkdir -m 711 "$tmp"; fi
  run=("$bin")
  if [ "$who" = user ]; then
    chown -R 1000:1000 "$home"
    chmod 755 "$in" && chmod 644 "$in"/*
    run=("$(command -v chroot)" --userspec=1000:1000 --groups=1000 --skip-chdir / "$bin")
  fi
  t0=$(ms)
  set +e
  out=$(timeout 15 env -i HOME="$home" TMPDIR="$tmp" PATH="$tb" "${run[@]}" check support --schematic "$sch" --board "$pcb" --spec "$spec" 2>/root/err-$id)
  rc=$?
  set -e
  t1=$(ms)
  leaked=no
  grep -q "SECRETNET-$id" <<<"$out" && leaked=yes
  echo "RESULT s2x plant=$plant as=$who rc=$rc ms=$((t1 - t0)) secret_in_stdout=$leaked load=$(cut -d' ' -f1-3 /proc/loadavg)"
  echo "  stdout: $(head -c 400 <<<"$out")"
  ;;
*) echo "usage: measure.sh s1x BIN DEPTH | s2x BIN PLANT [user]" >&2; exit 2 ;;
esac
