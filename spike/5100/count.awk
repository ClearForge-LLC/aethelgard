# AET-WO-5100: the count column of places.tsv. A place is counted once, as a leaf: a row whose span holds another
# row of the same file is a container (its items carry the classes), and a row starting on the same line of the
# same file as an earlier row is a duplicate (a recall find of an item the scan already held). A `fn` is never a
# container: an item declared inside a function body (a `static` cell) is part of that function. Two passes, one file.
BEGIN { FS = OFS = "\t" }
FNR == 1 { if (NR == 1) next; print $0, "count"; next }
NR == FNR {
  if ($4 !~ /^L[0-9]+-L?[0-9]+$/) next
  split($3, p, ":"); s = $4; gsub(/L/, "", s); split(s, b, "-")
  n++; f[n] = p[1]; lo[n] = b[1] + 0; hi[n] = b[2] + 0; id[n] = $1; k[n] = $5; next
}
{
  c = "yes"
  for (i = 1; i <= n; i++) if (id[i] == $1) { me = i; break }
  if ($4 ~ /^L[0-9]+-L?[0-9]+$/) {
    for (j = 1; j <= n; j++) {
      if (j == me || f[j] != f[me]) continue
      if (lo[j] == lo[me] && j < me) { c = "dup:" id[j]; break }
      if (lo[j] <= lo[me] && hi[me] <= hi[j] && k[j] == "fn" && !(lo[j] == lo[me] && hi[j] == hi[me])) { c = "in-fn:" id[j]; break }
      if (lo[me] <= lo[j] && hi[j] <= hi[me] && !(lo[j] == lo[me] && hi[j] == hi[me]) && k[me] != "fn") c = "container"
    }
  }
  print $0, c
}
