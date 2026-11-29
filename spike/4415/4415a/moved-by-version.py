"""AET-WO-4415a, the 06:53Z Q7 ruling: each file the bump moves moves by its version alone.

For every file changed against BASE, its BASE text with only (a) each specification's version line
FROM -> TO and (b) every committed specification's sha256 at BASE -> its sha256 now substituted must be
the file now, byte for byte. Prints one line per file and exits 1 on any other change.
Usage: python3 -I moved-by-version.py BASE FROM TO   (from the repository root)
"""
import hashlib
import subprocess
import sys

base, old, new = sys.argv[1], sys.argv[2], sys.argv[3]


def git(*a):
    return subprocess.run(["git", *a], check=True, capture_output=True).stdout


changed = git("diff", "--name-only", base, "--").decode().split()
specs = [
    f
    for f in git("ls-files", "*.json").decode().split()
    if f'\n  "schema_version": {new},\n'.encode() in open(f, "rb").read()
]
subs = {}
for f in specs:
    before = git("show", f"{base}:{f}")
    after = open(f, "rb").read()
    subs[hashlib.sha256(before).hexdigest().encode()] = hashlib.sha256(after).hexdigest().encode()
bad = 0
for f in changed:
    try:
        before = git("show", f"{base}:{f}")
    except subprocess.CalledProcessError:
        print(f"NEW      {f}")
        continue
    now = open(f, "rb").read()
    want = before.replace(f'\n  "schema_version": {old},\n'.encode(), f'\n  "schema_version": {new},\n'.encode())
    for a, b in subs.items():
        want = want.replace(a, b)
    ok = want == now
    bad += not ok
    print(f"{'version' if ok else 'OTHER  '}  {f}")
sys.exit(1 if bad else 0)
