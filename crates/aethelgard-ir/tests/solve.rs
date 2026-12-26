//! `solve` on a small synthetic `PinTable`: every refusal, the search order,
//! the reserved pins, determinism and the node budget. The real table is
//! tested through the CLI (`crates/aethelgard-cli/tests/solve_cli.rs`), since
//! this crate may depend on no other member.

use std::collections::BTreeMap;

mod common;

use aethelgard_ir::family::Family;
use common::devs;

use aethelgard_ir::{
    AnalogLine, I2cBus, IrValidationError, Mcu, NetConstraint, Pin, PinSource, PinTable,
    RESERVED_PINS, Signal, SolveError, SolvedTopology, Specification, SpiBus, SpiDevice, SpiLine,
    VoltageDomain, solve, solve_with_limit,
};

// `AET-WO-5105`: the held part. This file's tables are its own; before
// 5105 they were labelled `TEST_PART`, which `solve` solved as the H7's
// family (the default 5105 replaced with `PartNotModelled`).
const PART: &str = "STM32H753ZITx";
const HASH: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// The reference specification's declared board (`examples/sentinel-01-minimal.json`).
const BOARD: &str = r#"{"copper_layers": 2, "layers": [{"name": "F.Cu", "role": "signal", "net": null}, {"name": "B.Cu", "role": "signal", "net": null}], "stackup": {"finished_thickness_um": {"nominal": 1600, "min": 340, "max": 2000, "source": "AET-WO-1305 conditions: 1.6 mm declared; 0.34 mm = 2 x 70 um + 0.2 mm; 2.0 mm = 1.6 mm + 25 %"}, "dielectrics": [{"between": ["F.Cu", "B.Cu"], "min_thickness_um": 200, "source": "implied: the finished minimum 340 um less twice the copper maximum 70 um"}], "copper_max_um": {"value": 70, "source": "AET-WO-1305 condition: twice KiCad's default 35 um (2 oz)"}, "relative_permittivity_max_permille": {"value": 5400, "source": "the IPC-4101 FR-4 maximum, specified at 1 MHz"}}, "rules": {"clearance_um": 200, "track_width_um": 200, "via_drill_um": 300, "via_diameter_um": 600}}"#;

/// `(pin, [(signal, af)])`. Each reserved pin carries a signal the search
/// would otherwise take first, so a reserved pin assigned would show.
fn table_of(pins: &[(&str, &[(&str, u8)])]) -> PinTable {
    PinTable {
        part: PART.into(),
        package: "TEST".into(),
        source: PinSource {
            repository: "test".into(),
            commit: "test".into(),
            files: BTreeMap::new(),
        },
        pins: pins
            .iter()
            .enumerate()
            .map(|(i, (name, afs))| {
                let pin = Pin {
                    position: i as u16 + 1,
                    alternate_functions: afs.iter().map(|(s, af)| ((*s).into(), *af)).collect(),
                    ..Default::default()
                };
                ((*name).into(), pin)
            })
            .collect(),
    }
}

fn table() -> PinTable {
    table_of(&[
        ("PA0", &[]),
        ("PA1", &[]),
        ("PA13", &[("I2C1_SDA", 4), ("I2C3_SDA", 4), ("SPI1_SCK", 5)]),
        ("PA14", &[("I2C1_SCL", 4), ("I2C3_SCL", 4)]),
        ("PA5", &[("SPI1_SCK", 5), ("SPI3_SCK", 6)]),
        ("PA6", &[("SPI1_MISO", 5), ("SPI3_MISO", 6)]),
        ("PA7", &[("SPI1_MOSI", 5), ("SPI3_MOSI", 6)]),
        ("PB13", &[("SPI2_SCK", 5)]),
        ("PB14", &[("SPI2_MISO", 5)]),
        ("PB15", &[("SPI2_MOSI", 5)]),
        ("PB6", &[("I2C1_SCL", 4), ("I2C4_SCL", 6)]),
        ("PB7", &[("I2C1_SDA", 4), ("I2C4_SDA", 6)]),
        ("PB8", &[("I2C1_SCL", 4), ("I2C4_SCL", 6)]),
        ("PB9", &[("I2C1_SDA", 4), ("I2C4_SDA", 6)]),
        ("PC14", &[("I2C2_SDA", 4)]),
        ("PC15", &[("I2C2_SCL", 4)]),
        ("PF0", &[("I2C2_SDA", 4)]),
        ("PF1", &[("I2C2_SCL", 4)]),
        // I2C5 has an SDA and no SCL, so it is not offered.
        ("PJ0", &[("I2C5_SDA", 4)]),
    ])
}

fn signal(net: &str, pin: Option<&str>) -> Signal {
    Signal {
        net: net.into(),
        pin: pin.map(Into::into),
    }
}

fn i2c(id: &str) -> I2cBus {
    I2cBus {
        id: id.into(),
        peripheral: None,
        speed_hz: 400_000,
        pull_up_ohms: 2200,
        domain: "VDD_3V3".into(),
        sda: signal(&format!("{id}_SDA"), None),
        scl: signal(&format!("{id}_SCL"), None),
    }
}

fn spi(id: &str) -> SpiBus {
    SpiBus {
        id: id.into(),
        peripheral: None,
        speed_hz: 1_000_000,
        domain: "VDD_3V3".into(),
        sck: signal(&format!("{id}_SCK"), None),
        mosi: signal(&format!("{id}_MOSI"), None),
        miso: signal(&format!("{id}_MISO"), None),
    }
}

fn device(reference: &str, bus: &str) -> SpiDevice {
    SpiDevice {
        reference: reference.into(),
        // A part with a row (`AET-WO-1206` §1.8: a part without one is refused).
        part: "W25Q64JVxIQ".into(),
        supply: "VDD_3V3".into(),
        bus: bus.into(),
        cs: signal(&format!("{reference}_CS"), None),
        pin_capacitance: None,
        orientation: None,
    }
}

fn constraint(net: &str, rise_time_ns: u32) -> NetConstraint {
    NetConstraint {
        net_name: net.into(),
        max_capacitance_femtofarads: 100_000,
        max_rise_time_nanoseconds: rise_time_ns,
        impedance_ohms: None,
    }
}

