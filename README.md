# Aethelgard

Aethelgard turns one written spec into a circuit board and the firmware that runs it. Then it tries to break both in simulation, before you pay to have anything made.

It is for people building a small embedded board, like a sensor board or a small flight controller. The spec names the board's microcontroller, parts, buses and pins, and the board and its firmware are checked together under injected electrical and software faults.

<!-- Picture: a photo of a real board built from Aethelgard's output goes here once one is available. Do not use a rendering or a generated image. -->

## Try it

- **With Docker:** run the [Quickstart](#quickstart) block below. It fetches a pinned reference specification and the engine image, emits the reference board, and shows it pass KiCad's electrical and design rule checks. Then it shows a pin claimed twice refused by name. CI runs exactly this block, so it can't drift from what works.
- **With Rust, no Docker:** `cargo install aethelgard-cli --version 0.3.0 --locked`. Only `validate` and `solve` work without the external tools ([Running it](#running-it)).
  - **Known false pass in 0.3.0: don't fabricate a board from a 0.3.0 verdict.** It predates the per-part supply judgements and passes Sentinel-03's withdrawn package ([`RELEASE-0.3.0.md`](RELEASE-0.3.0.md), top). The engine image in the Quickstart is the supported interface.

Today Aethelgard targets one microcontroller, the STM32H753 (every example uses it), and it is still in development.

## What works today

Aethelgard refuses to call a board or its firmware finished until the pair has survived simulated electrical and software faults together.

**Status:** phases P0 to P2 are complete. P3's work has merged, and its exit gate waits on the bench rows that need the sensors (first silicon ran on 2026-11-16: the generated firmware on a bought NUCLEO-H753ZI development board, rather than a board Aethelgard designed). P4's flight-controller work is under way. P5, a second chip family and firmware ecosystem judged as one combination (`docs/northstar.md` §3.1), waits on its trigger. **Use the engine image by its digest, as the Quickstart below does: it is the supported interface.** The crates.io release is 0.3.0 (2026-11-28), all eleven crates: `cargo install aethelgard-cli --version 0.3.0 --locked` installs `aethelgard`, which reads specification 31. Like every release it is a pinned snapshot with no update promise (`RUL-21`), and `main` moves past it. **0.3.0 has a known false pass: it predates the per-part supply judgements and passes Sentinel-03's withdrawn package, so don't fabricate from a 0.3.0 verdict (`RELEASE-0.3.0.md`, top).** From one specification, `aethelgard` does five things:

- solves the pin assignment;
- emits a schematic and a placed, routed board that pass KiCad's ERC and DRC;
- generates a typestate board crate whose register effects Kani proves (`aethelgard generate` writes it; `aethelgard verify` proves the generated harness);
- boots generated firmware in Renode;
- serves all of this over MCP.

P2 added analog co-simulation, fault campaigns, an archive that replays, and `attribute`, which names the electrical or software half a failure belongs to. **Its rise times are computed by ngspice from the specification's declared pull-up and capacitance bound, not measured on the routed board** (`docs/architecture.md` `RUL-19`); P3 added `extract`, an upper bound on each I2C line's capacitance read from the routed board and judged against that declared bound, as a gate of `aethelgard verify`; `verify --fab-out` writes the reference probe's fabrication package only when every gate passes, and its verdict names every file's hash. No board has been made from it; the bench comparison waits for the development board. The code is licensed `MIT OR Apache-2.0` (see `LICENSE-MIT` and `LICENSE-APACHE`). KiCad's vendored symbols and footprints, in `crates/aethelgard-kicad-lib`, stay `CC-BY-SA-4.0`. Boards emitted from them carry no obligation.

## Where to go

| I want to know | Read |
|---|---|
| Why this exists and what must stay true | [`docs/northstar.md`](docs/northstar.md) |
| What it is and how it is shaped | [`docs/architecture.md`](docs/architecture.md) |
| What order it gets built in, and what "done" means | [`docs/roadmap.md`](docs/roadmap.md) |
| The planning conversation these were synthesized from | [`docs/inputs/argon-session/`](docs/inputs/argon-session/) |

## Quickstart

With only Docker, `bash`, `curl` and `sha256sum`: this block fetches the pinned reference specification, pulls the engine image by digest, and shows the reference board pass ERC and DRC and a doubly-assigned pin refused by name. CI runs exactly this block (`.github/workflows/quickstart.yml`), so it cannot drift. The block is one subshell with `set -euo pipefail`, so pasted into a terminal it stops at the first failed check and never closes your shell.

<!-- quickstart:begin -->
```bash
(
set -euo pipefail
# Aethelgard 0.4.0's engine (commit 0cba8460), which reads specification 37.
IMAGE=ghcr.io/clearforge-llc/aethelgard@sha256:7db297fe508255201b9f79e0c77f76796449ade3e95f2bbcd24200579c56c404
SPEC=https://raw.githubusercontent.com/ClearForge-LLC/aethelgard/0cba84609c59fb761b9993af60fcaded5a0b5c2d/examples/sentinel-01-minimal.json

# The reference specification, checked against its hash.
curl -fsSL -o spec.json "$SPEC"
echo "f7f445a4b16c5938d26425702fb2f6a259f123ee8436b0a322e71774121f5747  spec.json" | sha256sum -c -

docker pull -q "$IMAGE"
# HOME is the run directory, so the CLI's scratch is private to you (AET-WO-1601).
ae() { docker run --rm --user "$(id -u):$(id -g)" -e HOME=/work -v "$PWD:/work" -w /work "$IMAGE" aethelgard "$@"; }

# Emit the schematic, bill of materials and routed board (exit 0).
emit=$(ae emit --file spec.json --out out); echo "$emit"
grep -q '"ok":true' <<< "$emit"

# ERC on the schematic: exit 0 and a pass verdict.
erc=$(ae check erc --schematic out/sentinel-01.kicad_sch); echo "$erc"
grep -q '"verdict":"pass"' <<< "$erc"

# DRC on the board, judged by the rules the specification declares (board.rules), with schematic parity.
drc=$(ae check drc --board out/sentinel-01.kicad_pcb --spec spec.json --schematic out/sentinel-01.kicad_sch); echo "$drc"
grep -q '"verdict":"pass"' <<< "$drc"
grep -q '"findings":\[\]' <<< "$drc"

# Claim one pin twice (the I2C data line and the flash chip select, both on PB9). solve refuses: exit 2.
docker run --rm --user "$(id -u):$(id -g)" -v "$PWD:/work" -w /work "$IMAGE" python3 -I -c '
import json
s = json.load(open("spec.json"))
s["i2c_buses"][0]["sda"]["pin"] = "PB9"
s["spi_devices"][0]["cs"]["pin"] = "PB9"
json.dump(s, open("double.json", "w"))'
rc=0; refused=$(ae solve --file double.json) || rc=$?; echo "$refused"
[ "$rc" -eq 2 ]
grep -q '"kind":"PinClaimedTwice"' <<< "$refused"
grep -q '"claimants":\["i2c_buses\[0\].sda","spi_devices\[0\].cs"\]' <<< "$refused"
echo "quickstart ok"
)
```
<!-- quickstart:end -->

**The promise end to end: `verify`.** This second block, run by CI the same way, gives the same reference specification one fault scenario (`pullup-2k2`) and runs `verify`. That covers every gate: ERC, DRC, `extract`, the Kani proofs, the firmware build, the twin's boot in Renode and the scenario's campaign under ngspice. It prints one verdict, `pass`. It takes a few minutes and needs only the engine image. It runs in a directory of its own made with `mkdir -m 700`, because `verify` refuses scratch that other users could write to (`ScratchUnsafe`).

<!-- quickstart-verify:begin -->
```bash
(
set -euo pipefail
# Aethelgard 0.4.0's engine (commit 0cba8460), with that commit's reference specification and one scenario.
IMAGE=ghcr.io/clearforge-llc/aethelgard@sha256:7db297fe508255201b9f79e0c77f76796449ade3e95f2bbcd24200579c56c404
SPEC=https://raw.githubusercontent.com/ClearForge-LLC/aethelgard/0cba84609c59fb761b9993af60fcaded5a0b5c2d/examples/sentinel-01-minimal.json
SCENARIO=https://raw.githubusercontent.com/ClearForge-LLC/aethelgard/0cba84609c59fb761b9993af60fcaded5a0b5c2d/scenarios/sentinel-01/pullup-2k2.json

# A directory only you can write. The scenario names its specification by the path ../../examples/sentinel-01-minimal.json.
[ ! -e verify-run ] || { echo "verify-run already exists: remove it, or run this in another directory" >&2; exit 1; }
mkdir -m 700 verify-run
cd verify-run
mkdir -p examples scenarios/sentinel-01
curl -fsSL -o examples/sentinel-01-minimal.json "$SPEC"
echo "f7f445a4b16c5938d26425702fb2f6a259f123ee8436b0a322e71774121f5747  examples/sentinel-01-minimal.json" | sha256sum -c -
curl -fsSL -o scenarios/sentinel-01/pullup-2k2.json "$SCENARIO"
echo "4b12bee7c65595619858e35345580662dbd8d5037119a99933d65e851c5c0c6c  scenarios/sentinel-01/pullup-2k2.json" | sha256sum -c -

docker pull -q "$IMAGE"
ae() { docker run --rm --user "$(id -u):$(id -g)" -e HOME=/work -v "$PWD:/work" -w /work "$IMAGE" aethelgard "$@"; }

# verify: every gate, then the scenario's campaign. Exit 0 and one verdict, pass; its first 200 bytes are shown.
ae verify --spec examples/sentinel-01-minimal.json --scenarios scenarios/sentinel-01/pullup-2k2.json > verdict.json
head -c 200 verdict.json; echo
[ "$(wc -l < verdict.json)" -eq 1 ]
grep -q '^{"ok":true,"verdict":"pass",' verdict.json
grep -q '"scenario":"pullup-2k2"' verdict.json
echo "verify ok"
)
```
<!-- quickstart-verify:end -->

## Running it

**From crates.io, with no image:** `cargo install aethelgard-cli --version 0.3.0 --locked`. `validate` and `solve` are pure Rust and need no external tool; the release reads specification 31:

```bash
aethelgard validate < examples/sentinel-01-minimal.json   # {"ok":true,...}, exit 0
```

Everything that runs KiCad, Renode, ngspice or Kani (`check erc`, `check drc`, the twin, `prove`, `verify`) needs those tools, which the image above carries, and runs them only inside the CLI's own sandbox; without them the CLI refuses with a named kind and a nonzero exit (the codes are in [`crates/aethelgard-cli/README.md`](crates/aethelgard-cli/README.md)). For a checked board, use the image.

From a clone (no step here needs Python: the few Python files in `ci/` and `container/` are helpers for CI and the image build, and nothing you build, run or test invokes them, `docs/architecture.md` `RUL-12`):

Check a specification. It prints one line of JSON and exits 0 when the specification is valid, nonzero otherwise; the codes are in [`crates/aethelgard-cli/README.md`](crates/aethelgard-cli/README.md).

```bash
cargo run -q -p aethelgard-cli -- validate < examples/sentinel-01-minimal.json
```

---

This README points; it does not define. The invariants, the rulings, and the phases each have exactly one home above, and a copy here would be a fourth place for the same fact to drift.
