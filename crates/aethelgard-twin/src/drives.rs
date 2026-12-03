//! What Renode does not store but silicon drives by (`AET-WO-4418` T2):
//! an I2C pin's output type and an advanced timer's main output enable.
//! Renode's GPIO model keeps `OTYPER` as a tag, and the timer model's `BDTR`
//! is all tags, so the end reads cannot see either (`boot`'s
//! `unobservable`). They are judged here from the words the access log
//! shows written, as `serial::judge_pwr` judges the PWR's.
//!
//! In the boot the reads judge (the last), and only there:
//! - each solved I2C pin's port has its `OTYPER` written, and the last word
//!   written sets the pin's bit: open-drain (RM0433 Rev 9 §11.4.2, p. 541;
//!   UM10204 §3.1.1, an I2C line is wired-AND). The generated bring-up
//!   writes each configured port's `OTYPER` whole (`AET-WO-4230` B0), so a
//!   read-modify-write, which Renode would read back as 0, is not relied on;
//! - each advanced timer a solved motor output runs on (TIM1, TIM8, TIM15–17,
//!   [`aethelgard_ir::motor::has_main_output_enable`]) has its `BDTR`
//!   written, and the last word written sets `MOE` (RM0433 Rev 9 §39.4.18:
//!   with `MOE` 0 the outputs are off whatever `CCER` says).

use aethelgard_ir::SolvedTopology;

use crate::serial::Access;
use aethelgard_svd_hal::cmsis;

use crate::{TwinError, platform};

/// One I2C pin whose output type is judged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenDrain {
    pub pin: String,
    pub signal: String,
    /// Renode's name of the pin's GPIO port: the access log's source.
    pub source: &'static str,
    pub otyper: u32,
    pub index: u32,
}

/// One advanced timer whose main output enable is judged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MainOutput {
    pub timer: String,
    /// Renode's name of the timer (`timer1`): the access log's source.
    pub source: &'static str,
    pub bdtr: u32,
    pub moe: u32,
}

/// What [`judge`] holds a boot to.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DriveRule {
    pub open_drain: Vec<OpenDrain>,
    pub main_output: Vec<MainOutput>,
}

impl DriveRule {
    /// Every source the access log must hold for [`judge`], each once.
    pub fn sources(&self) -> Vec<&'static str> {
        let mut out: Vec<&'static str> = Vec::new();
        for s in self
            .open_drain
            .iter()
            .map(|p| p.source)
            .chain(self.main_output.iter().map(|t| t.source))
        {
            if !out.contains(&s) {
                out.push(s);
            }
        }
        out
    }

    /// Whether the rule judges nothing.
    pub fn is_empty(&self) -> bool {
        self.open_drain.is_empty() && self.main_output.is_empty()
    }

    /// The `unobservable` names this rule judges from the log instead.
    pub fn judged(&self) -> Vec<String> {
        self.main_output
            .iter()
            .map(|t| format!("{}.BDTR.MOE", t.timer))
            .collect()
    }
}

/// Renode's names of the timers the platform emits (`platform`'s
/// `timer{n}`), for the advanced timers.
const TIMER_SOURCES: [(u32, &str); 5] = [
    (1, "timer1"),
    (8, "timer8"),
    (15, "timer15"),
    (16, "timer16"),
    (17, "timer17"),
];

/// The rule of `topology`'s generated firmware.
pub fn rule(topology: &SolvedTopology) -> Result<DriveRule, TwinError> {
    let f = cmsis::register_facts()?;
    let otyper = f.layout("GPIO")?.offset("OTYPER", 0)?;
    let bdtr = f.layout("TIM")?.offset("BDTR", 0)?;
    let moe = 1 << f.position("TIM_BDTR_MOE_Pos")?;
    let mut out = DriveRule::default();
    for a in topology.assignments.values() {
        if a.peripheral.starts_with("I2C") {
            let (port, index) = crate::split_pin(&a.pin)?;
            let source = platform::STOCK
                .iter()
                .find(|s| s.0 == format!("GPIO{port}"))
                .map(|s| s.1)
                .ok_or_else(|| TwinError::InvalidPin { pin: a.pin.clone() })?;
            out.open_drain.push(OpenDrain {
                pin: a.pin.clone(),
                signal: a.signal.clone(),
                source,
                otyper,
                index,
            });
        }
        if let Some((timer, _)) = aethelgard_ir::motor::timer_channel(&a.signal)
            && let Some(&(_, source)) = TIMER_SOURCES.iter().find(|t| t.0 == timer)
            && !out.main_output.iter().any(|t| t.source == source)
        {
            out.main_output.push(MainOutput {
                timer: a.peripheral.clone(),
                source,
                bdtr,
                moe,
            });
        }
    }
    Ok(out)
}