/// Every I2C line gets a 300 ns constraint, so each bus's ceiling is 400 kHz,
/// its declared speed, unless a test changes it.
fn spec(
    i2c_buses: Vec<I2cBus>,
    spi_buses: Vec<SpiBus>,
    spi_devices: Vec<SpiDevice>,
) -> Specification {
    let mut net_constraints: Vec<NetConstraint> = i2c_buses
        .iter()
        .flat_map(|b| [constraint(&b.sda.net, 300), constraint(&b.scl.net, 300)])
        .collect();
    net_constraints.extend(spi_buses.iter().flat_map(|b| {
        [&b.sck.net, &b.mosi.net].map(|net| NetConstraint {
            net_name: net.clone(),
            max_capacitance_femtofarads: 30_000,
            max_rise_time_nanoseconds: 20,
            impedance_ohms: None,
        })
    }));
    // Every device is the flash, `nrnd` by its maker (`AET-WO-4211`): a board
    // that places it acknowledges it, and one that does not cannot.
    let accept_lifecycle = if spi_devices.is_empty() {
        serde_json::json!([])
    } else {
        serde_json::json!([{
            "part": "W25Q64JVxIQ",
            "status": "nrnd",
            "statement": "NRND by its maker; kept until AET-WO-4500 picks a flash (AET-WO-4211)"
        }])
    };
    // The device lists are private to the crate (`AET-WO-1204`), so the
    // specification is built from the JSON it reads.
    let json = serde_json::json!({
        "schema_version": aethelgard_ir::SPECIFICATION_SCHEMA_VERSION,
        "accept_lifecycle": accept_lifecycle,
        "acknowledge_unwitnessed": [],
        "net_classes": [],
        "diff_pairs": [],
        "power": null,
        "project_name": "t",
        "board": serde_json::from_str::<serde_json::Value>(BOARD).unwrap(),
        "mcu": Mcu { part: PART.into(), supply: "VDD_3V3".into(), hse: None, bor_level: 0, core_supply: aethelgard_ir::CoreSupply { mode: aethelgard_ir::vos::CoreSupplyMode::Ldo, source: "DS12117 Rev 10 sec. 3.5.1 p. 27".into() }, supply_source: Some(aethelgard_ir::SupplySource { connector: "J2".into(), pin: "1".into() }), reset_switch: false, foreign_clock: None, reset_supervisor: None, reserved_pins: vec![] },
        "voltage_domains": [VoltageDomain {
            id: "VDD_3V3".into(),
            nominal_millivolts: 3300,
            tolerance_permille: 50,
            fanout_max_um: None,
        }],
        "i2c_buses": i2c_buses,
        "spi_buses": spi_buses,
        "i2c_devices": [],
        "spi_devices": spi_devices,
        "connectors": [
            {"reference": "J1", "part": "SM06B-SRSS-TB", "standard": null, "pins": [
                {"pin": "1", "net": "VDD_3V3", "offboard": null},
                {"pin": "2", "net": null, "offboard": null},
                {"pin": "3", "net": null, "offboard": null},
                {"pin": "4", "net": "SWDIO", "offboard": null},
                {"pin": "5", "net": "SWCLK", "offboard": null},
                {"pin": "6", "net": "GND", "offboard": null}]},
            {"reference": "J2", "part": "SM04B-GHS-TB", "standard": null, "pins": [
                {"pin": "1", "net": "VDD_3V3", "offboard": null},
                {"pin": "2", "net": null, "offboard": null},
                {"pin": "3", "net": null, "offboard": null},
                {"pin": "4", "net": "GND", "offboard": null}]}
        ],
        "net_constraints": net_constraints,
        "motor_outputs": [],
        "serial_ports": [],
    });
    serde_json::from_value(json).expect("the fixture is a specification")
}

/// One I2C bus, one SPI bus with one device.
fn basic() -> Specification {
    spec(vec![i2c("I")], vec![spi("S")], vec![device("U1", "S")])
}

fn ok(s: &Specification) -> SolvedTopology {
    solve(s, &table(), HASH).expect("solvable")
}

fn refused(s: &Specification) -> SolveError {
    solve(s, &table(), HASH).expect_err("refused")
}

fn pin_of(t: &SolvedTopology, net: &str) -> String {
    t.assignments[net].pin.clone()
}

#[test]
fn basic_solves_in_the_fixed_order_and_validates() {
    let t = ok(&basic());
    assert_eq!(t.validate(), Ok(()));
    assert_eq!(t.specification_sha256, HASH);
    // I2C1 first; its first pins in key order, PA13/PA14 being reserved.
    let sda = &t.assignments["I_SDA"];
    assert_eq!(
        (
            sda.pin.as_str(),
            sda.peripheral.as_str(),
            sda.signal.as_str(),
            sda.alternate_function
        ),
        ("PB7", "I2C1", "I2C1_SDA", 4)
    );
    assert_eq!(pin_of(&t, "I_SCL"), "PB6");
    // SPI1 on PA5/PA7/PA6, never PA13.
    assert_eq!(t.assignments["S_SCK"].peripheral, "SPI1");
    assert_eq!(pin_of(&t, "S_SCK"), "PA5");
    assert_eq!(pin_of(&t, "S_MOSI"), "PA7");
    assert_eq!(pin_of(&t, "S_MISO"), "PA6");
    // cs last: the first free unreserved pin in key order.
    assert_eq!(
        t.gpio,
        BTreeMap::from([(
            "U1_CS".into(),
            aethelgard_ir::pin_devices::SolvedGpio::output(
                "PA0",
                aethelgard_ir::motor::Level::High
            )
        )])
    );
}

#[test]
fn two_solves_are_byte_identical() {
    let a = serde_json::to_string(&ok(&basic())).unwrap();
    let b = serde_json::to_string(&ok(&basic())).unwrap();
    assert_eq!(a, b);
}

#[test]
fn no_reserved_pin_is_ever_assigned() {
    // Enough I2C buses to use every offered instance, and cs devices to eat
    // through the free pins: still no reserved pin.
    let s = spec(
        vec![i2c("A"), i2c("B")],
        vec![spi("S"), spi("T")],
        vec![device("U1", "S"), device("U2", "S"), device("U3", "T")],
    );
    let t = ok(&s);
    let used: Vec<&str> = t
        .assignments
        .values()
        .map(|a| a.pin.as_str())
        .chain(t.gpio.values().map(|g| g.pin.as_str()))
        .collect();
    for pin in RESERVED_PINS {
        assert!(!used.contains(&pin), "{pin} assigned: {used:?}");
    }
    // I2C2 and I2C3 live only on reserved pins (or I2C2 on PF0/PF1).
    assert_eq!(t.assignments["B_SDA"].peripheral, "I2C2");
    assert_eq!(pin_of(&t, "B_SDA"), "PF0");
}

