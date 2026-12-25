#!/usr/bin/env python3
"""AET-WO-4425 Q4: from the sources' own kind arms, key every plant in all.jsonl by its enum and
variant, and write (1) the enumeration test's plant fixture and (2) its macro list's entries.

    python3 -I spike/4425/plants/enumerate.py FIXTURE_OUT LIST_OUT

FIXTURE_OUT is crates/aethelgard-cli/tests/fixtures/refusal-plants.jsonl; LIST_OUT is the kinds! invocations that
end crates/aethelgard-cli/tests/enumeration/mod.rs, after its harness (then rustfmt).

Each enum's variants are read from its definition, each variant's kind string from its kind()/name()
arm. A plant is keyed by the one variant whose kind string it names (rows 1-15 of all.jsonl are the
read, parse and CLI-check plants, keyed by hand below). A variant with no plant is unplantable, with
kinds.tsv's reason; one with neither is an error, as is a kind string two variants share.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
IR = ROOT / "crates/aethelgard-ir/src"

# (module key, file, enum name, kind fn's impl header, arm prefix)
ENUMS = [
    ("ir", "lib.rs", "IrValidationError", "impl IrValidationError", r"Self"),
    ("power", "power.rs", "Refusal", "impl Refusal", r"Self"),
    ("hse", "clock.rs", "HseRefusal", "impl HseRefusal", r"Self"),
    ("pwm", "motor.rs", "PwmRefusal", "impl PwmRefusal", r"Self"),
    ("pin_device", "pin_devices.rs", "PinKindOfRefusal", "impl PinKindOfRefusal", r"K"),
    ("radio", "radio.rs", "Kind", "impl Kind", r"Self"),
    ("offboard", "offboard.rs", "OffboardKind", "impl OffboardKind", r"Self"),
]
# the IR variants whose kind is a nested enum's
NESTED = {"Power", "Hse", "Pwm", "PinDevice", "Radio", "Offboard", "PinSpeedUnserved"}
# speeds::Refusal's kinds, named in lib.rs's PinSpeedUnserved arm
SPEEDS = re.compile(r"speeds::Refusal::(\w+) \{ \.\. \} => \"(\w+)\"")
# rows 1-15 of all.jsonl: the read, parse and CLI-check plants
HEAD = [
    "read::UnreadableInput",
    "ir::UnsupportedSchemaVersion",
    "ir::VariantMissing",
    "read::SchemaViolation",
    "read::InvalidJson",
    "cli::UnknownPart",
    "cli::UnwitnessedAcknowledgementStale",
    "cli::UnwitnessedAcknowledgementStale",
    "cli::ConditionAcknowledgementDrifted",
    "cli::OutlineTooSmall",
    "cli::LoadNamesUndrawnPart",
    "cli::LoadPartOffRail",
    "cli::UnwitnessedAcknowledgementStale",
    "cli::LoadPartOffRail",
    "cli::PartNotDrawable",
]
# refused outside `Specification::validate`: at the parse, and by the CLI's `drawable` check
PARSE = {"UnsupportedSchemaVersion", "VariantMissing"}
CHECK = {"PartNotDrawable": "cli::PartNotDrawable"}
# plants all.jsonl has no row for: one past the input cap (the test writes it), and the drop limit
# on a domain its load has no pin on (Q5, built after step 0)
EXTRA = [
    {"key": "read::InputTooLarge", "kind": "InputTooLarge", "oversize": True},
    {
        "key": "cli::SupplyTerminalMissing",
        "kind": "SupplyTerminalMissing",
        "base": "crates/aethelgard-cli/tests/fixtures/sentinel-03-unsplit.json",
        "edits": [
            {
                "op": "add",
                "path": "/power/drop_limits/-",
                "value": {"domain": "VDD_5V", "max_millivolts": 250, "source": "test: the limit"},
            }
        ],
    },
]


# the variant each shared kind string's plant reaches, by the enumeration test's in-process match
RESOLVED = {
    "UnknownDomain": "ir::UnknownDomain",
    "DuplicateReference": "ir::DuplicateReference",
    "SupplyOutsideSpeedTable": "ir::SupplyOutsideSpeedTable",
    "PowerPartUnknown": "power::PowerPartUnknown",
    "McuPinStructureUnheld": "offboard::McuPinStructureUnheld",
}


# the IR variants whose kind is a nested enum's, each matched by that enum's own exhaustive key
IR_NESTED = """
    Ir::Power { kind, .. } => power::key(kind),
    Ir::Hse(r) => hse::key(r),
    Ir::Pwm(r) => pwm::key(r),
    Ir::PinDevice(r) => pin_device::key(&r.kind),
    Ir::Radio(r) => radio::key(&r.kind),
    Ir::Offboard(r) => offboard::key(&r.kind),
    Ir::PinSpeedUnserved { refusal, .. } => speeds::key(refusal),
