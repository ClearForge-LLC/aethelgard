//! A device's power-up wait is counted on a 3.3 V rail (`AET-WO-4425`,
//! roadmap §7.1 L1570, ruled (b) 2026-12-25T06:40Z and (ii) 08:05Z).
//!
//! The board crate waits a part's power-up time before its first access
//! (`aethelgard_svd_hal::board::power_up_us`, `AET-WO-4422`). Each wait counts
//! the shared rail's ramp over 2.64 V, the 10 % to 90 % of a 3.3 V rail; a
//! lower rail rises more slowly, so the wait would be too short. The solved
//! devices carry no supply, so the generator cannot count the rail itself.
//! Until the rail is plumbed into the solved device, [`held`] refuses a part
//! with a wait on a rail whose nominal is below [`RAMP_RAIL_MILLIVOLTS`].
//!
//! It is a generator's limit, not the specification's fault: `validate` and
//! `solve` accept such a board (the 1.8 V fixtures stay valid, ruled
//! 2026-11-15), and only the commands that generate the board crate refuse it.

use crate::Specification;

/// The rail every power-up wait is counted on: 3,300 mV nominal.
pub const RAMP_RAIL_MILLIVOLTS: u32 = 3_300;

/// A device whose part has a power-up wait, on a rail below
/// [`RAMP_RAIL_MILLIVOLTS`] (or on a domain the specification does not
/// declare, which `validate` refuses first as `UnknownDomain`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RailBelowRamp {
    pub reference: String,
    pub part: String,
    pub domain: String,
    /// The domain's nominal, or `None` for a domain not declared.
    pub nominal_millivolts: Option<u32>,
    pub wait_us: u32,
}

impl RailBelowRamp {
    pub const KIND: &'static str = "PowerUpRailBelowRamp";
}

impl std::fmt::Display for RailBelowRamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let rail = match self.nominal_millivolts {
            Some(mv) => format!("{mv} mV nominal"),
            None => "a domain the specification does not declare".to_owned(),
        };
        write!(
            f,
            "device `{}` ({}) is on `{}`, {rail}: its power-up wait, {} us, counts the ramp of a {} mV rail over 2.64 V, and a lower rail rises more slowly, so the wait would be too short (roadmap §7.1 L1570, AET-WO-4422 F1); until the device's rail is solved, a part with a power-up wait is generated on a rail of {} mV or more only; validate and solve accept it, generate, verify and prove --spec do not",
            self.reference,
            self.part,
            self.domain,
            self.wait_us,
            RAMP_RAIL_MILLIVOLTS,
            RAMP_RAIL_MILLIVOLTS
        )
    }
}

/// The first declared device (I2C, then SPI, each in document order) whose
/// part has a power-up wait (`wait_us(part) > 0`) on a rail below
/// [`RAMP_RAIL_MILLIVOLTS`]. `wait_us` is the board crate's table, so the
/// parts judged are exactly the ones it waits for.
pub fn held(spec: &Specification, wait_us: impl Fn(&str) -> u32) -> Result<(), RailBelowRamp> {
    let devices = spec
        .i2c_devices
        .iter()
        .map(|d| (&d.reference, &d.part, &d.supply))
        .chain(
            spec.spi_devices
                .iter()
                .map(|d| (&d.reference, &d.part, &d.supply)),
        );
    for (reference, part, supply) in devices {
        let wait = wait_us(part);
        let nominal = spec
            .voltage_domains
            .iter()
            .find(|d| &d.id == supply)
            .map(|d| d.nominal_millivolts);
        if wait > 0 && nominal.is_none_or(|mv| mv < RAMP_RAIL_MILLIVOLTS) {
            return Err(RailBelowRamp {
                reference: reference.clone(),
                part: part.clone(),
                domain: supply.clone(),
                nominal_millivolts: nominal,
                wait_us: wait,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The power fixture: `U2` (BME280, I2C) on `VDD_3V3`, and `U5`
    /// (ICM20948, SPI, behind its crossing) on `VDD_1V8`. The waits are
    /// injected, so either part stands for one with a wait.
    fn power(three_v3: u32) -> Specification {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/sentinel-02-power.json"
        );
        let mut spec: Specification =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let d = spec.voltage_domains.iter_mut().find(|d| d.id == "VDD_3V3");
        d.unwrap().nominal_millivolts = three_v3;
        spec
    }

    fn waits(on: &'static str) -> impl Fn(&str) -> u32 {
        move |part| if part == on { 2_341 } else { 0 }
    }

    /// The boundary: 3,300 mV is the rail the wait is counted on, and held;
    /// 3,299 mV is refused, naming the device, its domain and its wait.
    #[test]
    fn a_wait_on_a_rail_below_3v3_is_refused_and_3v3_holds() {
        assert_eq!(held(&power(3_300), waits("BME280")), Ok(()));
        let r = held(&power(3_299), waits("BME280")).unwrap_err();
        assert_eq!(
            r,
            RailBelowRamp {
                reference: "U2".into(),
                part: "BME280".into(),
                domain: "VDD_3V3".into(),
                nominal_millivolts: Some(3_299),
                wait_us: 2_341,
            }
        );
        assert!(r.to_string().contains("roadmap §7.1 L1570"), "{r}");
    }

    /// A part with no wait is never judged, so the fixture's 1.8 V device
    /// holds (ruled 2026-11-15); with a wait, that SPI device behind its
    /// crossing is judged on its own rail.
    #[test]
    fn only_a_part_with_a_wait_is_judged_and_a_crossed_spi_device_on_its_rail() {
        assert_eq!(held(&power(3_300), |_| 0), Ok(()));
        let r = held(&power(3_300), waits("ICM20948")).unwrap_err();
        assert_eq!(
            (
                r.reference.as_str(),
                r.domain.as_str(),
                r.nominal_millivolts
            ),
            ("U5", "VDD_1V8", Some(1_800))
        );
    }

    /// A supply no domain declares is refused, never passed.
    #[test]
    fn an_undeclared_rail_is_refused() {
        let mut spec = power(3_300);
        spec.i2c_devices[0].supply = "VDD_OTHER".into();
        let r = held(&spec, waits("BME280")).unwrap_err();
        assert_eq!((r.reference.as_str(), r.nominal_millivolts), ("U2", None));
    }
}