/// `AET-WO-4300a` §1.1, `AET-WO-4240a` §1.6: with `mcu.hse` `null` the HSE
/// pins are free, so a bus whose only pins are PH0/PH1 is placed there. A
/// crystal reserves both, an external clock `PH0` alone, and a hand pin on
/// a reserved one is refused by name.
/// `AET-WO-5102`, ruled 2026-12-25T08:40Z: of every candidate pin, a hand
/// pin is refused as `ReservedPin` exactly when `reserved_pins(Family::H7,
/// hse)` holds it. `AET-WO-5105` replaced the default that solved a part no
/// family holds as the H7's with a refusal ([`a_part_no_family_holds_is_not_solved`]).
#[test]
fn the_held_part_gets_exactly_the_h7s_reserved_pins() {
    let candidates = ["PA13", "PA14", "PC14", "PC15", "PH0", "PH1", "PB7"];
    let mut pins: Vec<(&str, &[(&str, u8)])> = candidates
        .iter()
        .map(|p| (*p, &[("I2C3_SDA", 4u8)][..]))
        .collect();
    pins.push(("PB8", &[("I2C3_SCL", 4)]));
    let crystal: aethelgard_ir::clock::Hse = serde_json::from_value(serde_json::json!({"crystal": {
        "part": "ABM8AIG-16.000MHZ-12-2Z-T3", "load_caps_femtofarads": [18000, 18000],
        "pull_ppm": 30, "temperature_celsius": {"min": -20, "max": 85}, "life_hours": 8000,
        "startup_max_us": 20000, "startup_source": "architect ruling 2026-11-20: 10x DS12117 Rev 10 Table 33 tSU(HSE) typical 2 ms; no maximum is published (Note 4)"}}))
    .unwrap();
    for hse in [None, Some(crystal)] {
        let want = aethelgard_ir::reserved_pins(Family::H7, hse.as_ref());
        let mut s = spec(vec![i2c("I")], vec![], vec![]);
        s.mcu.hse = hse;
        let table = table_of(&pins);
        let mut refused = Vec::new();
        for p in candidates {
            s.i2c_buses[0].sda.pin = Some(p.into());
            match solve(&s, &table, HASH) {
                Err(e) if e.kind() == "ReservedPin" => {
                    assert_eq!(e.id(), Some(p), "{e}");
                    refused.push(p);
                }
                Err(e) => panic!("{p}: {e}"),
                Ok(_) => {}
            }
        }
        let mut want_here: Vec<&str> = want
            .into_iter()
            .filter(|p| candidates.contains(p))
            .collect();
        want_here.sort();
        refused.sort();
        assert_eq!(refused, want_here, "the H7's reserved pins");
    }
}

/// `AET-WO-5105`: a part no family holds is refused before anything is
/// computed from it, `solve`'s own `validate` included, naming the part and
/// the gate: with a table of its own label too.
#[test]
fn a_part_no_family_holds_is_not_solved() {
    for part in ["TEST_PART", "STM32F405RGTx", "RP2350A", "NOPE123"] {
        let mut s = basic();
        s.mcu.part = part.into();
        let mut t = table();
        t.part = part.into();
        let e = solve(&s, &t, HASH).unwrap_err();
        assert_eq!((e.kind(), e.id()), ("PartNotModelled", Some(part)), "{e}");
        assert_eq!(
            e.to_string(),
            format!("`{part}` is not a part the solve gate models, so it computes nothing from it")
        );
    }
}

#[test]
fn the_hse_pins_are_reserved_exactly_as_the_hse_declares() {
    let mut s = spec(vec![i2c("I")], vec![], vec![]);
    let table = table_of(&[("PH0", &[("I2C3_SDA", 4)]), ("PH1", &[("I2C3_SCL", 4)])]);
    let t = solve(&s, &table, HASH).expect("PH0/PH1 are free");
    assert_eq!(
        (pin_of(&t, "I_SDA").as_str(), pin_of(&t, "I_SCL").as_str()),
        ("PH0", "PH1")
    );
    let crystal: aethelgard_ir::clock::Hse =
        serde_json::from_value(serde_json::json!({"crystal": {
        "part": "ABM8AIG-16.000MHZ-12-2Z-T3", "load_caps_femtofarads": [18000, 18000],
        "pull_ppm": 30, "temperature_celsius": {"min": -20, "max": 85}, "life_hours": 8000,
        "startup_max_us": 20000, "startup_source": "architect ruling 2026-11-20: 10x DS12117 Rev 10 Table 33 tSU(HSE) typical 2 ms; no maximum is published (Note 4)"}}))
        .unwrap();
    let external: aethelgard_ir::clock::Hse =
        serde_json::from_value(serde_json::json!({"external": {
        "hz_num": 8_000_000, "hz_den": 1, "ppm": 50, "source": "a test's declaration", "startup_max_us": 20000, "startup_source": "architect ruling 2026-11-20: 10x DS12117 Rev 10 Table 33 tSU(HSE) typical 2 ms; no maximum is published (Note 4)"}}))
        .unwrap();
    for (hse, reserved) in [
        (crystal, vec!["PA13", "PA14", "PC14", "PC15", "PH0", "PH1"]),
        (external, vec!["PA13", "PA14", "PC14", "PC15", "PH0"]),
    ] {
        assert_eq!(
            aethelgard_ir::reserved_pins(Family::H7, Some(&hse)),
            reserved
        );
        s.mcu.hse = Some(hse);
        assert_eq!(solve(&s, &table, HASH).unwrap_err().kind(), "NoInstance");
        s.i2c_buses[0].sda.pin = Some("PH0".into());
        let e = solve(&s, &table, HASH).unwrap_err();
        assert_eq!(e.kind(), "ReservedPin", "{e}");
        assert_eq!(e.id(), Some("PH0"));
        s.i2c_buses[0].sda.pin = None;
    }
    assert_eq!(
        aethelgard_ir::reserved_pins(Family::H7, None),
        RESERVED_PINS
    );
}

#[test]
fn reserved_pins_are_the_debug_port_and_the_lse_oscillator() {
    assert_eq!(RESERVED_PINS, ["PA13", "PA14", "PC14", "PC15"]);
}

#[test]
fn a_hand_pin_on_each_reserved_pin_refuses() {
    for pin in RESERVED_PINS {
        let mut s = basic();
        devs(&mut s).spi[0].cs.pin = Some(pin.into());
        assert_eq!(
            refused(&s),
            SolveError::ReservedPin {
                pin: pin.into(),
                claimant: "spi_devices[0].cs".into(),
                reason: "debug port or oscillator".into()
            }
        );
    }
}

#[test]
fn hand_values_are_kept() {
    let mut s = basic();
    s.i2c_buses[0].sda.pin = Some("PB9".into());
    s.spi_buses[0].peripheral = Some("SPI3".into());
    devs(&mut s).spi[0].cs.pin = Some("PA1".into());
    let t = ok(&s);
    assert_eq!(pin_of(&t, "I_SDA"), "PB9");
    assert_eq!(t.assignments["S_SCK"].peripheral, "SPI3");
    assert_eq!(t.assignments["S_SCK"].alternate_function, 6);
    assert_eq!(t.gpio["U1_CS"].pin, "PA1");
}

#[test]
fn a_hand_cs_pin_is_not_given_to_a_bus() {
    let mut s = basic();
    devs(&mut s).spi[0].cs.pin = Some("PB7".into());
    let t = ok(&s);
    assert_eq!(pin_of(&t, "I_SDA"), "PB9");
    assert_eq!(t.gpio["U1_CS"].pin, "PB7");
}

#[test]
fn a_pin_claimed_twice_names_both_claimants_in_document_order() {
    let mut s = basic();
    s.i2c_buses[0].sda.pin = Some("PB9".into());
    devs(&mut s).spi[0].cs.pin = Some("PB9".into());
    let err = refused(&s);
    assert_eq!(err.kind(), "PinClaimedTwice");
    assert_eq!(err.id(), Some("PB9"));
    assert_eq!(err.claimants(), ["i2c_buses[0].sda", "spi_devices[0].cs"]);
    assert_eq!(
        err.to_string(),
        "pin `PB9` is claimed by both `i2c_buses[0].sda` and `spi_devices[0].cs`"
    );
}