"""
# a variant sharing its kind string with another, with no plant yet: the test refuses a PENDING reason
PENDING = {}
# step 1's plants for the variants step 0 left without one (each proved by the test's in-process match)
FOUND = [
    ("ir::EmitterReference", "DuplicateReference", "examples/sentinel-01-minimal.json",
     [{"op": "replace", "path": "/i2c_devices/1/reference", "value": "u1"}]),
    ("pin_device::UnknownDomain", "UnknownDomain", "crates/aethelgard-ir/tests/fixtures/d1-drv8876.json",
     [{"op": "replace", "path": "/pin_devices/0/supplies/VM", "value": "NOPE"}]),
    ("pin_device::PassivePartUnknown", "PowerPartUnknown", "crates/aethelgard-ir/tests/fixtures/d1-drv8876.json",
     [{"op": "replace", "path": "/pin_devices/0/analog/0/transfer/current_output/reservoir/part", "value": "CRCW0603_F_K"}]),
    ("pin_device::McuPinStructureUnheld", "McuPinStructureUnheld", "crates/aethelgard-ir/tests/fixtures/d1-drv8876.json",
     [{"op": "add", "path": "/voltage_domains/-", "value": {"id": "V5", "nominal_millivolts": 5000, "tolerance_permille": 50}},
      {"op": "replace", "path": "/pin_devices/0/signals/1/pull/resistor/to", "value": "V5"},
      {"op": "replace", "path": "/pin_devices/0/signals/1/pin", "value": "PZ1"}]),
    ("offboard::PowerPartUnknown", "PowerPartUnknown", "crates/aethelgard-cli/tests/fixtures/motors-pwm.json",
     [{"op": "replace", "path": "/motor_outputs/0/pull/link/part", "value": "CRCW0603_F_K"}]),
    ("ir::PinCapacitanceBelowTypical", "PinCapacitanceBelowTypical", "examples/sentinel-03.json",
     [{"op": "replace", "path": "/spi_devices/1/pin_capacitance/declared/femtofarads", "value": 9000}]),
    ("ir::MotorTiming", "MotorTiming", "crates/aethelgard-cli/tests/fixtures/motors-pwm.json",
     [{"op": "replace", "path": "/motor_outputs/0/pwm/rate_hz", "value": 10}]),
    ("ir::OffDomainAboveLimit", "OffDomainAboveLimit", "crates/aethelgard-ir/tests/fixtures/d1-drv8876.json",
     [{"op": "replace", "path": "/pin_devices/0/analog/0/transfer/current_output/resistor/ohms", "value": 1500}]),
    ("ir::SerialBaudOutOfRange", "SerialBaudOutOfRange", "examples/sentinel-01-minimal.json",
     [{"op": "replace", "path": "/serial_ports/0/role", "value": "gps"},
      {"op": "replace", "path": "/serial_ports/0/framing/baud", "value": 5000000}]),
    ("ir::SerialBaudTolerance", "SerialBaudTolerance", "examples/sentinel-01-minimal.json",
     [{"op": "replace", "path": "/serial_ports/0/peer_deviation_ppm", "value": 50000}]),
]
UNPLANTABLE = {
    "speeds::SupplyOutsideTable": "unplantable: only from SolvedTopology::validate (speeds.rs:153, OutputSpeeds::band, through solve::pin_speed; wrapped as PinSpeedUnserved only at lib.rs:5116 in validate_pin_speeds); a specification's SPI supply outside the table is refused first by solve_static as the top-level SupplyOutsideSpeedTable (lib.rs:3656-3665)",
}


def variants(text, enum):
    m = re.search(r"^pub enum " + enum + r" \{\n(.*?)^\}", text, re.S | re.M)
    return re.findall(r"^    ([A-Z][A-Za-z0-9]*)\b", m.group(1), re.M)


def kinds(text, impl, prefix):
    i = text.index("\n" + impl + " {")
    j = text.index("\n}\n", i)
    body, out, last = text[i:j], {}, 0
    # each arm is the text before its `=> "Kind"` (rustfmt may brace it; an arm may join variants by `|`)
    for m in re.finditer(r"=>\s*\{?\s*\"(\w+)\"", body):
        for v in re.findall(r"\b" + prefix + r"::(\w+)", body[last:m.start()]):
            out[v] = m.group(1)
        last = m.end()
    return out


def main():
    fixture_out, list_out = sys.argv[1:3]
    by_kind = {}
    lists = {}
    for key, file, enum, impl, prefix in ENUMS:
        text = (IR / file).read_text()
        vs = variants(text, enum)
        ks = kinds(text, impl, prefix)
        lists[key] = vs
        for v in vs:
            if key == "ir" and v in NESTED:
                continue
            if v not in ks:
                sys.exit(f"{key}::{v}: no kind arm")
            by_kind.setdefault(ks[v], []).append(f"{key}::{v}")
    lib = (IR / "lib.rs").read_text()
    lists["speeds"] = variants((IR / "speeds.rs").read_text(), "Refusal")
    for v, k in SPEEDS.findall(lib):
        by_kind.setdefault(k, []).append(f"speeds::{v}")
    # a kind string two variants share names neither: its plant is keyed here by RESOLVED (each checked
    # by the test's in-process match), and a sharing variant with no plant needs its own or a reason
    shared = {k: v for k, v in by_kind.items() if len(v) > 1}
    for k, vs in shared.items():
        if k not in RESOLVED:
            sys.exit(f"{k}: shared by {vs}, and RESOLVED names none")
        by_kind[k] = [RESOLVED[k]]

    rows = [json.loads(l) for l in (ROOT / "spike/4425/plants/all.jsonl").read_text().splitlines() if l]
    plants, unplanted = [], {}
    for i, row in enumerate(rows):
        key = HEAD[i] if i < len(HEAD) else by_kind[row["kind"]][0]
        if "unplanted" in row:
            unplanted[key] = row["unplanted"]
            continue
        out = {"key": key, "kind": row["kind"]}
        out.update({k: row[k] for k in ("raw", "file", "base", "edits") if k in row})
        plants.append(out)
    # the kinds.tsv reasons of the kinds all.jsonl lists no row for
    for line in (ROOT / "spike/4425/kinds.tsv").read_text().splitlines()[1:]:
        f = line.split("\t")
        if f[1] == "ir" and f[10].startswith("unplantable"):
            unplanted.setdefault(by_kind[f[0]][0], f[10])
    plants += EXTRA
    plants += [{"key": k, "kind": kind, "base": b, "edits": e} for k, kind, b, e in FOUND]
    unplanted.update(UNPLANTABLE)
    planted = {p["key"] for p in plants}

    with open(fixture_out, "w") as out:
        for p in plants:
            out.write(json.dumps(p, ensure_ascii=False, separators=(",", ":")) + "\n")
    missing = []
    enum_of = {"ir": "Ir", "power": "Power", "hse": "Hse", "pwm": "Pwm", "pin_device": "PinDevice",
               "radio": "Radio", "offboard": "Offboard", "speeds": "Speeds"}
    with open(list_out, "w") as out:
        for key in ["ir", "power", "hse", "pwm", "pin_device", "radio", "offboard", "speeds"]:
            out.write(f"kinds!({key}: {enum_of[key]}, nested {{{IR_NESTED if key == 'ir' else ''}}}, {{\n")
            for v in lists[key]:
                k = f"{key}::{v}"
                if key == "ir" and v in NESTED:
                    continue
                elif key == "ir" and v in PARSE:
                    out.write(f"    {v} => parse,\n")
                elif key == "ir" and v in CHECK and CHECK[v] in planted:
                    out.write(f"    {v} => check,\n")
                elif k in planted:
                    out.write(f"    {v} => plant,\n")
                elif k in unplanted:
                    out.write(f"    {v} => unplantable({json.dumps(unplanted[k], ensure_ascii=False)}),\n")
                elif k in PENDING:
                    out.write(f"    {v} => unplantable({json.dumps('PENDING: ' + PENDING[k])}),\n")
                else:
                    missing.append(k)
            out.write("});\n")
    if missing:
        sys.exit(f"neither planted nor unplantable: {missing}")
    print(f"{len(plants)} plants, {len(unplanted)} unplantable, keys planted {len(planted)}")


main()
