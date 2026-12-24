#!/usr/bin/env python3
"""AET-WO-4420 stage A: the components-order plant's mutants (architect, 2026-12-24T19:19Z), one per guard it adds.
Writes each mutant of container/tool-manifest.sh into OUT. Run each in a fresh container of the built image (the plant
writes /opt/rustup): no-change and no-restore as `sh M planted /TOOLS-MANIFEST /container/TOOLS`; components-unbound
with the manifest and pins it writes itself (`sh M write /tmp/mm; grep -v '^file ' /tmp/mm >/tmp/pp; sh M planted
/tmp/mm /tmp/pp`), as an image built with it would carry them. Each must exit non-zero. Usage: mutants-components.py OUT"""
import sys
src = open("container/tool-manifest.sh").read()
MUTANTS = {
    "no-change": ('  sort -r "$w/components" >"$c"\n', '  sort "$w/components" >"$c"\n'),
    "no-restore": ('  cp -p "$w/components" "$c"\n  cmp', '  : \n  cmp'),
    "components-unbound": ('cargo) echo /opt/cargo/bin/cargo; find "$STABLE" -type f ;;',
                           'cargo) echo /opt/cargo/bin/cargo; find "$STABLE" -type f ! -name components ;;'),
}
for name, (a, b) in MUTANTS.items():
    assert src.count(a) == 1, name
    open(f"{sys.argv[1]}/{name}.sh", "w").write(src.replace(a, b))