#[test]
fn an_unknown_pin_is_refused_by_key_never_by_case() {
    let mut s = basic();
    s.i2c_buses[0].scl.pin = Some("pb8".into());
    let err = refused(&s);
    assert_eq!(
        err,
        SolveError::UnknownPin {
            pin: "pb8".into(),
            claimant: "i2c_buses[0].scl".into()
        }
    );
    assert_eq!(err.claimants(), ["i2c_buses[0].scl"]);
}

#[test]
fn an_unknown_or_wrong_kind_peripheral_is_refused() {
    for name in ["I2C5", "I2C9", "SPI1"] {
        let mut s = basic();
        s.i2c_buses[0].peripheral = Some(name.into());
        let err = refused(&s);
        assert_eq!(
            err,
            SolveError::UnknownPeripheral {
                peripheral: name.into(),
                claimant: "i2c_buses[0]".into()
            }
        );
    }
}

#[test]
fn a_peripheral_claimed_twice_names_both_buses() {
    let mut s = spec(vec![i2c("A"), i2c("B")], vec![], vec![]);
    s.i2c_buses[0].peripheral = Some("I2C4".into());
    s.i2c_buses[1].peripheral = Some("I2C4".into());
    let err = refused(&s);
    assert_eq!(err.kind(), "PeripheralClaimedTwice");
    assert_eq!(err.claimants(), ["i2c_buses[0]", "i2c_buses[1]"]);
}

#[test]
fn a_bus_no_instance_can_serve_says_why_for_each_instance() {
    let mut s = basic();
    s.i2c_buses[0].sda.pin = Some("PB6".into());
    let err = refused(&s);
    assert_eq!(err.kind(), "NoInstance");
    assert_eq!(err.claimants(), ["I"]);
    assert_eq!(
        err.to_string(),
        "no instance can serve bus `I`: I2C1: `I2C1_SDA` is not on pin `PB6`; \
         I2C2: `I2C2_SDA` is not on pin `PB6`; I2C3: `I2C3_SDA` is not on pin `PB6`; \
         I2C4: `I2C4_SDA` is not on pin `PB6`"
    );

    let mut s = basic();
    s.i2c_buses[0].peripheral = Some("I2C3".into());
    assert_eq!(
        refused(&s).to_string(),
        "no instance can serve bus `I`: I2C3: the table has no unreserved pin for `I2C3_SDA`"
    );

    let mut s = basic();
    s.spi_buses[0].peripheral = Some("SPI2".into());
    devs(&mut s).spi[0].cs.pin = Some("PB13".into());
    assert_eq!(
        refused(&s).to_string(),
        "no instance can serve bus `S`: SPI2: every pin for `SPI2_SCK` is held by hand \
         (`PB13` by `spi_devices[0].cs`)"
    );
}

/// `AET-WO-1218` (`1217` R4): `basic()` and [`table`] on the H753, whose
/// row withholds `PC2` and `PC3` as analog pads, with `SPI2_MISO` also on
/// `PC2` and `SPI2_MOSI` only on `PC3`. A refusal names the withheld pad
/// beside the pins it offers.
#[test]
fn a_bus_refusal_names_a_pin_withheld_as_an_analog_pad() {
    const H753: &str = "STM32H753ZITx";
    let mut t = table();
    t.part = H753.into();
    let mut pc2 = t.pins["PB14"].clone();
    pc2.position = 900;
    t.pins.insert("PC2".into(), pc2);
    let mut s = basic();
    s.mcu.part = H753.into();
    s.spi_buses[0].peripheral = Some("SPI2".into());
    devs(&mut s).spi[0].cs.pin = Some("PB14".into());
    let note = "withheld as an analog pad (the MCU row's `io.analog_pads`)";
    assert_eq!(
        solve(&s, &t, HASH).expect_err("refused").to_string(),
        format!(
            "no instance can serve bus `S`: SPI2: every pin for `SPI2_MISO` is held by hand \
             (`PB14` by `spi_devices[0].cs`); `PC2` {note}"
        )
    );
    let mut pc3 = t.pins.remove("PB15").unwrap();
    pc3.position = 901;
    t.pins.insert("PC3".into(), pc3);
    devs(&mut s).spi[0].cs.pin = None;
    assert_eq!(
        solve(&s, &t, HASH).expect_err("refused").to_string(),
        format!(
            "no instance can serve bus `S`: SPI2: the table has no unreserved pin for `SPI2_MOSI`; `PC3` {note}"
        )
    );
}

#[test]
fn infeasible_names_a_minimal_set_of_buses() {
    // SPI1 and SPI3 share PA5, PA6 and PA7 here, so the buses forced onto
    // them conflict over pins, not instances. The free B is dropped.
    let mut s = spec(vec![], vec![spi("A"), spi("B"), spi("C")], vec![]);
    s.spi_buses[0].peripheral = Some("SPI1".into());
    s.spi_buses[2].peripheral = Some("SPI3".into());
    let err = refused(&s);
    assert_eq!(err.kind(), "Infeasible");
    assert_eq!(err.id(), None);
    assert_eq!(err.claimants(), ["A", "C"]);
    assert_eq!(
        err.to_string(),
        "buses `A`, `C` cannot all be placed at once (a minimal set: dropping any one makes the rest placeable)"
    );
}

#[test]
fn the_set_is_minimal_not_minimum() {
    // With a fourth bus, {A, D} is the smallest conflict, but deletion in
    // document order drops A first (B, C and D still cannot all fit, as one
    // of B and C must take SPI1 beside D's SPI3) and keeps {B, C, D}, which
    // is irreducible.
    let mut s = spec(vec![], vec![spi("A"), spi("B"), spi("C"), spi("D")], vec![]);
    s.spi_buses[0].peripheral = Some("SPI1".into());
    s.spi_buses[3].peripheral = Some("SPI3".into());
    assert_eq!(refused(&s).claimants(), ["B", "C", "D"]);
}

#[test]
fn a_pigeonhole_is_refused_at_once() {
    // Four I2C buses, three placeable instances (I2C3 lives only on reserved
    // pins): refused at the root, and every bus is in the minimal set.
    let s = spec(vec![i2c("A"), i2c("B"), i2c("C"), i2c("D")], vec![], vec![]);
    let err = solve_with_limit(&s, &table(), HASH, 1_000).unwrap_err();
    assert_eq!(err.claimants(), ["A", "B", "C", "D"], "{err}");
}

#[test]
fn the_budget_refuses_naming_the_bus_being_placed() {
    let s = basic();
    let err = solve_with_limit(&s, &table(), HASH, 3).unwrap_err();
    assert_eq!(
        err,
        SolveError::BudgetExceeded {
            bus: "S".into(),
            limit: 3
        }
    );
    assert_eq!(err.claimants(), ["S"]);
    assert_eq!(
        err.to_string(),
        "the search tried 3 values without an answer; it was placing bus `S`"
    );
    // The same specification within budget solves.
    assert!(solve_with_limit(&s, &table(), HASH, 100).is_ok());
}

