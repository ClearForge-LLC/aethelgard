# AET-WO-4425 (0): how a not-judged fact weighs on fabrication readiness (`roadmap.md:1566`): a proposal, not built

**The row:** a fact the engine reports but does not judge is neither a pass nor a fail, and `readiness` (the `--fab-out` gate, `readiness.rs:125`) says nothing about it. One ruling must cover two cases:

1. **`validate`'s `hse_load`** (`main.rs:376`, computed `:394-428`). For a crystal board, `validate` prints the series load, the row's CL and the stray that would make up the difference: Sentinel-03 9 pF, 12 pF, 3 pF. It is marked `judged: "not judged: no held source bounds Cs"`, with exit 0.
   - It is a fact of the specification and the tables.
   - `verify` and `readiness` never see it.
   - **The record says "ruled (a)":** `AET-WO-4418.FEEDBACK.md` I3 reads "Informational, exit 0 (ruled (a))". `roadmap.md:1566`'s "I3 (b), deferred" names the other option in `spike/4418/RESULTS.md:115`, waiting for `4240c`'s extract stray bound. That is a finding for the steering document, not for this proposal.
2. **`simulate --foreign`'s `foreign_dshot_period_unread`** (`renode/foreign.rs:714`, produced at ~:845 and ~:1760). It is an *error* finding, so its verdict is already `fail`. It fires when a declared-DShot timer's `PSC` or `ARR` is not in the image's read list, so its protocol is not judged.
   - It is a fact of a foreign ELF, outside the specification.
   - `verify` never runs `simulate --foreign`.

**What exists to carry a not-judged fact** (`readiness.rs`; `verify.rs`):
- **Acknowledged conditions.** A condition's text is hashed, and `acknowledge_conditions[].condition_sha256` must match. Drifted and stale are refused, and an unacknowledged condition blocks `--fab-out`.
- **Unwitnessed ledger rows**, each with its own acknowledgement.
- **The run outcome `not_verified`**, exit 7, as `DshotNotReached` uses it.
- **Plain refusals and findings.**

## Options

- **(a) A not-judged fact is a readiness condition.** It is listed, and `--fab-out` refuses until it is acknowledged by hash, like a crystal's or a supervisor's.
  - It fits `hse_load` exactly: `clock::conditions` already lists the crystal's conditions, so this adds one line of text and one id (`crystal_load_not_judged:<ref>`).
  - It does not fit the DShot case. Readiness has no foreign input, so `verify` would need the foreign verdict as an input, bound by sha256. That is a new input and a change to the verdict header.
- **(b) A not-judged fact refuses fabrication outright** until a held source lets it be judged. Nothing can acknowledge it.
  - This is the strictest reading of `INV-06`.
  - It blocks Sentinel-03's package today, since no held source bounds Cs, and so blocks `4500` on a datasheet hunt.
- **(c) It stays informational, listed once** in `verify`'s report under a `not_judged` list, and gates nothing.
  - It needs a field in the verdict header.
  - It leaves the row's complaint ("readiness says nothing") half answered: the fact is said, but it is not weighed.
- **(d) Split by where the fact lives.**
  - **A specification-level not-judged fact (`hse_load`, and any later one) takes (a):** a hash-bound condition that `--fab-out` refuses until it is acknowledged. The acknowledgement's text states why fabricating without the judgement is accepted.
  - **An image-level one (`foreign_dshot_period_unread`) stays where it is:** a `fail` in its own `simulate --foreign` verdict. It weighs on the flight package's readiness when that package exists (`4500`'s flight image). It does not weigh on the board's, which no foreign ELF enters.
  - Its weight is then also a gap in Aethelgard's own read list. That gap is closed by adding `PSC`/`ARR` to the list, which is a backlog row, not a readiness rule.

## Lean: (d)

- **It answers both cases with mechanisms that already exist.** The condition hash and the foreign verdict's `fail` are both there, so it adds no verdict-header field.
- **It keeps the board's readiness a function of the board's inputs.**
- **It is not a pass in either case:** one is refused until acknowledged in writing, and the other is a `fail`.
- **(b) costs more:** it is stricter but blocks `4500` on a source that may not exist. (a)'s DShot half needs a new input.
- **Cost of (d)'s first half, estimated from the code:** one condition in `clock::conditions` (`aethelgard-ir`). Sentinel-03's `acknowledge_conditions` would gain one entry and its hash. Sentinel-03's committed verdicts and `ci/expect/sentinel-03.json` would move by that one condition, as a deliberate, explained move.
- **To decide:** whether accepting a not-judged fact is the operator's statement (an acknowledgement, as conditions are) or the architect's (a ruling per board). (d) assumes the former, as `4418` I4 did for conditions.
