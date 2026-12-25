#!/usr/bin/env bash
# AET-WO-4420 (1): what kicad-cli and renode load beyond their found path, in the pinned image. Read-only.
set -u
[ -e /run/.containerenv ] || exit 2
echo "kicad-cli: $(ldd /usr/bin/kicad-cli | grep -c '=>') shared libraries, of them KiCad's own: $(ldd /usr/bin/kicad-cli | grep -ci 'kicad\|kiapi\|kicommon\|kigal')"
ldd /usr/bin/kicad-cli | grep -i 'kicad\|kicommon\|kigal\|kiapi' | sed 's/ (0x.*//'
for k in /usr/bin/_pcbnew.kiface /usr/bin/_eeschema.kiface; do echo "$k $(stat -c %s $k) $(sha256sum $k | cut -c1-64)"; done
echo "kicad-cli $(stat -c %s /usr/bin/kicad-cli) bytes against _pcbnew.kiface's $(stat -c %s /usr/bin/_pcbnew.kiface)"
echo "renode root: $(ls /opt/renode | wc -l) entries; coreclr: $(find /opt/renode -name 'libcoreclr.so' | head -1)"
ls /opt/renode | head -15
renode --version 2>&1 | head -3
echo "files under /opt/renode outside tviburi: $(find /opt/renode -type f -not -path '/opt/renode/tviburi/*' | wc -l)"
echo "dlls: $(find /opt/renode -name '*.dll' | wc -l), so: $(find /opt/renode -name '*.so' | wc -l)"