/// The nodes a solve spends: the smallest budget it finishes within.
fn nodes(s: &Specification) -> u64 {
    (0..100_000)
        .find(|&n| {
            !matches!(
                solve_with_limit(s, &table(), HASH, n),
                Err(SolveError::BudgetExceeded { .. })
            )
        })
        .expect("finishes within 100000 nodes")
}

#[test]
fn the_budget_covers_the_whole_solve_minimal_set_included() {
    // Four buses over three placeable instances: refused at the root before
    // any node, so every node is spent in the minimal-set searches, one per
    // bus, each feasible and identical to solving the other three alone.
    let buses = ["A", "B", "C", "D"];
    let s = spec(buses.iter().map(|b| i2c(b)).collect(), vec![], vec![]);
    assert_eq!(refused(&s).kind(), "Infeasible");
    let alone: Vec<u64> = (0..buses.len())
        .map(|drop| {
            let rest = buses.iter().enumerate().filter(|(i, _)| *i != drop);
            nodes(&spec(rest.map(|(_, b)| i2c(b)).collect(), vec![], vec![]))
        })
        .collect();
    assert!(alone.iter().filter(|n| **n > 0).count() > 1, "{alone:?}");
    // A budget per search would make this the maximum, not the sum.
    assert_eq!(nodes(&s), alone.iter().sum::<u64>(), "{alone:?}");
}

#[test]
fn a_cs_with_no_free_pin_left_is_refused() {
    let small = table_of(&[
        ("PA5", &[("SPI1_SCK", 5)]),
        ("PA6", &[("SPI1_MISO", 5)]),
        ("PA7", &[("SPI1_MOSI", 5)]),
        ("PB0", &[]),
        ("PA13", &[]),
    ]);
    let s = spec(
        vec![],
        vec![spi("S")],
        vec![device("U1", "S"), device("U2", "S")],
    );
    let err = solve(&s, &small, HASH).unwrap_err();
    assert_eq!(
        err,
        SolveError::NoFreePin {
            claimant: "spi_devices[1].cs".into(),
            withheld: String::new()
        }
    );
}

#[test]
fn an_invalid_specification_hash_or_part_is_refused_before_the_search() {
    let mut s = basic();
    devs(&mut s).spi[0].cs.net = "I_SDA".into();
    let err = refused(&s);
    assert_eq!(err.kind(), "DuplicateNetName");
    assert!(matches!(err, SolveError::InvalidSpecification(_)));

    let err = solve(&basic(), &table(), "not-a-hash").unwrap_err();
    assert_eq!(err.kind(), "MalformedSpecificationHash");

    // `AET-WO-5105`: a table for another part than the held one's spec.
    let mut t = table();
    t.part = "OTHER".into();
    assert_eq!(
        solve(&basic(), &t, HASH).unwrap_err(),
        SolveError::PartMismatch {
            spec: PART.into(),
            table: "OTHER".into()
        }
    );
}

#[test]
fn a_malformed_hash_is_refused_before_the_search_finds_infeasibility() {
    let s = spec(vec![i2c("A"), i2c("B"), i2c("C"), i2c("D")], vec![], vec![]);
    assert_eq!(refused(&s).kind(), "Infeasible");
    let err = solve(&s, &table(), "not-a-hash").unwrap_err();
    assert_eq!(err.kind(), "MalformedSpecificationHash");
}

#[test]
fn refusals_come_in_the_readme_order() {
    // An unknown pin is found before a peripheral problem, which is found
    // before a bus no instance can serve.
    let mut s = basic();
    s.i2c_buses[0].peripheral = Some("I2C9".into());
    s.spi_buses[0].mosi.pin = Some("NOPE".into());
    assert_eq!(refused(&s).kind(), "UnknownPin");
    let mut s = basic();
    s.i2c_buses[0].peripheral = Some("I2C9".into());
    s.spi_buses[0].mosi.pin = Some("PB6".into());
    assert_eq!(refused(&s).kind(), "UnknownPeripheral");
}

// ---- I2C ceilings (AET-WO-1202) ---------------------------------------------

/// One I2C bus at `speed_hz` whose two lines declare these rise times.
/// One bus with its two lines' rise times. Its pull-up, 1.2 kΩ, is inside
/// both bounds at every mode at 100 pF: the sink floor (1,022 Ω at 3.465 V
/// and 400 kHz) and the rise ceiling of a 120 ns line (1,416 Ω, `AET-WO-4418`
/// I1); the 2.2 kΩ of `i2c` cannot rise in 120 ns at 100 pF.
fn i2c_spec(speed_hz: u32, sda_ns: u32, scl_ns: u32) -> Specification {
    let mut s = spec(vec![i2c("I")], vec![], vec![]);
    s.i2c_buses[0].pull_up_ohms = 1_200;
    s.i2c_buses[0].speed_hz = speed_hz;
    s.net_constraints = vec![constraint("I_SDA", sda_ns), constraint("I_SCL", scl_ns)];
    s
}

#[test]
fn each_i2c_bus_gets_its_ceiling_and_an_spi_only_spec_gets_none() {
    let t = ok(&basic());
    assert_eq!(t.i2c_ceilings, BTreeMap::from([("I".into(), 400_000)]));
    let t = ok(&spec(vec![], vec![spi("S")], vec![]));
    assert!(t.i2c_ceilings.is_empty());
    assert!(t.i2c_speeds.is_empty());
}

#[test]
fn each_i2c_bus_carries_its_declared_speed_not_its_ceiling() {
    // AET-WO-1205: a 100 kHz bus under a 400 kHz ceiling.
    let t = ok(&i2c_spec(100_000, 300, 300));
    assert_eq!(t.schema_version, aethelgard_ir::SOLVED_SCHEMA_VERSION);
    assert_eq!(t.i2c_ceilings["I"], 400_000);
    assert_eq!(t.i2c_speeds, BTreeMap::from([("I".into(), 100_000)]));
    assert_eq!(t.validate(), Ok(()));
}

