#!/usr/bin/env bash
# AET-WO-1325 step 0, R4: plant one mounting hole in an emitted board, to find which gate refuses it at the base.
# The hole is one plated round pad with no net, 3.2 mm drill and 6.4 mm pad, modelled on KiCad's
# MountingHole_3.2mm_M3_Pad (from memory: no held copy of that footprint is vendored). The outline is widened
# by 12 mm on the right and the hole is centred 6 mm inside the new edge, so it overlaps no part.
#   plant-hole.sh IN OUT [board_only]
set -euo pipefail
in=$1 out=$2 attr="exclude_from_pos_files exclude_from_bom"
[ "${3:-}" = board_only ] && attr="board_only $attr"
awk -v attr="$attr" '
  /^\t\(gr_rect$/ { rect=1 }
  rect && /^\t\t\(start / { sx=$2; sy=$3; sub(/\)$/, "", sy) }
  rect && /^\t\t\(end / {
    ex=$2; ey=$3; sub(/\)$/, "", ey)
    nx=ex+12; cx=ex+6; cy=(sy+ey)/2
    print "\t\t(end " nx " " ey ")"; rect=0; done=1; next }
  { print }
  END {
    if (!done) { print "plant-hole: no gr_rect outline" > "/dev/stderr"; exit 2 }
    printf "HOLE_AT %s %s\n", cx, cy > "/dev/stderr"
  }' "$in" >"$out.tmp"
read -r _ cx cy < <(awk '/^\t\(gr_rect$/{r=1} r&&/^\t\t\(start /{sy=$3;sub(/\)$/,"",sy)} r&&/^\t\t\(end /{ex=$2;ey=$3;sub(/\)$/,"",ey);print "AT",ex+6,(sy+ey)/2;exit}' "$in")
fp=$(cat <<EOF
	(footprint "MountingHole:MountingHole_3.2mm_M3_Pad"
		(layer "F.Cu")
		(uuid "13250000-0000-4000-8000-000000000001")
		(at $cx $cy)
		(property "Reference" "H1"
			(at 0 -4.2 0)
			(layer "F.Fab")
			(effects (font (size 1 1) (thickness 0.15)))
		)
		(property "Value" "MountingHole_Pad"
			(at 0 4.2 0)
			(layer "F.Fab")
			(effects (font (size 1 1) (thickness 0.15)))
		)
		(attr $attr)
		(fp_circle (center 0 0) (end 3.45 0) (stroke (width 0.05) (type solid)) (fill no) (layer "F.CrtYd") (uuid "13250000-0000-4000-8000-000000000002"))
		(pad "1" thru_hole circle (at 0 0) (size 6.4 6.4) (drill 3.2) (layers "*.Cu" "*.Mask") (uuid "13250000-0000-4000-8000-000000000003"))
	)
EOF
)
# the footprint goes before the outline, as the emitter writes footprints first; a plane zone's corner on
# the old right edge moves to the new one, so each zone is still the board's outline (the reader's K6)
ex=$(awk '/^\t\(gr_rect$/{r=1} r&&/^\t\t\(end /{print $2; exit}' "$in")
awk -v fp="$fp" -v ex="$ex" '
  /^\t\(gr_rect$/ && !d { print fp; d=1 }
  /^\t\t\t\t\(xy / && $2 == ex { $0 = "\t\t\t\t(xy " (ex + 12) " " $3 }
  { print }' "$out.tmp" >"$out"
rm -f "$out.tmp"
