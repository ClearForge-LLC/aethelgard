# AET-WO-4420 stage B, sized before it is built (ruling 2026-12-25T15:05Z)

Builder: aet4419, 2026-12-25, on `main` at `ea1cbb7e`. The ruling: "measure it first. If stage B with Amendment 1 is
over the ceiling, apply STOP.md §8's B1/B2 split, with the amendment in B2, without asking." The ceiling counts code
and tests, with plants as tests (#525). Fixtures, `container/TOOLS`, the package and spike records are reported
apart.

**The result:**
- **One PR is borderline.** The pieces below sum to about 1,630–2,480 counted lines, and with an allowance for CI
  wiring and fixture glue to 1,950–2,750, against the ~2,500 ceiling. It is not clearly over, so the split is my call
  under the ruling, made on the range's top.
- **Whichever way, CQ1 forces an image-first PR.** CQ1 (a) changes `container/tool-manifest.sh`'s roots, so the
  image writes another `/TOOLS-MANIFEST` and `container/TOOLS` moves. The engine's pins must equal the image that
  ci.yml's shards pull. So the image change publishes before any engine pin, as stage A's did.
- **The split I apply: every recorded field goes to B2.** Amendment 1 lands "as one header change, not two", and
  STOP.md §8 has the trace version move once.
  - B1's acceptance (WO §2: "a stub tool with the right `--version` output is refused by name") needs a refusal,
    not a recorded field.
  - So B1 records nothing new: no `tool.sha256` and no `stand_ins` field. B2 carries all of them, with the twin and
    Amendment 1.
  - That gives **one header change, one trace version (22) and one rebind**, all in B2.
  - My first draft put `tool.sha256` and `stand_ins` in B1. That would have been two header changes and two rebinds.

| PR | what | counted lines | verdicts |
|---|---|---|---|
| **B1a** | the image: `tool-manifest.sh`'s new roots (CQ1), `container/TOOLS` rewritten from the built image, plants for the new roots | 70–110 | none move (predicted below, measured before push) |
| **B1b** | the IMAGE bump; the engine's set pins and the tier-1 test holding them to `container/TOOLS`; `Tool::find` hashing the set and refusing by name (`ToolUnbound`, exit 4), the stock `.repl` files and the ngspice library included; one plant per tool; the `stand-ins` feature's run path; the refusal on `engine-image.yml`'s release binary | 470–710, about 550–800 with CI wiring | none move, if the bump moves no set file the campaign header hashes (predicted and measured at the bump) |
| **B2** | `tool.sha256` on every gate's verdict and `"stand_ins": true` where it applies; the twin field and the readers refusing a twin verdict without it; the header's `twin` row, trace 22, foreign replay through `check_archived` (Q9), image-fixed hashes only (Q10); Amendment 1 (entries per guard class, `Tviburi.cs`, the H7 group, row hashes, release and ledger to the trace) with its six plants | 1,090–1,660, about 1,300–1,850 with fixture glue | every guarded and stock twin verdict and the package move once, by `write` |

The other shape the architect can choose: B1b and B2 as one PR, at 1,560–2,370 counted lines plus glue. That is one
fewer PR and one fewer CI cycle, but it runs close to the ceiling.

## The pieces, as counted

Each piece was read at its site on `ea1cbb7e`:
- `run.rs:205-260`: `Tool`, with 17 `Tool::find` callers in six files;
- the 11 `tool_version` writers;
- `campaign.rs:1621-1668`: the header's tool rows and hashes;
- `aethelgard-chaos/src/event.rs`: `TRACE_CHANGES`;
- `campaign.rs:4785`: `check_archived`;
- `guard.rs`'s `class` and `retype` reading;
- `container/tool-manifest.sh`.

STOP.md §5 gives the stand-in counts: 274 tests run a stand-in. Those tests need the feature switched on, not
editing. The estimates count new or changed code plus tests; each range is my uncertainty, not a promise.

| piece | PR | code | tests and plants |
|---|---|---|---|
| CQ1 roots; the libngspice alias to the loader's `/lib` path; planted cases | B1a | 40–60 | 30–50 |
| The set pins beside `RENODE_BUILD`; a tier-1 test holding them to `container/TOOLS` | B1b | 60–90 | 50–80 |
| `Tool::find` hashes the set from `/TOOLS-MANIFEST` and refuses by name; stock `.repl` files and the ngspice library at their use | B1b | 150–220 | — |
| Per tool: a renamed stub with the right `--version` refused by its hash, plus a manifest swapped | B1b | — | 150–220 |
| The `stand-ins` feature's run path, the test builds taking it, the release-binary refusal | B1b | 40–60 | 20–40 |
| `tool.sha256` on 11 writers, and `doctor` | B2 | 80–120 | 40–60 |
| `"stand_ins": true` on verdict and header | B2 | 30–50 | 20–30 |
| The twin field and the readers (`verify`, `replay`, `attribute`, `propose`) | B2 | 120–180 | 80–120 |
| The header's `twin` row, trace 22, Q9, Q10 | B2 | 100–150 | 60–100 |
| Amendment 1's binding | B2 | 200–300 | 60–100 |
| Amendment 1's plants: (a), (b), (c), (d) by class, (d2) on `usart1`, and a second family reusing a guard class, each with a mutant | B2 | — | 300–450 |

## The F6 lesson, carried into B1a

**Predicted (written before the build):** B1a's image changes only the manifest's last layer, through
`tool-manifest.sh`. So:
- Every existing `file` line is unchanged, and only the new roots' lines and their `ldd` closures are added.
- The rustc sysroot's tree is unchanged.
- Six set lines move (each set grows), but no file the campaign header hashes moves. So the bump in B1b moves no
  verdict.

**Measured before B1a's push,** with B1a's script in the pinned image, not a local image build. The Dockerfile is
unchanged above the manifest layer.
- The old and new manifests' `file` lines, diffed: 47 added, and 1 removed, libngspice's `/usr/lib` line (its
  `/lib` line is among the added).
- `probe-opens.py` rerun against the new manifest, on both traces.
- The rest is CI's `check` on the built image. The cargo and rustc sets hold every file of the sysroot, so a rebuild
  that moves one is refused there.

**Before B1a fixes the roots, Sentinel-03 is traced too.** It drives more of Renode, so it is the run most likely to
open code the Sentinel-01 run did not, and a root found after B1a would cost another publish and bump.