/// `AET-WO-2200` §1.1: each I2C line carries its bus's pull-up and domain
/// voltage and its own constraint's capacitance and rise-time bound, keyed by
/// net; an SPI line carries none.
#[test]
fn each_i2c_line_gets_its_analog_facts_from_the_specification() {
    let mut s = spec(vec![i2c("I"), i2c("J")], vec![spi("S")], vec![]);
    // Inside the rise ceiling (`AET-WO-4418` I1): 3.3 kΩ on J's 300 ns
    // line at 100 pF, 2.2 kΩ on I's at 140 pF.
    s.i2c_buses[1].pull_up_ohms = 3_300;
    s.net_constraints[1].max_capacitance_femtofarads = 140_000;
    s.net_constraints[2].max_rise_time_nanoseconds = 1000;
    s.i2c_buses[1].speed_hz = 100_000;
    s.voltage_domains[0].nominal_millivolts = 1800;
    let t = ok(&s);
    let line = |bus: &str, ohms, ff, ns| AnalogLine {
        bus: bus.into(),
        pull_up_ohms: ohms,
        capacitance_femtofarads: ff,
        ceiling_ns: ns,
        domain_millivolts: 1800,
    };
    assert_eq!(
        t.analog_lines,
        BTreeMap::from([
            ("I_SDA".into(), line("I", 2200, 100_000, 300)),
            ("I_SCL".into(), line("I", 2200, 140_000, 300)),
            ("J_SDA".into(), line("J", 3_300, 100_000, 1000)),
            ("J_SCL".into(), line("J", 3_300, 100_000, 300)),
        ])
    );
    assert!(
        ok(&spec(vec![], vec![spi("S")], vec![]))
            .analog_lines
            .is_empty()
    );
}

#[test]
fn the_ceiling_follows_the_mapping_at_each_boundary() {
    for (ns, hz) in [
        (120, 1_000_000),
        (121, 400_000),
        (300, 400_000),
        (301, 100_000),
        (1000, 100_000),
    ] {
        let t = ok(&i2c_spec(100_000, ns, ns));
        assert_eq!(t.i2c_ceilings["I"], hz, "{ns} ns");
    }
}

/// `AET-WO-1206` §1.7 (amendment, 2026-11-16): a mode is legal only when
/// both lines' declared rise times meet it, so the worse (larger) one sets
/// the ceiling, whichever line it is. Before, the smaller did (`AET-WO-1202`
/// FEEDBACK F1 argued this inversion); each boundary is taken both ways.
#[test]
fn the_worse_line_sets_the_ceiling_whichever_it_is() {
    for (fast, slow, hz) in [
        (120, 121, 400_000),
        (300, 301, 100_000),
        (120, 1000, 100_000),
    ] {
        for (sda, scl) in [(fast, slow), (slow, fast)] {
            let t = ok(&i2c_spec(100_000, sda, scl));
            assert_eq!(t.i2c_ceilings["I"], hz, "{sda} ns, {scl} ns");
            assert_eq!(t.validate(), Ok(()), "{sda} ns, {scl} ns");
        }
    }
    // Equal lines at each boundary keep the mapping.
    for (ns, hz) in [(120, 1_000_000), (300, 400_000), (1000, 100_000)] {
        assert_eq!(ok(&i2c_spec(100_000, ns, ns)).i2c_ceilings["I"], hz);
    }
    // 1000/1001: either line past every mode refuses, naming the worse.
    for (sda, scl) in [(1000, 1001), (1001, 1000)] {
        assert_eq!(
            refused(&i2c_spec(100_000, sda, scl)),
            SolveError::InvalidSpecification(IrValidationError::RiseTimeTooSlow {
                bus: "I".into(),
                rise_time_ns: 1001
            })
        );
    }
}

/// The amendment's own case: SDA declared 1000 ns and SCL 120 ns (and the
/// reverse) at 1 MHz solved before; the worse line's ceiling is 100 kHz.
#[test]
fn one_slow_line_refuses_a_fast_bus() {
    for (sda, scl) in [(1000, 120), (120, 1000)] {
        let err = refused(&i2c_spec(1_000_000, sda, scl));
        assert_eq!(
            err,
            SolveError::InvalidSpecification(IrValidationError::BusTooFast {
                bus: "I".into(),
                speed_hz: 1_000_000,
                ceiling_hz: 100_000
            }),
            "{sda} ns, {scl} ns"
        );
    }
    // At each mode boundary, one line a nanosecond over refuses the faster
    // mode, whichever line it is.
    for (fast, slow, speed, ceiling) in
        [(120, 121, 1_000_000, 400_000), (300, 301, 400_000, 100_000)]
    {
        for (sda, scl) in [(fast, slow), (slow, fast)] {
            assert_eq!(
                refused(&i2c_spec(speed, sda, scl)),
                SolveError::InvalidSpecification(IrValidationError::BusTooFast {
                    bus: "I".into(),
                    speed_hz: speed,
                    ceiling_hz: ceiling
                }),
                "{sda} ns, {scl} ns"
            );
            ok(&i2c_spec(ceiling, sda, scl));
        }
    }
}

#[test]
fn a_line_with_no_constraint_is_refused_naming_the_first_in_document_order() {
    // `validate` refuses it (step 19, `AET-WO-1206` §1.2), and `solve`
    // reports that refusal by the same kind, id and claimant as before.
    let mut s = i2c_spec(100_000, 300, 300);
    s.net_constraints.clear();
    let missing = IrValidationError::MissingBusConstraint {
        bus: "I".into(),
        net: "I_SDA".into(),
    };
    assert_eq!(s.validate(), Err(missing.clone()));
    let err = refused(&s);
    assert_eq!(err, SolveError::InvalidSpecification(missing));
    assert_eq!(err.kind(), "MissingBusConstraint");
    assert_eq!(err.id(), Some("I"));
    assert_eq!(err.claimants(), ["I"]);
    assert_eq!(
        err.to_string(),
        "I2C bus `I` has no net constraint on `I_SDA`, so it has no rise time to bound its speed"
    );
    // Only SCL missing: SCL is named; one line never stands for both.
    let mut s = i2c_spec(100_000, 300, 300);
    s.net_constraints.retain(|c| c.net_name == "I_SDA");
    assert_eq!(
        refused(&s),
        SolveError::InvalidSpecification(IrValidationError::MissingBusConstraint {
            bus: "I".into(),
            net: "I_SCL".into()
        })
    );
}

#[test]
fn a_rise_time_slower_than_every_mode_is_refused() {
    // The worse line is named (`AET-WO-1206` §1.7); before, the better was.
    let err = refused(&i2c_spec(100_000, 1001, 2000));
    assert_eq!(
        err,
        SolveError::InvalidSpecification(IrValidationError::RiseTimeTooSlow {
            bus: "I".into(),
            rise_time_ns: 2000
        })
    );
    assert_eq!(
        err.to_string(),
        "I2C bus `I` allows a rise time of 2000 ns, slower than any I2C mode (1000 ns at most)"
    );
}

#[test]
fn a_bus_above_its_ceiling_is_refused() {
    let err = refused(&i2c_spec(1_000_000, 300, 300));
    assert_eq!(err.kind(), "BusTooFast");
    assert_eq!(
        err.to_string(),
        "I2C bus `I` runs at 1000000 Hz, above its rise-time ceiling of 400000 Hz"
    );
    // At its ceiling it solves.
    assert_eq!(ok(&i2c_spec(400_000, 300, 300)).i2c_ceilings["I"], 400_000);
}

