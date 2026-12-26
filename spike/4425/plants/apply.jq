# input: {base_doc, edits}; RFC 6902 subset: add / remove / replace, JSON pointers
def ptr: if . == "" then [] else ltrimstr("/") | split("/") | map(gsub("~1";"/") | gsub("~0";"~")) end;
def resolve($doc; $toks):
  reduce $toks[] as $t ({p: [], d: $doc};
    if (.d | type) == "array" then
      (if $t == "-" then (.d | length) else ($t | tonumber) end) as $i
      | {p: (.p + [$i]), d: (.d[$i]?)}
    else {p: (.p + [$t]), d: (.d[$t]?)} end) | .p;
def op($e):
  ($e.path | ptr) as $toks
  | resolve(.; $toks) as $p
  | if $e.op == "replace" then
      (if getpath($p) == null and ($p | length) > 0 and (getpath($p[:-1]) | type) == "object" and (getpath($p[:-1]) | has($p[-1]) | not) then error("replace: no such member \($e.path)") else setpath($p; $e.value) end)
    elif $e.op == "add" then
      ($p[:-1]) as $parent
      | if ($p | length) > 0 and (getpath($parent) | type) == "array"
        then setpath($parent; getpath($parent)[:$p[-1]] + [$e.value] + getpath($parent)[$p[-1]:])
        else setpath($p; $e.value) end
    elif $e.op == "remove" then delpaths([$p])
    else error("unknown op \($e.op)") end;
.edits as $edits | reduce $edits[] as $e (.doc; op($e))