/// Each departure in the last of `boots` (each boot's accesses of
/// [`DriveRule::sources`], in log order), once, in the rule's order.
///
/// A source in `locked` (one that boot touched with its clock off, which
/// Renode refuses and the caller already fails as `locked_peripheral_access`)
/// is not judged: its words never reached the peripheral, so no drive was
/// chosen there, and the one cause stays one finding (`AET-WO-4418` T2,
/// ruled 2026-12-02T20:23Z (a)).
pub fn judge(rule: &DriveRule, boots: &[Vec<Access>], locked: &[&str]) -> Vec<String> {
    let Some(boot) = boots.last() else {
        return Vec::new();
    };
    let last_word = |source: &str, offset: u32| {
        boot.iter()
            .rfind(|a| a.write && a.source == source && a.offset == offset && a.bits == 32)
            .map(|a| a.value)
    };
    let mut out = Vec::new();
    for p in rule
        .open_drain
        .iter()
        .filter(|p| !locked.contains(&p.source))
    {
        match last_word(p.source, p.otyper) {
            None => out.push(format!(
                "{} ({}): its port's OTYPER is never written, so the pin is push-pull at reset; an I2C line is open-drain",
                p.pin, p.signal
            )),
            Some(v) if v & (1 << p.index) == 0 => out.push(format!(
                "{} ({}): the last OTYPER word written, {v:#X}, leaves bit {} 0, push-pull; an I2C line is open-drain",
                p.pin, p.signal, p.index
            )),
            Some(_) => {}
        }
    }
    for t in rule
        .main_output
        .iter()
        .filter(|t| !locked.contains(&t.source))
    {
        match last_word(t.source, t.bdtr) {
            None => out.push(format!(
                "{}.BDTR is never written, so MOE is 0 and its outputs stay off on silicon",
                t.timer
            )),
            Some(v) if v & u64::from(t.moe) == 0 => out.push(format!(
                "{}.BDTR's last word written, {v:#X}, leaves MOE 0, so its outputs stay off on silicon",
                t.timer
            )),
            Some(_) => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(source: &str, offset: u32, value: u64) -> Access {
        Access {
            source: source.to_owned(),
            write: true,
            bits: 32,
            offset,
            value,
            refused: false,
        }
    }

    fn rule_of() -> DriveRule {
        DriveRule {
            open_drain: vec![OpenDrain {
                pin: "PB8".into(),
                signal: "I2C1_SCL".into(),
                source: "gpioPortB",
                otyper: 4,
                index: 8,
            }],
            main_output: vec![MainOutput {
                timer: "TIM1".into(),
                source: "timer1",
                bdtr: 0x44,
                moe: 1 << 15,
            }],
        }
    }

    /// `AET-WO-4418` T2: an I2C pin left push-pull, and an advanced timer
    /// whose `MOE` is never set, fail; the generated bring-up's words pass;
    /// only the last boot and the last word count.
    #[test]
    fn an_i2c_pin_push_pull_and_a_timer_without_moe_fail() {
        let r = rule_of();
        let good = vec![
            write("gpioPortB", 4, 1 << 8),
            write("timer1", 0x44, 1 << 15),
        ];
        assert!(judge(&r, std::slice::from_ref(&good), &[]).is_empty());
        assert!(judge(&r, &[vec![], good.clone()], &[]).is_empty());
        let f = judge(&r, &[vec![]], &[]);
        assert_eq!(f.len(), 2, "{f:?}");
        assert!(
            f[0].contains("never written") && f[1].contains("never written"),
            "{f:?}"
        );
        let cleared = vec![
            write("gpioPortB", 4, 1 << 8),
            write("gpioPortB", 4, 0),
            write("timer1", 0x44, 1 << 15),
            write("timer1", 0x44, 0),
        ];
        let f = judge(&r, &[cleared], &[]);
        assert!(
            f[0].contains("leaves bit 8 0") && f[1].contains("leaves MOE 0"),
            "{f:?}"
        );
        // Another pin's bit, a byte write and another port judge nothing.
        let other = vec![
            write("gpioPortB", 4, 1 << 9),
            Access {
                bits: 8,
                ..write("gpioPortB", 4, 1 << 8)
            },
            write("gpioPortC", 4, 1 << 8),
            write("timer1", 0x44, 1 << 15),
        ];
        assert_eq!(judge(&r, &[other], &[]).len(), 1);
        // A locked port or timer is not judged; another one still is.
        assert!(judge(&r, &[vec![]], &["gpioPortB", "timer1"]).is_empty());
        let f = judge(&r, &[vec![]], &["gpioPortB"]);
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].starts_with("TIM1.BDTR"), "{f:?}");
        let f = judge(&r, &[vec![]], &["gpioPortC"]);
        assert_eq!(f.len(), 2, "{f:?}");
    }
}