#[test]
fn ceiling_refusals_come_before_the_pin_search_and_after_validation() {
    // A spec the search could not place still refuses on its ceiling first.
    let mut s = spec(vec![i2c("A"), i2c("B"), i2c("C"), i2c("D")], vec![], vec![]);
    assert_eq!(refused(&s).kind(), "Infeasible");
    s.net_constraints.retain(|c| c.net_name != "D_SCL");
    assert_eq!(refused(&s).kind(), "MissingBusConstraint");
    // An invalid spec still refuses on validation first.
    s.net_constraints.clear();
    s.voltage_domains[0].nominal_millivolts = 0;
    assert_eq!(refused(&s).kind(), "ZeroNominalVoltage");
}

/// A pull-up above the floor and a capacitance up to the rise ceiling's
/// bound leave the ceiling to the rise time alone (`AET-WO-1203`: the rules
/// only refuse). Since `AET-WO-4418` I1 a pull-up has a ceiling too: 1.5 kΩ
/// at 200 pF rises within 300 ns (0.8473 R C = 254 ns); the old 47 kΩ at
/// 400 pF would take 15.9 µs and is refused.
#[test]
fn pull_up_and_capacitance_within_the_rules_do_not_move_the_ceiling() {
    let mut s = i2c_spec(400_000, 300, 300);
    s.i2c_buses[0].pull_up_ohms = 1_500;
    for c in &mut s.net_constraints {
        c.max_capacitance_femtofarads = 200_000;
    }
    assert_eq!(ok(&s).i2c_ceilings["I"], 400_000);
}

fn with_pull_up(speed_hz: u32, ohms: u32) -> Specification {
    let mut s = i2c_spec(speed_hz, 120, 120);
    s.i2c_buses[0].pull_up_ohms = ohms;
    s
}

/// `AET-WO-1203` §3, with `AET-WO-4230` §1.5 (review A8): the floor is taken
/// at the domain's maximum, 3.3 V + 5 % = 3465 mV, so at 400 kHz 1021 ohms is
/// refused and 1022 solves; at the nominal rail it was 966 and 967.
#[test]
fn the_pull_up_floor_at_3v3_and_400khz() {
    assert_eq!(
        refused(&with_pull_up(400_000, 1021)),
        SolveError::InvalidSpecification(IrValidationError::PullUpBelowSinkFloor {
            bus: "I".into(),
            pull_up_ohms: 1021,
            floor_ohms: 1022
        })
    );
    ok(&with_pull_up(400_000, 1022));
    ok(&basic());
    // The tolerance is the domain's own: at 0.1 % the maximum is 3304 mV
    // (ceil(2904 / 3 mA) = 968 ohms), at 50 % it is 4950 mV (1517).
    let mut s = with_pull_up(400_000, 968);
    s.voltage_domains[0].tolerance_permille = 1;
    ok(&s);
    s.i2c_buses[0].pull_up_ohms = 967;
    assert_eq!(refused(&s).kind(), "PullUpBelowSinkFloor");
    let mut s = with_pull_up(400_000, 1516);
    s.voltage_domains[0].tolerance_permille = 500;
    // 300 ns lines, which 400 kHz admits: a 120 ns line's rise ceiling at
    // 100 pF is 1,416 Ω, under this floor (`AET-WO-4418` I1).
    for c in &mut s.net_constraints {
        c.max_rise_time_nanoseconds = 300;
    }
    assert_eq!(refused(&s).kind(), "PullUpBelowSinkFloor");
    // `AET-WO-5105`: past the floor, the held part's MCU row refuses a 50 %
    // supply, a later step; before 5105 this file's `TEST_PART` had no row.
    s.i2c_buses[0].pull_up_ohms = 1517;
    assert_eq!(refused(&s).kind(), "DomainOutsideConsumer");
    // So the floor's pass side at a wide tolerance the row admits: at 90
    // permille the maximum is 3597 mV (ceil(3197 / 3 mA) = 1066 ohms).
    let mut s = with_pull_up(400_000, 1065);
    s.voltage_domains[0].tolerance_permille = 90;
    assert_eq!(refused(&s).kind(), "PullUpBelowSinkFloor");
    s.i2c_buses[0].pull_up_ohms = 1066;
    ok(&s);
}

/// The review's A2 inputs.
#[test]
fn the_reviews_24_50_and_100_ohm_pull_ups_are_refused() {
    for ohms in [24, 50, 100] {
        let err = refused(&with_pull_up(400_000, ohms));
        assert_eq!(err.kind(), "PullUpBelowSinkFloor", "{ohms}");
        assert_eq!(err.id(), Some("I"));
        assert_eq!(err.claimants(), vec!["I".to_owned()]);
    }
    assert_eq!(
        refused(&with_pull_up(400_000, 24)).to_string(),
        "I2C bus `I` has a pull-up of 24 ohms, below the 1022 ohm floor its rail and mode set (UM10204 sink current)"
    );
}

#[test]
fn the_pull_up_floor_follows_the_bus_rail_and_mode() {
    // Fast-mode Plus sinks 8 mA, not 20 (DS12117 Rev 10 Table 50), at the
    // 3465 mV maximum: ceil(3065 / 8 mA) = 384 ohms.
    ok(&with_pull_up(1_000_000, 384));
    assert_eq!(
        refused(&with_pull_up(1_000_000, 383)).kind(),
        "PullUpBelowSinkFloor"
    );
    // 1.8 V reads VOL as 0.2 x VDD at 2 mA, in every mode, at the 1890 mV
    // maximum: 756 ohms.
    for speed in [100_000, 400_000, 1_000_000] {
        let mut s = with_pull_up(speed, 756);
        s.voltage_domains[0].nominal_millivolts = 1800;
        ok(&s);
        s.i2c_buses[0].pull_up_ohms = 755;
        assert_eq!(refused(&s).kind(), "PullUpBelowSinkFloor", "{speed}");
    }
}

fn with_capacitance(speed_hz: u32, sda_ff: u64, scl_ff: u64) -> Specification {
    let mut s = i2c_spec(speed_hz, 120, 120);
    s.net_constraints[0].max_capacitance_femtofarads = sda_ff;
    s.net_constraints[1].max_capacitance_femtofarads = scl_ff;
    s
}

/// `AET-WO-1203` §3: 400 pF passes the limit at 400 kHz and 401 pF is
/// refused; 550 pF passes it at 1 MHz. A line at the limit cannot also rise in
/// 120 ns through any pull-up above the sink floor, so since `AET-WO-4418` I1
/// it is refused by the rise ceiling instead (UM10204's own limits conflict
/// there: 0.8473 x 400 pF x 1,022 Ω is 346 ns).
#[test]
fn the_capacitance_limit_per_mode() {
    assert_eq!(
        refused(&with_capacitance(400_000, 400_000, 400_000)).kind(),
        "PullUpAboveRiseCeiling"
    );
    assert_eq!(
        refused(&with_capacitance(400_000, 401_000, 100_000)),
        SolveError::InvalidSpecification(IrValidationError::BusCapacitanceOverLimit {
            net: "I_SDA".into(),
            capacitance_femtofarads: 401_000,
            limit_femtofarads: 400_000
        })
    );
    let err = refused(&with_capacitance(100_000, 100_000, 401_000));
    assert_eq!(err.id(), Some("I_SCL"));
    assert_eq!(
        refused(&with_capacitance(1_000_000, 550_000, 550_000)).kind(),
        "PullUpAboveRiseCeiling"
    );
    assert_eq!(
        refused(&with_capacitance(1_000_000, 550_001, 1)).kind(),
        "BusCapacitanceOverLimit"
    );
    assert_eq!(
        refused(&with_capacitance(400_000, u64::MAX, 1)).kind(),
        "BusCapacitanceOverLimit"
    );
}

