#!/bin/bash
# time.sh: Sentinel-03's emit on the dev profile, the 4414 way (/usr/bin/time, 3 runs each, load noted, one at a time).
set -u
b=$HOME/.cache/aet-4415/b; out=$b/time.tsv
printf 'run\twall\tuser\tsys\tmaxrss_kb\tload0\tload1\thash\n' > $out
for i in 1 2 3; do
  for spec_label in "main294-dev:examples/sentinel-03.json:main" "b-dev:examples/sentinel-03.json:b-uncapped" "b-dev:$b/s03-cap1500.json:b-capped1500"; do
    IFS=: read -r bin spec label <<<"$spec_label"
    o=$b/t/$label-$i; rm -rf $o; mkdir -p $o
    l0=$(cut -d' ' -f1 /proc/loadavg)
    /usr/bin/time -f '%e\t%U\t%S\t%M' -o $o/time $HOME/.cache/aet-4415/bin/aethelgard-$bin emit --file $spec --out $o/emit > $o/stdout 2> $o/stderr
    l1=$(cut -d' ' -f1 /proc/loadavg)
    h=$( (cd $o/emit && sha256sum *) | sha256sum | cut -c1-16)
    printf '%s-%s\t%s\t%s\t%s\t%s\n' "$label" "$i" "$(cat $o/time)" "$l0" "$l1" "$h" >> $out
    rm -rf $o/emit
  done
done