/// The rules sit after the ceilings and before the pin search.
#[test]
fn the_electrical_rules_come_after_the_ceilings() {
    let mut s = with_pull_up(1_000_000, 24);
    for c in &mut s.net_constraints {
        c.max_rise_time_nanoseconds = 300;
    }
    assert_eq!(refused(&s).kind(), "BusTooFast");
    let mut s = with_pull_up(400_000, 24);
    s.net_constraints[0].max_capacitance_femtofarads = 500_000;
    assert_eq!(refused(&s).kind(), "PullUpBelowSinkFloor");
}

/// `AET-WO-2203` §1.1: `solve` copies each device, on the peripheral its bus
/// was solved to, and its place in the specification's order, which the map
/// (sorted by reference: `U10` before `U3`) does not keep.
#[test]
fn devices_are_copied_with_their_peripheral_and_their_place_in_the_order() {
    let mut s = basic();
    let dev = |reference: &str, address: u8| aethelgard_ir::I2cDevice {
        reference: reference.into(),
        part: "BME280".into(),
        supply: "VDD_3V3".into(),
        bus: "I".into(),
        address,
        pin_capacitance: None,
    };
    // The BME280 offers two addresses; the third device is a TMP117 (a part
    // with no row is refused, `AET-WO-1206` §1.8).
    let mut u2 = dev("U2", 0x48);
    u2.part = "TMP117".into();
    devs(&mut s).i2c = vec![dev("U10", 0x76), dev("U3", 0x77), u2];
    let t = ok(&s);
    t.validate().unwrap();
    let peripheral = t.assignments["I_SDA"].peripheral.clone();
    let got: Vec<(&str, u32, u8, &str)> = t
        .i2c_devices_in_order()
        .into_iter()
        .map(|(r, d)| (r, d.index, d.address, d.peripheral.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            ("U10", 0, 0x76, peripheral.as_str()),
            ("U3", 1, 0x77, peripheral.as_str()),
            ("U2", 2, 0x48, peripheral.as_str())
        ]
    );
    assert_eq!(t.i2c_devices["U3"].bus, "I");
    assert_eq!(t.i2c_devices["U3"].part, "BME280");
}

#[test]
fn a_specification_with_no_device_solves_to_none() {
    assert!(ok(&basic()).i2c_devices.is_empty());
}

#[test]
fn an_spi_bus_without_a_constraint_on_its_mosi_is_refused_naming_the_net() {
    let mut s = basic();
    s.net_constraints.retain(|c| c.net_name != "S_MOSI");
    let err = refused(&s);
    assert_eq!(err.kind(), "MissingSpiConstraint");
    assert_eq!(err.id(), Some("S"));
    assert!(err.to_string().contains("`S_MOSI`"), "{err}");
    // The same for the clock.
    let mut s = basic();
    s.net_constraints.retain(|c| c.net_name != "S_SCK");
    let err = refused(&s);
    assert_eq!(err.kind(), "MissingSpiConstraint");
    assert!(err.to_string().contains("`S_SCK`"), "{err}");
}

#[test]
fn solve_copies_each_declared_sck_and_mosi_constraint_and_nothing_else() {
    let mut s = basic();
    s.spi_buses[0].speed_hz = 8_000_000;
    for c in &mut s.net_constraints {
        match c.net_name.as_str() {
            "S_SCK" => {
                c.max_capacitance_femtofarads = 12_345;
                c.max_rise_time_nanoseconds = 7;
            }
            "S_MOSI" => {
                c.max_capacitance_femtofarads = 23_456;
                c.max_rise_time_nanoseconds = 9;
            }
            _ => {}
        }
    }
    let t = ok(&s);
    assert_eq!(t.validate(), Ok(()));
    let line = |signal: &str, capacitance_femtofarads, rise_time_ns| SpiLine {
        bus: "S".into(),
        signal: signal.into(),
        rate_hz: 8_000_000,
        capacitance_femtofarads,
        rise_time_ns,
        vdd_min_millivolts: 3135,
    };
    assert_eq!(
        t.spi_lines,
        BTreeMap::from([
            ("S_SCK".to_owned(), line("SCK", 12_345, 7)),
            ("S_MOSI".to_owned(), line("MOSI", 23_456, 9)),
        ])
    );
    // MISO is an input and the chip select a GPIO: neither has a line.
    assert!(!t.spi_lines.contains_key("S_MISO"));
    assert!(!t.spi_lines.contains_key("U1_CS"));
}

/// `AET-WO-4230`: each SPI controller gets its kernel clock and `MBR`, each
/// I2C controller its `TIMINGR` words, and `bor_level` is copied.
#[test]
fn the_controllers_are_solved_and_a_speed_below_the_kernel_range_is_refused() {
    let mut s = basic();
    s.mcu.bor_level = 2;
    let t = ok(&s);
    assert_eq!(t.bor_level, 2);
    let c = &t.spi_controllers["SPI1"];
    // 1 MHz at the fastest kernel, 64,958,976 Hz: ÷128 is 507,492 Hz, and
    // ÷64 (1,014,984 Hz) is above it, so MBR 6, not the nominal 5.
    assert_eq!(
        (
            c.kernel_hz,
            c.declared_hz,
            c.mbr,
            c.achieved_hz,
            c.achieved_max_hz
        ),
        (64_000_000, 1_000_000, 6, 500_000, 507_492)
    );
    assert_eq!(t.spi_controllers.len(), 1);
    let i = &t.i2c_timings["I2C1"];
    assert_eq!((i.kernel_hz, i.cr1), (64_000_000, 0));
    assert_eq!(
        i.timingr
            .iter()
            .map(|(m, w)| (m.as_str(), *w))
            .collect::<Vec<_>>(),
        [
            ("Fast400k", 0x10C7_123C),
            ("FastPlus1M", 0x00B2_0E2D),
            ("Standard100k", 0x50D3_2A40)
        ]
    );
    // 253,746 Hz is the fastest kernel / 256 exactly: MBR 7. One less is
    // refused by name, naming the bus.
    let mut s = basic();
    s.spi_buses[0].speed_hz = 253_746;
    assert_eq!(ok(&s).spi_controllers["SPI1"].mbr, 7);
    for speed in [253_745, 250_000] {
        s.spi_buses[0].speed_hz = speed;
        let err = refused(&s);
        assert_eq!(err.kind(), "SpiSpeedBelowKernelRange", "{err}");
        assert_eq!(err.id(), Some("S"));
        assert_eq!(err.claimants(), ["S"]);
        assert!(err.to_string().contains("253746 Hz"), "{err}");
    }
}
