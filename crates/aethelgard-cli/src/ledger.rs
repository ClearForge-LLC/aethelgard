//! The witness ledger (`AET-WO-4230` §1.7, `RUL-20`, contract D9): one row
//! per register field the generated firmware writes or leaves at reset, each
//! classed by what a pass of it is evidence of. The ledger covers register
//! fields only (the architect's ruling on Q-I): what the twin cannot judge
//! that no acknowledgement can name (the scripts' start-up wait, each
//! register a model answers 0x00 with a warning) is [`twin_limits`], a list
//! of its own that never blocks a package.
//!
//! **Acknowledgement (`AET-WO-4230` R1).** Every row of an unwitnessed class
//! (`same-source`, `ignored-by-model`, `silicon-only`) is `acknowledged` or
//! not by the specification's `acknowledge_unwitnessed` entry for its
//! register and class ([`acknowledge`]); `verify --fab-out` refuses a row
//! that is not, and `validate` refuses an entry naming a field the ledger
//! lacks ([`stale`]).
//!
//! The fields come from the generator's own list
//! ([`aethelgard_svd_hal::board::register_fields`]); the classes come from
//! [`TABLE`] here, keyed by (family, register, field, access). A field the
//! table does not know is a hard error ([`LedgerError::Unclassified`]): the
//! ledger never guesses a class. Every `observed` and `ignored-by-model`
//! entry cites the measurement or the Renode source line that shows it
//! ([`cited`]); nothing is `observed` without one.
//!
//! **`independent-rule`, one criterion for every family:** a rule in
//! `aethelgard-ir` that shares no code with the generator, by a different
//! formulation, holds the value; its failure refuses generation, solving or
//! the verdict; and the Kani oracle's expected word is the rule's own
//! (`spi_words`, `i2c_cr1`) or the topology's word that rule held (`TIMINGR`,
//! `BRR`, a timer's `PSC`/`ARR`/`CCRx`). Each row's `note` says which.
//!
//! Where two classes apply, the stronger wins (`independent-rule` >
//! `observed` > the rest) and the note names the other.
//!
//! The Renode sources cited by line are `renode-infrastructure` `066a7f13`,
//! the submodule of Renode `v1.17.0` (`AET-WO-4230` FEEDBACK §2); for the
//! models whose source this work order did not hold (GPIO, I2C, USART, timer)
//! the evidence is the committed FEEDBACK passage that read or measured it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::sync::LazyLock;

use aethelgard_ir::motor::PullFitment;
use aethelgard_ir::silicon::{self, BrrFinding, I2cFinding, SpiFinding};
use aethelgard_ir::{
    PeerDeviationSource, PinTable, SolvedTopology, Specification, UnwitnessedAcknowledgement,
    UnwitnessedClass,
};
use aethelgard_svd_hal::board::{FieldAccess, FieldUse, register_fields};
use aethelgard_svd_hal::cmsis;
use serde::{Serialize, Serializer};

/// What a pass of a row is evidence of (`RUL-20`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    IndependentRule,
    Observed,
    SameSource,
    IgnoredByModel,
    SiliconOnly,
}

impl Class {
    pub const ALL: [Class; 5] = [
        Class::IndependentRule,
        Class::Observed,
        Class::SameSource,
        Class::IgnoredByModel,
        Class::SiliconOnly,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Class::IndependentRule => "independent-rule",
            Class::Observed => "observed",
            Class::SameSource => "same-source",
            Class::IgnoredByModel => "ignored-by-model",
            Class::SiliconOnly => "silicon-only",
        }
    }

    /// What "pass" is evidence of for a row of this class (`RUL-20`).
    pub fn evidence(self) -> &'static str {
        match self {
            Class::IndependentRule => {
                "judged (RUL-20 (1)): a rule in aethelgard-ir that shares no code with the generator holds the value, and the proof's expected word is that rule's"
            }
            Class::Observed => {
                "judged (RUL-20 (2)): the twin's model reacted to the field, as the cited measurement or Renode source line shows"
            }
            Class::SameSource => {
                "consistency, not judgement: only checks generated from the same source as the code check it, and the model does not react to it; only the bench confirms it"
            }
            Class::IgnoredByModel => {
                "consistency, not judgement: the twin's model stores or acts on none of it (cited); only the bench confirms it"
            }
            Class::SiliconOnly => {
                "nothing: no model exists for it; only the bench measures it (RUL-20 (3))"
            }
        }
    }

    /// Whether a pass of it is judgement (`RUL-20` (1) or (2)).
    pub fn judged(self) -> bool {
        matches!(self, Class::IndependentRule | Class::Observed)
    }

    /// The class an acknowledgement names for a row of this class
    /// (`AET-WO-4230` R1); `None` for a judged class, which none needs.
    pub fn unwitnessed(self) -> Option<UnwitnessedClass> {
        match self {
            Class::IndependentRule | Class::Observed => None,
            Class::SameSource => Some(UnwitnessedClass::SameSource),
            Class::IgnoredByModel => Some(UnwitnessedClass::IgnoredByModel),
            Class::SiliconOnly => Some(UnwitnessedClass::SiliconOnly),
        }
    }
}

impl Serialize for Class {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.name())
    }
}

/// One row of the ledger (contract D9). `value` is `null` where the field's
/// last write is decided at run time (a data byte, an address, a count):
/// D9's `u32` cannot say that, so this is the one shape change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LedgerRow {
    /// `SPI1.CFG1.MBR`; a reset field ends `@reset` (`RCC.D2CCIP1R.SPI123SEL`
    /// is both written and read at reset); a non-register row is
    /// `FAMILY.reference.what`.
    pub id: String,
    pub family: String,
    /// `SPI1.CFG1`; empty for a non-register row.
    pub register: String,
    pub field: String,
    pub pos: u8,
    pub width: u8,
    /// `written`, `reset`, or `none` for a non-register row.
    pub access: &'static str,
    pub value: Option<u32>,
    pub class: Class,
    pub judge: String,
    pub note: String,
    /// For a row of an unwitnessed class ([`Class::unwitnessed`]), whether
    /// the specification acknowledges it (`AET-WO-4230` R1); absent for a
    /// judged row and for a twin limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acknowledged: Option<bool>,
    /// The acknowledging entry's reason, beside `acknowledged: true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The register's bus address, for the bench sheet; `None` for a
    /// non-register row.
    #[serde(skip)]
    pub address: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub by_class: BTreeMap<&'static str, usize>,
    pub by_family: BTreeMap<String, usize>,
    /// The rows of an unwitnessed class no acknowledgement names
    /// ([`acknowledge`]); every such row before it runs.
    pub unacknowledged: usize,
}

/// The ledger as `verify`'s verdict carries it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ledger {
    pub rows: Vec<LedgerRow>,
    pub counts: Counts,
    pub total: usize,
    /// For each class, what "pass" is evidence of.
    pub evidence: BTreeMap<&'static str, &'static str>,
}

/// Why no ledger could be built; `verify` refuses with it before any gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    /// The generator's field list, or the register facts, failed.
    Fields(String),
    /// A field the classification table does not know.
    Unclassified { id: String },
    /// A table entry that claims `observed` or `ignored-by-model` without a
    /// citation, or any entry without a judge.
    Uncited { id: String },
    /// Two rows with one id.
    Duplicate { id: String },
    /// A row an independent rule would class whose value is not the rule's:
    /// a motor-output pin's `PUPDR` field that is not its declared fitment's
    /// (`AET-WO-4300j` D6: `fitted` `00`, `open` `10`), or a GPIO input's
    /// that is not its declared pull (`AET-WO-1211b`), both by
    /// [`silicon::implied_pupd`]. `name` is the rule's.
    RuleDisagrees {
        id: String,
        value: Option<u32>,
        rule: u32,
        name: &'static str,
    },
}

impl LedgerError {
    pub fn kind(&self) -> &'static str {
        match self {
            LedgerError::Fields(_) => "LedgerFieldsUnavailable",
            LedgerError::Unclassified { .. } => "LedgerFieldUnclassified",
            LedgerError::Uncited { .. } => "LedgerClassUncited",
            LedgerError::Duplicate { .. } => "LedgerRowDuplicate",
            LedgerError::RuleDisagrees { .. } => "LedgerRuleDisagrees",
        }
    }

    pub fn id(&self) -> Option<&str> {
        match self {
            LedgerError::Fields(_) => None,
            LedgerError::Unclassified { id }
            | LedgerError::Uncited { id }
            | LedgerError::Duplicate { id }
            | LedgerError::RuleDisagrees { id, .. } => Some(id),
        }
    }

    pub fn message(&self) -> String {
        match self {
            LedgerError::Fields(m) => format!("the ledger's field list is unavailable: {m}"),
            LedgerError::Unclassified { id } => format!(
                "the generated firmware touches `{id}`, which the witness ledger's classification table does not know: no class is guessed (AET-WO-4230 §1.7, §5.4)"
            ),
            LedgerError::Uncited { id } => format!(
                "the classification entry for `{id}` claims a model's behaviour without citing a measurement or a Renode source line, or names no judge"
            ),
            LedgerError::Duplicate { id } => format!("the ledger has two rows `{id}`"),
            LedgerError::RuleDisagrees {
                id,
                value,
                rule,
                name,
            } => format!(
                "the generated firmware leaves `{id}` at {}, not the independent rule's {rule:#b} (aethelgard_ir::silicon::{name}): the row cannot be classed independent-rule",
                value.map_or_else(|| "a run-time value".to_owned(), |v| format!("{v:#b}"))
            ),
        }
    }
}

/// One entry of the classification table. `register` and `field` are
/// patterns in which `#` stands for one run of decimal digits (a pin index,
/// a channel, a timer number); every other character is literal.
#[derive(Debug, Clone)]
pub struct Entry {
    pub family: &'static str,
    pub register: &'static str,
    pub field: String,
    pub access: FieldAccess,
    pub class: Class,
    pub judge: String,
    /// The measurement or Renode source line a model's behaviour is cited
    /// to; required for `observed` and `ignored-by-model`.
    pub source: String,
    pub note: String,
    /// A read-only field inside a whole word the firmware writes: what it
    /// writes there is not what reads back, so its written row predicts
    /// nothing on the bench (`AET-WO-4240e`; RM0433 Rev 9 p. 383).
    pub read_only: bool,
}

/// Whether `e` may be used: every entry names its judge, and every
/// `observed` or `ignored-by-model` entry cites a FEEDBACK measurement or a
/// source line (`file.cs L<n>`).
pub fn cited(e: &Entry) -> bool {
    let cites = |s: &str| {
        s.contains("FEEDBACK")
            || s.split(".cs L")
                .skip(1)
                .any(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
    };
    !e.judge.trim().is_empty()
        && match e.class {
            Class::Observed | Class::IgnoredByModel => cites(&e.source),
            _ => true,
        }
}

/// `#` matches one or more digits; everything else literally.
fn matches(pattern: &str, name: &str) -> bool {
    let (p, n) = (pattern.as_bytes(), name.as_bytes());
    let (mut i, mut j) = (0, 0);
    while i < p.len() {
        if p[i] == b'#' {
            let start = j;
            while j < n.len() && n[j].is_ascii_digit() {
                j += 1;
            }
            if j == start {
                return false;
            }
        } else if j < n.len() && p[i] == n[j] {
            j += 1;
        } else {
            return false;
        }
        i += 1;
    }
    j == n.len()
}

/// The entry for one field, or the refusal.
pub fn classify<'t>(
    table: &'t [Entry],
    family: &str,
    register: &str,
    field: &str,
    access: FieldAccess,
    id: &str,
) -> Result<&'t Entry, LedgerError> {
    let e = table
        .iter()
        .find(|e| {
            e.family == family
                && e.access == access
                && matches(e.register, register)
                && matches(&e.field, field)
        })
        .ok_or_else(|| LedgerError::Unclassified { id: id.to_owned() })?;
    if !cited(e) {
        return Err(LedgerError::Uncited { id: id.to_owned() });
    }
    Ok(e)
}

// ------------------------------------------------------------ the table

const RCC_CS: &str = "STM32H7_RCC.cs";
const SPI_CS: &str = "STM32H7_SPI.cs";

/// The judge of a field only the generated oracle checks.
const ORACLE_ONLY: &str = "the generated oracle only";

const SPI_RULE: &str = "aethelgard_ir::silicon::spi_words, held by silicon::check_spi before generation (svd-hal check_silicon); the proof's expected CR1, CFG1 and CFG2 are the rule's words (board.rs oracle_spi)";
const SELECT_RULE: &str = "aethelgard_ir::silicon::spi_words (kernel_select): the whole select word, the solved controllers' codes and every other field at reset, held by silicon::check_spi; the proof's expected word is the rule's; that the mux takes it, judged by aethelgard_ir::kernel_clock::check (RM0433 Rev 9 pp. 371-372: the old and the new input both run across the select; AET-WO-4240e), which refuses generation and the verdict";
/// `AET-WO-4240e` D1 (a): the kernel-clock switch's PLL1 on a board with no
/// HSE tree.
const SWITCH_RULE: &str = "on a board with no HSE tree, aethelgard_ir::kernel_clock::check (AET-WO-4240e): the topology's clock.kernel_switch words judged against RM0433 Rev 9 pp. 399-403 and DS12117 Rev 10 Table 39 across the HSI's band, refusing generation and the verdict; the switch's Kani harness (spi_kernel_switch_is_in_order_bounded_and_named) takes the topology's words";
const I2C_CR1_RULE: &str = "aethelgard_ir::silicon::i2c_cr1, held by silicon::check_i2c before generation; the proof's expected CR1 is the rule's word (and the rule's word with PE for the enable)";
const TIMINGR_RULE: &str = "aethelgard_ir::silicon::check_timingr (through check_i2c), a decode and inequalities at HSI's worst case, which refuses generation when it fails; the proof's expected word is the topology's, which that rule held, for the mode aethelgard_ir::silicon::i2c_start_mode gives the declared speed where the schedule starts the bus (the adversarial pass's F3)";
const BRR_RULE: &str = "aethelgard_ir::silicon::check_brr (AET-WO-4230 R3, the architect's ruling on Q-H): 2*|BRR*baud - kernel| <= baud and 16 <= BRR <= 0xFFFF in exact integers, sharing nothing with serial::solve_brr, on the rule's own kernel clock (silicon::usart_kernel_hz: RM0433 Rev 9 §8.7.21, USART16SEL and USART234578SEL at reset 000, rcc_pclk2 and rcc_pclk1 from the solved clock's prescalers), which the topology's must equal (the adversarial pass's F1, never serial::kernel_hz); generation refuses a BRR it does not hold (svd-hal check_silicon, SiliconRuleFails) and the verdict's silicon findings judge every USART again; the proof's expected BRR is the topology's, which that rule held";
/// `AET-WO-4300j` D6: a motor output's pin pull follows its declared
/// fitment.
const MOTOR_PUPD_RULE: &str = "aethelgard_ir::silicon::implied_pupd by the declared fitment motor_outputs[].pull.fitment (AET-WO-4300j D6): fitted, `00`, no internal pull, the pull-down is the declared external resistor motor_outputs[].pull (D0, AET-WO-4300h, ruled by Scotty 2026-11-23; AET-WO-4300i; this reverses Q-G, AET-WO-4230 R5, for motor outputs, and AET-WO-1211 Q9's idle-high pull-up went with it); open, `10`, the firmware's internal pull-down, the link DNP; the proof's expected PUPDR takes this pin's field from the rule (svd-hal board.rs oracle_pupdr), and the ledger refuses a value other than the rule's (LedgerRuleDisagrees)";
/// `AET-WO-1211b`: a pin device's GPIO input's declared MCU pull.
const INPUT_PUPD_RULE: &str = "aethelgard_ir::silicon::implied_pupd: the specification's declared MCU pull of the signal (pin_devices[].signals[].pull.mcu, validated against the part's row by aethelgard_ir::pin_devices); the proof's expected PUPDR takes this pin's field from the rule (svd-hal board.rs oracle_pupdr), and the ledger refuses a value other than the rule's (LedgerRuleDisagrees)";
const TIM_RULE: &str = "aethelgard_ir::motor::check_silicon (RUL-20 (1)'s own example: silicon's ARR + 1), a static finding that fails the twin's verdict (renode.rs static_motor_findings); the proof's expected word is the topology's, which that rule judged";

/// Each RCC enable gate the generator can write (`GPIOA`–`GPIOK`, `I2C1`–`I2C4`,
/// `SPI1`–`SPI6`, every USART/UART of `aethelgard_ir::serial::PERIPHERALS`,
/// every timer of `aethelgard_ir::motor::TIMERS`), its register, the line of
/// its flag in `STM32H7_RCC.cs`, and the measurement that shows the
/// platform registers its peripheral with the RCC, if one is held.
const GATES: [(&str, &str, u32, Option<&str>); 43] = [
    ("GPIOAEN", "AHB4ENR", 792, Some(GATE_REF)),
    ("GPIOBEN", "AHB4ENR", 795, Some(GATE_REF)),
    ("GPIOCEN", "AHB4ENR", 798, None),
    ("GPIODEN", "AHB4ENR", 801, None),
    ("GPIOEEN", "AHB4ENR", 804, None),
    ("GPIOFEN", "AHB4ENR", 807, None),
    ("GPIOGEN", "AHB4ENR", 810, None),
    ("GPIOHEN", "AHB4ENR", 813, None),
    ("GPIOIEN", "AHB4ENR", 816, None),
    ("GPIOJEN", "AHB4ENR", 819, None),
    ("GPIOKEN", "AHB4ENR", 822, None),
    ("TIM2EN", "APB1LENR", 856, None),
    ("TIM3EN", "APB1LENR", 859, None),
    ("TIM4EN", "APB1LENR", 862, None),
    ("TIM5EN", "APB1LENR", 865, None),
    ("TIM12EN", "APB1LENR", 874, None),
    ("TIM13EN", "APB1LENR", 877, None),
    ("TIM14EN", "APB1LENR", 880, None),
    ("SPI2EN", "APB1LENR", 887, Some(GATE_SPI)),
    ("SPI3EN", "APB1LENR", 890, Some(GATE_SPI)),
    ("USART2EN", "APB1LENR", 896, Some(GATE_PORTS)),
    ("USART3EN", "APB1LENR", 899, Some(GATE_PORTS)),
    ("UART4EN", "APB1LENR", 902, Some(GATE_PORTS)),
    ("UART5EN", "APB1LENR", 905, None),
    ("I2C1EN", "APB1LENR", 908, Some(GATE_REF)),
    ("I2C2EN", "APB1LENR", 911, None),
    ("I2C3EN", "APB1LENR", 914, None),
    ("UART7EN", "APB1LENR", 925, None),
    ("UART8EN", "APB1LENR", 928, None),
    ("TIM1EN", "APB2ENR", 952, Some(GATE_TIM)),
    ("TIM8EN", "APB2ENR", 955, None),
    ("USART1EN", "APB2ENR", 959, Some(GATE_REF)),
    ("USART6EN", "APB2ENR", 962, None),
    ("SPI1EN", "APB2ENR", 966, Some(GATE_SPI)),
    ("SPI4EN", "APB2ENR", 969, Some(GATE_SPI)),
    ("TIM15EN", "APB2ENR", 973, None),
    ("TIM16EN", "APB2ENR", 976, None),
    ("TIM17EN", "APB2ENR", 979, None),
    ("SPI5EN", "APB2ENR", 983, Some(GATE_SPI)),
    ("SPI6EN", "APB4ENR", 1014, Some(GATE_SPI)),
    ("I2C4EN", "APB4ENR", 1018, None),
    // `AET-WO-1211b`: ADC1 (ADC12EN) and ADC3.
    ("ADC12EN", "AHB1ENR", 736, None),
    ("ADC3EN", "AHB4ENR", 834, None),
];
const GATE_REF: &str = "AET-WO-3302 bench sheet B2's Renode column (AHB4ENR 0x3, APB1LENR 0x00200000, APB2ENR 0x1000, read back after the reference's boot; USART1EN by AET-WO-4300b FEEDBACK P2.1's image): the bit reads back only for a peripheral the platform registers";
const GATE_PORTS: &str =
    "AET-WO-4300b FEEDBACK P2.2 (four ports' images read back after the boot, measured)";
const GATE_TIM: &str = "AET-WO-4300a FEEDBACK (the motor fixtures' register image, every enable register judged in full after the boot)";
/// Measured on `boards/sentinel-01/sentinel-01.repl` (L15, `SPI1`), the
/// platform `aethelgard-twin` emits; the text names no board (`AET-WO-1103`).
const GATE_SPI: &str = "the emitted platform registers each solved SPI it adds with `rcc RegistrationPeripheralAlias.SPIn` (aethelgard-twin platform, each solved SPI's block in the emitted .repl)";

#[allow(clippy::too_many_arguments)]
fn e(
    family: &'static str,
    register: &'static str,
    field: &str,
    access: FieldAccess,
    class: Class,
    judge: &str,
    source: &str,
    note: &str,
) -> Entry {
    Entry {
        family,
        register,
        field: field.to_owned(),
        access,
        class,
        judge: judge.to_owned(),
        source: source.to_owned(),
        note: note.to_owned(),
        read_only: false,
    }
}

/// The classification table (WO §1.7). Order matters only where two
/// patterns could match one field; none here do.
pub static TABLE: LazyLock<Vec<Entry>> = LazyLock::new(table);

#[allow(clippy::too_many_lines)]
fn table() -> Vec<Entry> {
    use Class::{
        IgnoredByModel as Ign, IndependentRule as Rule, Observed as Obs, SameSource as Same,
        SiliconOnly as Si,
    };
    use FieldAccess::{Reset as R, Written as W};
    let mut t = Vec::new();

    // ---- RCC: the kernel-clock select words, written whole.
    let d2_tags = format!(
        "{RCC_CS} L403–418: every RCC_D2CCIP1R field is a tag (written value dropped, reads 0); measured, AET-WO-4230 FEEDBACK §2"
    );
    for (field, what) in [
        (
            "SPI#SEL",
            "the solved controllers' kernel code (per_ck `100`, hsi_ker_ck `011`)",
        ),
        ("SAI#SEL", "at reset inside the rule's whole word"),
        ("SPDIFSEL", "at reset inside the rule's whole word"),
        ("DFSDM#SEL", "at reset inside the rule's whole word"),
        ("FDCANSEL", "at reset inside the rule's whole word"),
        ("SWPSEL", "at reset inside the rule's whole word"),
    ] {
        t.push(e(
            "RCC",
            "D2CCIP1R",
            field,
            W,
            Rule,
            SELECT_RULE,
            &d2_tags,
            &format!("{what}; also ignored-by-model: {d2_tags}"),
        ));
    }
    let d3_tags =
        format!("{RCC_CS} L432–444: every RCC_D3CCIPR field is a tag (SPI6SEL L443, I2C4SEL L435)");
    for field in [
        "SPI#SEL",
        "I#C#SEL",
        "LPUART#SEL",
        "LPTIM#SEL",
        "ADCSEL",
        "SAI#ASEL",
        "SAI#BSEL",
    ] {
        t.push(e(
            "RCC",
            "D3CCIPR",
            field,
            W,
            Rule,
            SELECT_RULE,
            &d3_tags,
            &format!(
                "written with SPI6 only; every field but SPI6SEL at reset inside the rule's word; also ignored-by-model: {d3_tags} (and Renode's SPI6SEL is 2 bits where RM0433's is 3, AET-WO-4230 B0)"
            ),
        ));
    }
    // ---- RCC: each enable gate, a read-modify-write of its bit.
    for (field, register, line, registered) in GATES {
        let flag = format!(
            "{RCC_CS} L{line} (the flag) and L1353–1365 (a write calls sysbus.SetPeripheralEnabled on the registered peripheral)"
        );
        let entry = match registered {
            Some(m) => e(
                "RCC",
                register,
                field,
                W,
                Obs,
                &format!("the model enables or disables the peripheral on the bus: {flag}"),
                &format!("{flag}; {m}"),
                &format!(
                    "the platform registers the peripheral: {m}; also judged in full by the twin's register image (aethelgard_twin::boot::expected, from the topology)"
                ),
            ),
            None => e(
                "RCC",
                register,
                field,
                W,
                Same,
                ORACLE_ONLY,
                "",
                &format!(
                    "the model acts on it only for a peripheral the platform registers with the RCC ({flag}; L1355–1358 otherwise logs and drops it), and no held measurement shows this one registered; the twin's register image judges the whole enable register from the topology (consistency)"
                ),
            ),
        };
        t.push(entry);
    }
    // ---- RCC: the reset fields `ResetClock` reads before any write.
    for (register, field, line, what) in [
        (
            "CR",
            "HSIDIV",
            "148",
            "HSI's divider; the model's clock follows it (L1546)",
        ),
        ("CFGR", "SWS", "226", "reads the SW the model was given"),
        (
            "CFGR",
            "TIMPRE",
            "231",
            "the timer clock multiplier (L1490–1494)",
        ),
        ("D1CFGR", "HPRE", "242", "a divider the model computes from"),
        (
            "D1CFGR",
            "D#PPRE",
            "243",
            "a divider the model computes from",
        ),
        (
            "D1CFGR",
            "D#CPRE",
            "245",
            "a divider the model computes from",
        ),
        (
            "D2CFGR",
            "D#PPRE#",
            "254, L256",
            "a divider the model computes from",
        ),
        (
            "D3CFGR",
            "D#PPRE",
            "264",
            "a divider the model computes from",
        ),
    ] {
        let src = format!(
            "{RCC_CS} L{line}; AET-WO-4300a FEEDBACK §0 (stored fields, each starting at 0)"
        );
        t.push(e(
            "RCC",
            register,
            field,
            R,
            Obs,
            &format!("the model holds the field at its reset value and acts on it: {src}"),
            &src,
            &format!(
                "{what}; the firmware's ResetClock reads it and parks if it is not at reset, so a boot in the twin judges the read"
            ),
        ));
    }
    for (register, field, line) in [
        ("D1CCIPR", "CKPERSEL", "401"),
        ("D2CCIP1R", "SPI#SEL", "408, L410"),
        ("D2CCIP2R", "USART#SEL", "420–421"),
        ("D2CCIP2R", "I#C#SEL", "425"),
        ("D3CCIPR", "I#C#SEL", "435"),
        ("D3CCIPR", "SPI#SEL", "443"),
    ] {
        let src = format!(
            "{RCC_CS} L{line}: a tag, read 0 whatever was written (AET-WO-4230 FEEDBACK §2, measured for CKPERSEL, SPI123SEL, SPI45SEL, I2C123SEL)"
        );
        t.push(e(
            "RCC",
            register,
            field,
            R,
            Ign,
            &src,
            &src,
            "the kernel clock each independent rule derives assumes this reset code (silicon::spi_kernel_hz, i2c_kernel_hz, serial::kernel_hz); the twin reads 0 whatever silicon holds, so ResetClock's read of it is never judged",
        ));
    }

    // ---- RCC: `D2CKRDY`, a dependency the firmware never polls (the
    // architect's ruling on Q-F; RM0433 Rev 9 §8.5.10 step c, p. 372).
    let d2 = format!("{RCC_CS} L175: a tag, read 0 whatever silicon holds");
    t.push(e(
        "RCC",
        "CR",
        "D2CKRDY",
        R,
        Ign,
        &d2,
        &d2,
        "RM0433 Rev 9 §8.7.2 (p. 384): set by hardware once the D2 domain's clocks are available, 0 after reset; §8.5.10 step c asks the firmware to read it until 1 after enabling a D2 peripheral, which the firmware does not (a wait on the twin's 0 would park every boot), so silicon is taken to have set it: a bench row (3302)",
    ));

    // ---- CORE: the FPU enable in the generated `Reset`.
    t.push(e(
        "CORE",
        "CPACR",
        "CP#",
        W,
        Same,
        "none independent: written by the generated Reset's assembly (svd-hal board/firmware.rs), outside every Kani harness, and judged by no aethelgard-ir rule",
        "",
        "found by the tier-2 completeness test (AET-WO-4230 §5.4), not by svd-hal's register_fields; whether Renode's core faults a float instruction with CPACR clear is not held, so no reaction is claimed",
    ));

    // ---- FLASH: the brown-out level.
    t.push(e(
        "FLASH",
        "OPTSR_CUR",
        "BOR_LEV",
        R,
        Si,
        "the boot record's word 1 against topology.bor_level (BrownOutLevelNotProgrammed, contract D10) and, in all 32 bits, against the value the flash controller's log shows its one read returned (flash_controller_access, the adversarial pass's F2); the twin presents the declared level itself (AET-WO-4230 FEEDBACK §2 m1), so only the bench shows the option byte was programmed",
        "",
        "set by the declaration and the factory step in FAB-NOTES, a read-modify-write of the word as read, the only correct procedure (AET-WO-4230 R8, the architect's ruling on Q-J); the whole word differs above bit 15 among the three values on record, each at BOR_LEV 00: the bench's 0x1BC6_AAF0 (AET-WO-3302, NUCLEO-H753ZI rev V, 2026-11-16 05:00 UTC), RM0433 Rev 9 Table 21's 0x0006_AAF0 and Renode's 0x0406_AAF0 (plus the level, as the twin presents it), visible to a firmware that reads all of it",
    ));

    // ---- PWR: the supply configuration and VOS Scale 2 (`AET-WO-4240v`
    // §1.7), and the reset flash wait states the scale is judged with.
    let pwr_stub = "the stock pwr stub (stm32h7.repl L728–745, a Python.PythonPeripheral) drops every write; the generated platform's override stores PWR_CR3's first write and D3CR.VOS (aethelgard_twin::platform::pwr_override, measured in AET-WO-4240v FEEDBACK)";
    let pwr_rule = "aethelgard_ir::vos (cr3_supply_bits of the declared mcu.core_supply, D3CR_VOS_SCALE2), held by the twin's PwrRule (pwr_access: one CR3 write with the declared supply bits and the other bits as read, then one D3CR write of 0x8000, before any RCC enable write) and by the Kani oracle's PWR clause, whose expected words are the rule's";
    for (register, field, what) in [
        (
            "CR3",
            "SCUEN",
            "a read-modify-write of the word as read: 0, the update locked after the single write (RM0433 Rev 9 §6.8.4, p. 308)",
        ),
        (
            "CR3",
            "LDOEN",
            "a read-modify-write of the word as read: the declared mode's row of RM0433 Rev 9 Table 34",
        ),
        (
            "CR3",
            "BYPASS",
            "a read-modify-write of the word as read: the declared mode's row of RM0433 Rev 9 Table 34",
        ),
        (
            "CR3",
            "RES[#:#]",
            "the bits no header field names, written back as read by the read-modify-write: \"Reserved, must be kept at reset value\" (RM0433 Rev 9 §6.8.4, p. 308; bit 6 resets to 1 on revision V, p. 307)",
        ),
        (
            "CR3",
            "RES[#]",
            "a reserved bit written back as read (RM0433 Rev 9 §6.8.4, p. 308)",
        ),
        (
            "D3CR",
            "VOS",
            "written whole: 10, Scale 2 (RM0433 Rev 9 §6.8.6, p. 310)",
        ),
        (
            "D3CR",
            "VOSRDY",
            "read-only, 0 inside the rule's whole word",
        ),
    ] {
        t.push(e(
            "PWR",
            register,
            field,
            W,
            Rule,
            pwr_rule,
            pwr_stub,
            &format!("{what}; also ignored by the stock model: {pwr_stub}"),
        ));
    }
    for (register, field, what) in [
        (
            "CSR1",
            "ACTVOSRDY",
            "polled, a bounded wait (RM0433 Rev 9 §6.4.1, p. 262): the twin's PWR reads it 1 whatever happens, so the wait never times out there (aethelgard_twin::boot::Image::unobservable)",
        ),
        (
            "D3CR",
            "VOSRDY",
            "polled, a bounded wait (RM0433 Rev 9 §6.8.6, p. 310): the twin's PWR reads it 1 whatever happens, so the wait never times out there (aethelgard_twin::boot::Image::unobservable)",
        ),
    ] {
        t.push(e(
            "PWR",
            register,
            field,
            R,
            Si,
            "none: the twin models no voltage regulator; only the bench reads the bit (AET-WO-4240v bench row B-2)",
            "",
            what,
        ));
    }
    for (field, what) in [
        (
            "LATENCY",
            "7 wait states at reset (RM0433 Rev 9 p. 201, reset 0x37), against Table 17's VOS2 row (p. 160: 1 WS for hclk in ]55; 110] MHz), a safety margin p. 160 names; aethelgard_ir::vos::flash_at_reset judges it",
        ),
        (
            "WRHIGHFREQ",
            "11 at reset (RM0433 Rev 9 p. 201), against Table 17's VOS2 row (p. 160: 01); aethelgard_ir::vos::flash_at_reset judges it",
        ),
    ] {
        t.push(e(
            "FLASH",
            "ACR",
            field,
            R,
            Si,
            "none: Renode's flash controller models no wait state; only the bench shows the flash read at this latency (AET-WO-4240v D-7: FLASH_ACR is not written in this slice)",
            "",
            what,
        ));
    }

    // ---- RCC and FLASH: the HSE bring-up (`AET-WO-4240b` §1.5), an HSE
    // board only. Field names are the header's (`CSSHSEON` is RM0433's
    // `HSECSSON`). Renode measured in `spike/4240b/renode/results.md`.
    let clock_rule = "the twin's HSE clock rule (aethelgard_twin::hse::judge_clock, clock_access): each RCC_CR word is RM0433 Rev 9's reset 0x0000_0001 (p. 383) with the header's bits set in the contract's order, each written once, in order, with the HSERDY, PLL1RDY and SWS reads between; the Kani oracle's RCC clause takes the same words";
    let pll_rule = format!(
        "aethelgard_ir::clock::judge_tree, on an HSE board (shares no code with the solver's choice of words; refuses validate and solve when it fails), held again by the twin's HSE clock rule (clock_access: the topology's word, once, in order) and by the Kani oracle's RCC clause, whose expected word is the topology's; {SWITCH_RULE}"
    );
    let pll_rule = pll_rule.as_str();
    let hse_measured =
        "AET-WO-4240b FEEDBACK (spike/4240b/renode/results.md, Renode 1.17.0 measured)";
    for (field, class, source, note) in [
        (
            "HSEON",
            Obs,
            format!(
                "{RCC_CS} L185 (HSERDY reads HSEON); {hse_measured}: CR reads 0x00030025 after HSEON"
            ),
            "the HSE's enable; the model's HSERDY follows it at once, so the bounded wait never runs there",
        ),
        (
            "HSEBYP",
            Ign,
            format!("{RCC_CS} L186 (a tag); {hse_measured}: bit 18 written, never stored"),
            "the external clock's bypass, written before HSEON; a tag in Renode, so crystal and bypass run the same there",
        ),
        (
            "CSSHSEON",
            Si,
            String::new(),
            "the clock security system (RM0433 HSECSSON), set after HSERDY: the model stores the flag (STM32H7_RCC.cs L187) with no detection and no NMI, so only the bench shows a failing HSE caught",
        ),
        (
            "PLL1ON",
            Obs,
            format!(
                "{RCC_CS} L197 (PLL1RDY reads PLL1ON); {hse_measured}: CR reads 0x030B0025 after PLL1ON, sys_ck 64,000,000 Hz after SW"
            ),
            "PLL1's enable; the model's PLL1RDY follows it at once. On a board with no HSE tree, the kernel-clock switch's (AET-WO-4240e): set then cleared around the selects, its order held by the switch's Kani harness, not the twin's HSE clock rule",
        ),
    ] {
        let judge = format!("{clock_rule}; the model: {source}");
        t.push(e("RCC", "CR", field, W, class, &judge, &source, note));
    }
    let ready = |bit: &str, line: &str| {
        format!(
            "polled, a bounded wait that halts by name: the twin's RCC reads {bit} as its ON bit at once ({RCC_CS} L{line}), so the wait never times out there and the twin under-counts the boot by the wait (aethelgard_twin::boot::Image::unobservable, hse::HSE_RESIDUAL)"
        )
    };
    for (field, line) in [("HSERDY", "185"), ("PLL1RDY", "197")] {
        t.push(e(
            "RCC",
            "CR",
            field,
            R,
            Si,
            "none: the twin models no oscillator start-up or PLL lock; only the bench times the wait",
            "",
            &ready(field, line),
        ));
    }
    let pll_stored = format!(
        "{RCC_CS} L92–135 (sys_ck from DIVM1, DIVN1, DIVP1); {hse_measured}: PLLCKSELR and PLL1DIVR read back as written, sys_ck 64,000,000 Hz after SW on both fixtures"
    );
    for (register, field) in [
        ("PLLCKSELR", "PLLSRC"),
        ("PLLCKSELR", "DIVM#"),
        ("PLL1DIVR", "N#"),
        ("PLL1DIVR", "P#"),
        ("PLL1DIVR", "Q#"),
        ("PLL1DIVR", "R#"),
    ] {
        t.push(e(
            "RCC",
            register,
            field,
            W,
            Rule,
            pll_rule,
            &pll_stored,
            &format!(
                "the topology's whole word (clock.hse); also observed: {pll_stored} (DIVQ1 and DIVR1 stored, never used, L370)"
            ),
        ));
    }
    let pllcfgr_tags = format!(
        "{RCC_CS} L122, L291, L301–303: every RCC_PLLCFGR field the bring-up sets is a tag; {hse_measured}: written 0x30004, read back 0x01FF0000"
    );
    for field in [
        "PLL#FRACEN",
        "PLL#VCOSEL",
        "PLL#RGE",
        "DIVP#EN",
        "DIVQ#EN",
        "DIVR#EN",
    ] {
        t.push(e(
            "RCC",
            "PLLCFGR",
            field,
            W,
            Rule,
            pll_rule,
            &pllcfgr_tags,
            &format!(
                "the topology's whole word (clock.hse); a tag in Renode, also ignored-by-model: {pllcfgr_tags}"
            ),
        ));
    }
    t.push(e(
        "RCC",
        "CFGR",
        "SW",
        W,
        Obs,
        &format!("{clock_rule}; the model: {RCC_CS} L219–226 (SWS follows SW)"),
        &format!("{RCC_CS} L219–226; {hse_measured}: CFGR reads 0x1B after SW = PLL1, sys_ck 64,000,000 Hz"),
        "SW = PLL1 (011), after the PLL1RDY read and FLASH_ACR; its SWS read (the CFGR SWS reset row's field) is the twin's clock rule's, read at once in Renode",
    ));
    // Every other field of the whole words the bring-up writes (`RCC_CR`,
    // `RCC_PLLCKSELR`, `RCC_CFGR`): written at its reset value, or a
    // read-only bit the write cannot move (RM0433 Rev 9 §8.7.2 p. 383, §8.7.7
    // p. 393, §8.7.11 p. 399). The twin's clock rule holds each whole word as
    // written, but it is `aethelgard_twin`'s, not an `aethelgard-ir` rule, so
    // it makes no row `independent-rule` (`AET-WO-2308` (6), `AET-WO-4240d`
    // F5). Each row takes the weakest class that is true of it (the
    // architect's ruling on Q5): `observed` where Renode stores the field
    // and acts on it, `ignored-by-model` where Renode drops the written bit
    // (a tag, or a read-only field), and `PLLSRC`'s two bits (the header's
    // overlapping masks) the topology's word that `judge_tree` holds.
    let word = "a field of the whole word the HSE bring-up, or the kernel-clock switch (AET-WO-4240e), writes";
    let held = "the twin's clock rule (aethelgard_twin::hse::judge_clock) holds the whole word as written, a twin-side rule, not an aethelgard-ir one (RUL-20 (1))";
    let dropped =
        |line: &str, how: &str| format!("{RCC_CS} L{line} ({how}): the written bit is dropped");
    for (register, field, class, source, what) in [
        (
            "CR",
            "HSION",
            Obs,
            format!("{RCC_CS} L137 (stored), L147 (HSIRDY reads HSION)"),
            "HSI on, its reset 1",
        ),
        ("CR", "HSIKERON", Ign, dropped("146", "a tag"), "reset 0"),
        (
            "CR",
            "HSIRDY",
            Ign,
            dropped("147", "read-only"),
            "read-only",
        ),
        (
            "CR",
            "HSIDIV",
            Obs,
            format!("{RCC_CS} L148 (stored), L1546 (hsi_ck divided by it)"),
            "reset 00 (÷1), which ResetClock read first",
        ),
        (
            "CR",
            "HSIDIVF",
            Ign,
            dropped("158", "read-only, reads 1"),
            "read-only",
        ),
        (
            "CR",
            "CSION",
            Obs,
            format!("{RCC_CS} L160 (stored), L169 (CSIRDY reads CSION)"),
            "reset 0",
        ),
        (
            "CR",
            "CSIRDY",
            Ign,
            dropped("169", "read-only"),
            "read-only",
        ),
        ("CR", "CSIKERON", Ign, dropped("170", "a tag"), "reset 0"),
        (
            "CR",
            "HSI48ON",
            Obs,
            format!("{RCC_CS} L172 (stored), L173 (HSI48RDY reads HSI48ON)"),
            "reset 0",
        ),
        (
            "CR",
            "HSI48RDY",
            Ign,
            dropped("173", "read-only"),
            "read-only",
        ),
        ("CR", "D1CKRDY", Ign, dropped("174", "a tag"), "read-only"),
        ("CR", "D2CKRDY", Ign, dropped("175", "a tag"), "read-only"),
        (
            "CR",
            "HSERDY",
            Ign,
            dropped("185", "read-only"),
            "read-only",
        ),
        (
            "CR",
            "PLL1RDY",
            Ign,
            dropped("197", "read-only"),
            "read-only",
        ),
        (
            "CR",
            "PLL2ON",
            Obs,
            format!("{RCC_CS} L199 (stored), L200 (PLL2RDY reads PLL2ON)"),
            "reset 0, PLL2 unused",
        ),
        (
            "CR",
            "PLL2RDY",
            Ign,
            dropped("200", "read-only"),
            "read-only",
        ),
        (
            "CR",
            "PLL3ON",
            Obs,
            format!("{RCC_CS} L201 (stored), L202 (PLL3RDY reads PLL3ON)"),
            "reset 0, PLL3 unused",
        ),
        (
            "CR",
            "PLL3RDY",
            Ign,
            dropped("202", "read-only"),
            "read-only",
        ),
        (
            "CFGR",
            "SWS",
            Ign,
            dropped("226", "read-only, SW's value"),
            "read-only; read back after SW by the clock rule",
        ),
        ("CFGR", "STOPWUCK", Ign, dropped("227", "a tag"), "reset 0"),
        (
            "CFGR",
            "STOPKERWUCK",
            Ign,
            dropped("228", "a tag"),
            "reset 0",
        ),
        ("CFGR", "RTCPRE", Ign, dropped("229", "a tag"), "reset 0"),
        ("CFGR", "HRTIMSEL", Ign, dropped("230", "a tag"), "reset 0"),
        (
            "CFGR",
            "TIMPRE",
            Obs,
            format!("{RCC_CS} L231 (stored), L1490–1494 (the timers' clock multiplier)"),
            "reset 0, as the solved clock's timpre",
        ),
        (
            "CFGR",
            "MCO#PRE",
            Ign,
            dropped("233, L235", "tags"),
            "reset 0",
        ),
        ("CFGR", "MCO#", Ign, dropped("234, L236", "tags"), "reset 0"),
    ] {
        let judge = format!("{held}; the model: {source}");
        t.push(Entry {
            read_only: what.starts_with("read-only"),
            ..e(
                "RCC",
                register,
                field,
                W,
                class,
                &judge,
                &source,
                &format!("{word}, {what}; {held} (RM0433 Rev 9 pp. 383, 393, 399)"),
            )
        });
    }
    for (field, what) in [
        ("PLLSRC_CSI", "PLLSRC's low bit, 0: PLLSRC 10 is the HSE"),
        ("PLLSRC_HSE", "PLLSRC's high bit, 1: PLLSRC 10 is the HSE"),
    ] {
        t.push(e(
            "RCC",
            "PLLCKSELR",
            field,
            W,
            Rule,
            pll_rule,
            &pll_stored,
            &format!("{word}, {what}: PLLSRC's bits, the topology's whole word (clock.hse); also observed: {pll_stored}"),
        ));
    }
    let acr_source = format!(
        "STM32H7_FlashController.cs L76–80 (LATENCY and WRHIGHFREQ stored, read back, no wait state); {hse_measured}: written 0x11, read back 0x11"
    );
    for field in ["LATENCY", "WRHIGHFREQ"] {
        t.push(e(
            "FLASH",
            "ACR",
            field,
            W,
            Rule,
            "aethelgard_ir::vos::flash_at_reset on clock.hse.flash_acr (RM0433 Rev 9 Table 17's least VOS Scale 2 row at hclk's fastest; AET-WO-4240b Q6), held again by the twin's HSE clock rule (clock_access: one write of the topology's word after the PLL1RDY read, one read back, both before SW)",
            &acr_source,
            &format!(
                "written whole before SW and read back; also ignored-by-model: {acr_source}"
            ),
        ));
    }

    // ---- GPIO.
    t.push(e(
        "GPIO",
        "OTYPER",
        "OT#",
        W,
        Ign,
        "OTYPER is not stored: AET-WO-4300b FEEDBACK §10 (pass 3, all-ones written and read back, measured); the twin lists every configured port's OTYPER as unobservable",
        "AET-WO-4300b FEEDBACK §10, measured",
        "written whole from the pins' peripherals (contract D5, B0): the proof's expected word is computed in svd-hal (oracle_otyper), not by an aethelgard-ir rule",
    ));
    let pin_routing = "AET-WO-4300 FEEDBACK §0: STM32_GPIOPort forwards a timer channel's level to a pin only while its MODER is AF and its AFR selects that function; Renode's USART has no pin (AET-WO-4300b FEEDBACK §0) and a BSRR write drives a pin whatever MODER says (AET-WO-4200 FEEDBACK)";
    for (register, field) in [("MODER", "MODER#"), ("AFRL", "AFSEL#"), ("AFRH", "AFSEL#")] {
        t.push(e(
            "GPIO",
            register,
            field,
            W,
            Same,
            ORACLE_ONLY,
            "",
            &format!(
                "the model acts on it only for a timer channel's pin ({pin_routing}); the table cannot see the pin's role, so the weaker class; the twin's register image and serial pin judge compare it with the topology (consistency)"
            ),
        ));
    }
    for (register, field, what) in [
        (
            "OSPEEDR",
            "OSPEED#",
            "no edge rate is modelled; `check speeds` judges the chosen speed's fmax with svd-hal's own table (SpeedCheck), not an aethelgard-ir rule",
        ),
        (
            "PUPDR",
            "PUPD#",
            "no pull is modelled; written whole per port by `split` (AET-WO-4230 R5), every pin's field at its role's pull or its reset value, and a motor-output pin's field is independent-rule instead (silicon::implied_pupd, no internal pull, AET-WO-4300i D0; see motor_pupd)",
        ),
    ] {
        t.push(e(
            "GPIO",
            register,
            field,
            W,
            Same,
            ORACLE_ONLY,
            "",
            &format!(
                "stored (only OTYPER is unstored among a port's registers, AET-WO-4300b FEEDBACK §10) with no reaction known: {what}; STM32_GPIOPort.cs is not held here"
            ),
        ));
    }
    for field in ["BS#", "BR#"] {
        t.push(e(
            "GPIO",
            "BSRR",
            field,
            W,
            Obs,
            "a BSRR write sets each pin's connection whatever MODER says (AET-WO-4200 FEEDBACK, STM32_GPIOPort.cs read; AET-WO-4300 FEEDBACK §0): a chip select drives the SPI multiplexer, and the device answers only while selected (AET-WO-4210 F11)",
            "AET-WO-4200 FEEDBACK (STM32_GPIOPort.cs read), AET-WO-4300 FEEDBACK §0",
            "a run-time value: a chip select's set or reset",
        ));
    }

    // ---- I2C.
    let i2c_unstored = "AET-WO-4300b FEEDBACK §10 (pass 3, measured): DNF, ANFOFF, TXDMAEN, SBC, WUPEN, GCEN, SMBHEN, SMBDEN, ALERTEN, PECEN are not stored";
    for field in [
        "TXIE",
        "RXIE",
        "ADDRIE",
        "NACKIE",
        "STOPIE",
        "TCIE",
        "ERRIE",
        "RXDMAEN",
        "NOSTRETCH",
    ] {
        t.push(e(
            "I2C",
            "CR1",
            field,
            W,
            Rule,
            I2C_CR1_RULE,
            "",
            "stored by the model (not among the unstored bits of AET-WO-4300b FEEDBACK §10); STM32F7_I2C.cs is not held, so no reaction is claimed",
        ));
    }
    for field in [
        "DNF", "ANFOFF", "TXDMAEN", "SBC", "WUPEN", "GCEN", "SMBHEN", "SMBDEN", "ALERTEN", "PECEN",
    ] {
        t.push(e(
            "I2C",
            "CR1",
            field,
            W,
            Rule,
            I2C_CR1_RULE,
            i2c_unstored,
            &format!("also ignored-by-model: {i2c_unstored}"),
        ));
    }
    t.push(e(
        "I2C",
        "CR1",
        "PE",
        W,
        Same,
        ORACLE_ONLY,
        "",
        "the rule's CR1 has PE clear and the enable adds it, so no aethelgard-ir rule decides PE = 1; stored (AET-WO-4300b FEEDBACK §10), and STM32F7_I2C.cs is not held, so no reaction is claimed",
    ));
    for field in ["SCLL", "SCLH", "SDADEL", "SCLDEL", "PRESC"] {
        t.push(e(
            "I2C",
            "TIMINGR",
            field,
            W,
            Rule,
            TIMINGR_RULE,
            "AET-WO-4300b FEEDBACK §10 (all of TIMINGR not stored, measured)",
            "also ignored-by-model: TIMINGR is not stored (AET-WO-4300b FEEDBACK §10, measured), so the twin cannot tell any SCL timing; the twin lists it as unobservable",
        ));
    }
    let i2c_read = "the device's model answered the firmware's read at its address, with the register pointer written and one byte read back (AET-WO-4220 FEEDBACK P1.3, measured: I2C 0x76 register 0xD0 read 0x5A; the model logged `write 1 byte(s), pointer 0xD0` and `read 1 byte(s)`)";
    for (field, what) in [
        ("SADD", "the address: only the device at it answered"),
        (
            "RD_WRN",
            "the direction: a pointer written, then a byte read",
        ),
        ("NBYTES", "the count: one byte each way"),
        ("START", "a transfer started"),
    ] {
        t.push(e(
            "I2C",
            "CR2",
            field,
            W,
            Obs,
            i2c_read,
            "AET-WO-4220 FEEDBACK P1.3, measured",
            &format!("{what}; a run-time value"),
        ));
    }
    for field in [
        "AUTOEND", "ADD#", "HEAD#R", "STOP", "NACK", "RELOAD", "PECBYTE",
    ] {
        t.push(e(
            "I2C",
            "CR2",
            field,
            W,
            Same,
            ORACLE_ONLY,
            "",
            "STM32F7_I2C.cs is not held and no measurement isolates it: no reaction is claimed",
        ));
    }
    t.push(e(
        "I2C",
        "TXDR",
        "TXDATA",
        W,
        Obs,
        i2c_read,
        "AET-WO-4220 FEEDBACK P1.3, measured",
        "the pointer byte reached the device's model; a run-time value",
    ));
    for field in [
        "ADDRCF", "NACKCF", "STOPCF", "BERRCF", "ARLOCF", "OVRCF", "PECCF", "TIMOUTCF", "ALERTCF",
    ] {
        t.push(e(
            "I2C",
            "ICR",
            field,
            W,
            Same,
            ORACLE_ONLY,
            "",
            "write-1-to-clear (RM0433 Rev 9 §47.9.8, p. 2015); STM32F7_I2C.cs is not held: no reaction is claimed",
        ));
    }

    // ---- SPI: CR1, CFG1, CFG2 written whole from the rule's words.
    for (register, field, note) in [
        (
            "CR1",
            "SPE",
            format!(
                "also observed: {SPI_CS} L92–105 (SPE starts a transfer or clears the FIFOs and TSIZE)"
            ),
        ),
        (
            "CR1",
            "CSTART",
            format!("also observed: {SPI_CS} L108–115 (CSTART starts the transfer)"),
        ),
        (
            "CR1",
            "CSUSP",
            format!("{SPI_CS} L116 (stored, set-only; 0 here)"),
        ),
        ("CR1", "IOLOCK", format!("{SPI_CS} L133 (stored)")),
        (
            "CR1",
            "SSI",
            format!(
                "also ignored-by-model: {SPI_CS} L129, a tag; measured, AET-WO-4230 FEEDBACK §2 (SSI 0x1000 reads 0)"
            ),
        ),
        (
            "CR1",
            "MASRX",
            format!("also ignored-by-model: {SPI_CS} L107, a tag"),
        ),
        (
            "CR1",
            "HDDIR",
            format!("also ignored-by-model: {SPI_CS} L128, a tag"),
        ),
        (
            "CR1",
            "CRC#_#",
            format!("also ignored-by-model: {SPI_CS} L130, a tag"),
        ),
        (
            "CR1",
            "RCRCINI",
            format!("also ignored-by-model: {SPI_CS} L131, a tag"),
        ),
        (
            "CR1",
            "TCRCINI",
            format!("also ignored-by-model: {SPI_CS} L132, a tag"),
        ),
        (
            "CFG1",
            "DSIZE",
            format!("also observed: {SPI_CS} L152 (the frame size the transfer uses)"),
        ),
        ("CFG1", "RXDMAEN", format!("{SPI_CS} L162 (stored)")),
        ("CFG1", "TXDMAEN", format!("{SPI_CS} L164 (stored)")),
        (
            "CFG1",
            "MBR",
            format!(
                "also ignored-by-model: {SPI_CS} L169, a tag; measured, AET-WO-4230 FEEDBACK §2 (MBR 7 reads 0); the twin renders no SCK rate"
            ),
        ),
        (
            "CFG1",
            "FTHLV",
            format!("also ignored-by-model: {SPI_CS} L153, a tag"),
        ),
        (
            "CFG1",
            "UDRCFG",
            format!("also ignored-by-model: {SPI_CS} L159, a tag"),
        ),
        (
            "CFG1",
            "UDRDET",
            format!("also ignored-by-model: {SPI_CS} L160, a tag"),
        ),
        (
            "CFG1",
            "CRCSIZE",
            format!("also ignored-by-model: {SPI_CS} L165, a tag"),
        ),
        (
            "CFG1",
            "CRCEN",
            format!("also ignored-by-model: {SPI_CS} L167, a tag"),
        ),
        (
            "CFG2",
            "MASTER",
            format!(
                "also ignored-by-model as behaviour: {SPI_CS} L188 always reads 1 (only master mode is modelled), while silicon clears MASTER on a mode fault (AET-WO-3302 bench, first silicon: CFG2 read 0 with SSM = 0; AET-WO-4230 FEEDBACK notes); see SR.MODF"
            ),
        ),
        (
            "CFG2",
            "LSBFRST",
            format!("also observed: {SPI_CS} L195 (the byte order the transfer uses)"),
        ),
        (
            "CFG2",
            "SSM",
            format!(
                "also ignored-by-model: {SPI_CS} L198, a tag; measured, AET-WO-4230 FEEDBACK §2 (SSM reads 0)"
            ),
        ),
        (
            "CFG2",
            "MSSI",
            format!("also ignored-by-model: {SPI_CS} L175, a tag"),
        ),
        (
            "CFG2",
            "MIDI",
            format!("also ignored-by-model: {SPI_CS} L176, a tag"),
        ),
        (
            "CFG2",
            "IOSWP",
            format!("also ignored-by-model: {SPI_CS} L183, a tag"),
        ),
        (
            "CFG2",
            "COMM",
            format!("also ignored-by-model: {SPI_CS} L185, a tag"),
        ),
        (
            "CFG2",
            "SP",
            format!("also ignored-by-model: {SPI_CS} L186, a tag"),
        ),
        (
            "CFG2",
            "CPHA",
            format!("also ignored-by-model: {SPI_CS} L196, a tag"),
        ),
        (
            "CFG2",
            "CPOL",
            format!("also ignored-by-model: {SPI_CS} L197, a tag"),
        ),
        (
            "CFG2",
            "SSIOP",
            format!("also ignored-by-model: {SPI_CS} L200, a tag"),
        ),
        (
            "CFG2",
            "SSOE",
            format!("also ignored-by-model: {SPI_CS} L201, a tag"),
        ),
        (
            "CFG2",
            "SSOM",
            format!("also ignored-by-model: {SPI_CS} L202, a tag"),
        ),
        (
            "CFG2",
            "AFCNTR",
            format!(
                "AET-WO-4230 R4 (the architect's ruling on Q-D; RM0433 Rev 9 §50.11.4): 1 on every master, so the controller keeps driving its pins between transfers (ST's HAL MasterKeepIOState); the rule's CFG2 carries it, and a generator that clears it fails the proof (R2-gen's AFCNTR mutant); also ignored-by-model: {SPI_CS} L203, a tag"
            ),
        ),
    ] {
        t.push(e("SPI", register, field, W, Rule, SPI_RULE, "", &note));
    }
    t.push(e(
        "SPI",
        "CR2",
        "TSIZE",
        W,
        Obs,
        &format!("{SPI_CS} L146 and L376–385: the transfer counts TSIZE packets and ends at it"),
        &format!("{SPI_CS} L146"),
        "a run-time value",
    ));
    t.push(e(
        "SPI",
        "CR2",
        "TSER",
        W,
        Ign,
        &format!("{SPI_CS} L149: a tag"),
        &format!("{SPI_CS} L149"),
        "",
    ));
    t.push(e(
        "SPI",
        "TXDR",
        "TXDR",
        W,
        Obs,
        &format!("{SPI_CS} L277–281: a write is queued and transmitted to the selected device"),
        &format!("{SPI_CS} L277"),
        "a run-time value (one-byte writes)",
    ));
    t.push(e(
        "SPI",
        "IFCR",
        "EOTC",
        W,
        Obs,
        &format!("{SPI_CS} L251–257: EOTC resets the transmission state"),
        &format!("{SPI_CS} L251"),
        "",
    ));
    t.push(e(
        "SPI",
        "IFCR",
        "SUSPC",
        W,
        Obs,
        &format!("{SPI_CS} L267–273: SUSPC clears SUSP"),
        &format!("{SPI_CS} L267"),
        "written 0",
    ));
    // AET-WO-3310 F19: the generated driver closes a transfer with EOTC | TXTFC, since
    // TXDR writes are ignored while TXTF is set (RM0433 Rev 9 §50.4.11). Still a tag
    // in the model, so the twin cannot show TXTF held.
    t.push(e(
        "SPI",
        "IFCR",
        "TXTFC",
        W,
        Ign,
        &format!("{SPI_CS} L258: a tag"),
        &format!("{SPI_CS} L258: a tag"),
        "written 1 with EOTC",
    ));
    for (field, line) in [
        ("UDRC", 259),
        ("OVRC", 260),
        ("CRCEC", 261),
        ("TIFREC", 262),
        ("MODFC", 263),
        ("TSERFC", 266),
    ] {
        let src = format!("{SPI_CS} L{line}: a tag");
        t.push(e("SPI", "IFCR", field, W, Ign, &src, &src, "written 0"));
    }
    t.push(e(
        "SPI",
        "SR",
        "MODF",
        R,
        Ign,
        &format!(
            "{SPI_CS} L238: MODF is a tag, so the model raises no mode fault, and CFG2.MASTER always reads 1 (L188)"
        ),
        &format!("{SPI_CS} L238, L188"),
        "the bring-up depends on MODF staying 0: on first silicon (AET-WO-3302 bench, SSM = 0) the first SPE raised it (SR 0x0000_1202) and cleared MASTER, demoting the controller to a disabled slave; the twin cannot show it. SSM | SSI before SPE is proved by Kani (AET-WO-4230 B1's MODF guard)",
    ));

    // ---- USART.
    for field in ["DIV_FRACTION", "DIV_MANTISSA"] {
        t.push(e(
            "USART",
            "BRR",
            field,
            W,
            Rule,
            BRR_RULE,
            "",
            "check_brr holds the nearest whole USARTDIV, so a BRR one off fails it; serial::check_silicon also judges the worst-case receiver tolerance (HSI's extremes and the peer) at solve (SerialBaudTolerance). Stored (16 bits, STM32F7_USART.cs L210 per aethelgard-twin boot.rs) and read back by the twin's register image; the model renders no wire time (AET-WO-4300b FEEDBACK §10)",
        ));
    }
    let usart_src = "AET-WO-4300b FEEDBACK §0 (STM32F7_USART.cs read): a TDR write reaches the backend only through TransmitCharacter, when TE and UE are set; UARTBase.cs L80–92: an injected byte is queued only when RE and UE are set";
    for (field, what) in [
        (
            "UE",
            "measured: with UE clear nothing is captured (AET-WO-4300b FEEDBACK P2.3)",
        ),
        ("TE", "the transmitter"),
        ("RE", "the receiver: the echo needs it"),
    ] {
        t.push(e("USART", "CR1", field, W, Obs, usart_src, usart_src, what));
    }
    let usart_stored = "stored (AET-WO-4300b FEEDBACK §0: UE, RE, TE, RXNEIE, TCIE, TXEIE, PEIE, PS, PCE, OVER8, RTOIE) with no reaction claimed; the twin's register image compares it with the topology (aethelgard_twin::boot::expected), which is consistency";
    for field in [
        "RXNEIE_RXFNEIE",
        "TCIE",
        "TXEIE_TXFNFIE",
        "PEIE",
        "PS",
        "PCE",
        "OVER#",
        "RTOIE",
    ] {
        t.push(e(
            "USART",
            "CR1",
            field,
            W,
            Same,
            ORACLE_ONLY,
            "",
            usart_stored,
        ));
    }
    let usart_unstored = "not among the bits the model stores (AET-WO-4300b FEEDBACK §0); M0 and M1 tags measured (P4.1); FIFOEN in bits the model reserves (measured, AET-WO-4300b fix 2 f1)";
    for field in [
        "UESM", "IDLEIE", "WAKE", "M#", "MME", "CMIE", "DEDT", "DEAT", "EOBIE", "FIFOEN", "TXFEIE",
        "RXFFIE",
    ] {
        t.push(e(
            "USART",
            "CR1",
            field,
            W,
            Ign,
            usart_unstored,
            "AET-WO-4300b FEEDBACK §0, P4.1, measured",
            "the serial judge reads M0, M1 and FIFOEN only in the words the access log shows written (consistency)",
        ));
    }
    t.push(e(
        "USART",
        "CR2",
        "STOP",
        W,
        Same,
        ORACLE_ONLY,
        "",
        "stored (the only stored CR2 field, AET-WO-4300b FEEDBACK §0) with no reaction claimed; the twin's register image compares it with the topology (consistency)",
    ));
    for field in [
        "SLVEN", "DIS_NSS", "ADDM#", "LBDL", "LBDIE", "LBCL", "CPHA", "CPOL", "CLKEN", "LINEN",
        "SWAP", "RXINV", "TXINV", "DATAINV", "MSBFIRST", "ABREN", "ABRMODE", "RTOEN", "ADD",
    ] {
        t.push(e(
            "USART",
            "CR2",
            field,
            W,
            Ign,
            "STOP is the only CR2 field the model stores (AET-WO-4300b FEEDBACK §0); RXINV and TXINV are tags, measured (P4.1)",
            "AET-WO-4300b FEEDBACK §0, P4.1, measured",
            "",
        ));
    }
    t.push(e(
        "USART",
        "TDR",
        "TDR",
        W,
        Obs,
        "the bytes written reach the capture (AET-WO-4300b FEEDBACK P2.1, measured)",
        "AET-WO-4300b FEEDBACK P2.1, measured",
        "a run-time value",
    ));

    // ---- TIM: every register written whole by a timer's start.
    let tim_model = "AET-WO-4300a FEEDBACK §0 (STM32_Timer.cs read)";
    for (register, field, what) in [
        (
            "PSC",
            "PSC",
            "also observed: stored as the divider (STM32_Timer.cs per AET-WO-4300a FEEDBACK §0)",
        ),
        (
            "ARR",
            "ARR",
            "also observed: the update limit (STM32_Timer.cs L59 per AET-WO-4300a FEEDBACK §0)",
        ),
        (
            "CCR#",
            "CCR#",
            "also observed: the compare limit that ends the pulse (STM32_Timer.cs L105–124 per AET-WO-4300a FEEDBACK §0)",
        ),
    ] {
        t.push(e("TIM", register, field, W, Rule, TIM_RULE, "", what));
    }
    t.push(e(
        "TIM",
        "CR1",
        "CEN",
        W,
        Obs,
        &format!("CEN starts the counter at 0: {tim_model}, STM32_Timer.cs L143–151"),
        tim_model,
        "",
    ));
    t.push(e(
        "TIM",
        "CR1",
        "OPM",
        W,
        Obs,
        &format!("OPM stops the counter at the first update: {tim_model}, STM32_Timer.cs L57"),
        tim_model,
        "written 0",
    ));
    for field in ["ARPE", "UDIS", "URS", "DIR", "CMS"] {
        t.push(e(
            "TIM",
            "CR1",
            field,
            W,
            Same,
            ORACLE_ONLY,
            "",
            "stored (bits 0–7, STM32_Timer.cs L143–165 per aethelgard-twin boot.rs) with no reaction claimed; the twin's register image compares it with the topology (consistency)",
        ));
    }
    for field in ["CKD", "UIFREMAP"] {
        t.push(e(
            "TIM",
            "CR1",
            field,
            W,
            Ign,
            "outside the bits the model stores (CKD a tag; CR1 stored bits 0–7): AET-WO-4300a FEEDBACK §0",
            "AET-WO-4300a FEEDBACK §0",
            "",
        ));
    }
    t.push(e(
        "TIM",
        "CCMR#",
        "OC#M[#:#]",
        W,
        Obs,
        "PWM mode 1 sets the output at the update and clears it at the compare: AET-WO-4300a FEEDBACK §0 (STM32_Timer.cs L50–83, L105–124)",
        "AET-WO-4300a FEEDBACK §0",
        "",
    ));
    t.push(e(
        "TIM",
        "CCMR#",
        "OC#M[#]",
        W,
        Ign,
        "OCxM is 3 bits in the model; bit 3 is reserved there (AET-WO-4300a FEEDBACK §0)",
        "AET-WO-4300a FEEDBACK §0",
        "",
    ));
    for field in ["OC#PE", "OC#FE", "OC#CE"] {
        t.push(e(
            "TIM",
            "CCMR#",
            field,
            W,
            Ign,
            "a tag (AET-WO-4300a FEEDBACK §0); the twin lists OCxPE as unobservable",
            "AET-WO-4300a FEEDBACK §0",
            "",
        ));
    }
    t.push(e(
        "TIM",
        "CCMR#",
        "CC#S",
        W,
        Same,
        ORACLE_ONLY,
        "",
        "stored (STM32_Timer.cs L425–445 per aethelgard-twin boot.rs) with no reaction claimed; the twin's register image compares it with the topology (consistency)",
    ));
    for field in ["CC#E", "CC#P", "CC#NP"] {
        t.push(e(
            "TIM",
            "CCER",
            field,
            W,
            Same,
            ORACLE_ONLY,
            "",
            "stored (aethelgard-twin boot.rs: CCxE, CCxP and CCxNP stored) with no reaction claimed; the twin's register image compares it with the topology (consistency)",
        ));
    }
    t.push(e(
        "TIM",
        "CCER",
        "CC#NE",
        W,
        Ign,
        "a tag (AET-WO-4300a FEEDBACK §0)",
        "AET-WO-4300a FEEDBACK §0",
        "",
    ));
    for field in [
        "MOE", "AOE", "BKE", "BKP", "BKF", "BK#E", "BK#P", "BK#F", "DTG", "LOCK", "OSSI", "OSSR",
    ] {
        t.push(e(
            "TIM",
            "BDTR",
            field,
            W,
            Ign,
            "every BDTR field is a tag, MOE included (AET-WO-4300a FEEDBACK §0, STM32_Timer.cs L377–386); the twin lists MOE and BKE as unobservable",
            "AET-WO-4300a FEEDBACK §0",
            "",
        ));
    }
    t.push(e(
        "TIM",
        "EGR",
        "UG",
        W,
        Obs,
        "UG zeroes the counter: AET-WO-4300a FEEDBACK §0 (STM32_Timer.cs L265–295)",
        "AET-WO-4300a FEEDBACK §0",
        "it does not touch a channel's output in the model",
    ));
    for field in ["CC#G", "COMG", "TG", "BG", "B#G"] {
        t.push(e(
            "TIM",
            "EGR",
            field,
            W,
            Same,
            ORACLE_ONLY,
            "",
            "written 0; no measurement or held source line shows the model's handling",
        ));
    }

    // ---- ADC (`AET-WO-1211b`; `1211` §2.7 (c)): a pin device's ADC input's
    // bring-up, held by the board crate's proof
    // (`adcN_bring_up_is_in_order_and_bounded`, whose words are the
    // oracle's, consistency) and the bench. Since `AET-WO-1211c` the twin
    // runs it: `PCSEL` and `SQR1` are in the image it reads back, and `RES`
    // decides the code the ADC witness judges (`1211c` P4e), so the three
    // are observed; `ADCAL`, `JQDIS` and `SMP#` are tags the model logs as
    // unhandled (measured, `1211c` M4); every other field is silicon-only
    // (`1211` §4 A0, A1: the model starts in `0x0FC00000` and gives `ADRDY`
    // and the calibration at once, and models no kernel clock).
    let adc_judge = "none: Renode's ADC model starts in 0x0FC00000, gives ADRDY and the calibration at once and models no kernel clock or sampling time (AET-WO-1211 §4 A0, A1), so the twin cannot see this field; the board crate's proof holds the word to its oracle, which is consistency, and only the bench reads the silicon";
    let adc_class = |register: &str, field: &str| -> (Class, &'static str, &'static str) {
        match (register, field) {
            ("PCSEL", _) => (
                Obs,
                "the twin's image (aethelgard-twin boot::expected, AET-WO-1211c): ADCn.PCSEL read back against the specification's channels",
                "STM32_ADC_Common.cs L196 (the model warns of a channel not preselected); AET-WO-1211c FEEDBACK §2, measured (PCSEL 0x20)",
            ),
            ("SQR#", _) => (
                Obs,
                "the twin's image (aethelgard-twin boot::expected, AET-WO-1211c): ADCn.SQR1 read back, and DR returns the sequenced channel's sample",
                "AET-WO-1211c FEEDBACK §2, measured (SQR1 0x140, DR 0x745 at 1.5 V on INP5)",
            ),
            ("CFGR", "RES") => (
                Obs,
                "the ADC witness (AET-WO-1211c): the code DR holds after the firmware's read is the declared resolution's; 12 bits alone is run",
                "AET-WO-1211c FEEDBACK §2, measured (RES 010 converts at 12 bits, P4e)",
            ),
            ("CR", "ADCAL") | ("CFGR", "JQDIS") | ("SMPR#", _) => (
                Ign,
                "none: the model logs the write as an unhandled tag and stores nothing",
                "AET-WO-1211c FEEDBACK §2, measured (Unhandled bits: ADCAL, JQDIS, SMP5)",
            ),
            _ => (Si, adc_judge, ""),
        }
    };
    for (register, fields) in [
        (
            "CR",
            &[
                "ADCAL",
                "ADCALDIF",
                "ADCALLIN",
                "ADDIS",
                "ADEN",
                "ADSTART",
                "ADSTP",
                "ADVREGEN",
                "BOOST",
                "DEEPPWD",
                "JADSTART",
                "JADSTP",
                "LINCALRDYW#",
            ][..],
        ),
        (
            "CFGR",
            &[
                "AUTDLY", "AWD1CH", "AWD1EN", "AWD1SGL", "CONT", "DISCEN", "DISCNUM", "DMNGT",
                "EXTEN", "EXTSEL", "JAUTO", "JAWD1EN", "JDISCEN", "JQDIS", "JQM", "OVRMOD", "RES",
            ][..],
        ),
        (
            "ISR",
            &[
                "ADRDY", "AWD#", "EOC", "EOS", "EOSMP", "JEOC", "JEOS", "JQOVF", "LDORDY", "OVR",
            ][..],
        ),
        ("PCSEL", &["PCSEL"][..]),
        ("SMPR#", &["SMP#"][..]),
        ("SQR#", &["L", "SQ#"][..]),
        (
            "CCR",
            &[
                "CKMODE", "DAMDF", "DELAY", "DUAL", "PRESC", "TSEN", "VBATEN", "VREFEN",
            ][..],
        ),
    ] {
        for field in fields {
            let (class, judge, source) = adc_class(register, field);
            t.push(e(
                "ADC",
                register,
                field,
                W,
                class,
                judge,
                source,
                "written by the ADC bring-up (RM0433 Rev 9 ch. 25; spike/1211b/adc-contract.md): ADEN and ADSTART read-modify-write with the other command bits 0, every other word whole",
            ));
        }
    }
    t
}

// ------------------------------------------------------------ the twin's limits

/// The registers each model of a scripted part answers 0x00 with a warning,
/// one row per set, as the repository lists them: (part, what, source).
/// Renode's stock BME280, TMP117 and flash models are not held, so no list
/// exists for them and none is added.
const MODEL_SETS: [(&str, &str, &str); 5] = [
    (
        "ICM20948",
        "0x06.CLKSEL",
        "a tag in Renode's stock model: the script's configure write 0x06 = 0x01 warns `Tags: CLKSEL (0x1)` and is not stored (AET-WO-4210 FEEDBACK P1.3, measured; aethelgard-twin model.rs ICM_WRITE_WARNINGS)",
    ),
    (
        "ICM42688P",
        "bank1:0x0F,0x10",
        "factory-trimmed `0xXX` values with no datasheet fact: read 0x00, writes ignored, a warning (AET-WO-4220 FEEDBACK D-B7; models/renode/ICM42688P.cs L203, L295)",
    ),
    (
        "ICM42688P",
        "bank2:0x3B",
        "a factory-trimmed `0xXX` value with no datasheet fact: read 0x00, writes ignored, a warning (AET-WO-4220 FEEDBACK D-B7; models/renode/ICM42688P.cs L203, L295)",
    ),
    (
        "ICM42688P",
        "bank3,bank4",
        "banks 3 and 4 are not modelled: every access reads 0x00 with a warning (AET-WO-4220 FEEDBACK D-B7; models/renode/ICM42688P.cs L201–204)",
    ),
    (
        "BMP581",
        "reserved",
        "every reserved address reads 0x00, ignores writes and warns (AET-WO-4220 FEEDBACK D-B7; models/renode/BMP581.cs L202, L230)",
    ),
];

/// Each device whose script the firmware runs: the twin has a model for its
/// part (the composition's `answers`) and the part has a script.
fn scripted(topology: &SolvedTopology) -> Vec<(String, String)> {
    let answers = |part: &str| aethelgard_twin::model::model(part).is_ok_and(|m| m.is_some());
    topology
        .i2c_devices_in_order()
        .into_iter()
        .map(|(r, d)| (r.to_owned(), d.part.clone()))
        .chain(
            topology
                .spi_devices_in_order()
                .into_iter()
                .map(|(r, d)| (r.to_owned(), d.part.clone())),
        )
        .filter(|(_, part)| answers(part))
        .collect()
}

fn wait_rows(topology: &SolvedTopology) -> Result<Vec<LedgerRow>, LedgerError> {
    let parts = aethelgard_ir::parts::table().map_err(|e| LedgerError::Fields(e.to_string()))?;
    let settles: Vec<(String, String, u32)> = scripted(topology)
        .into_iter()
        .filter_map(|(reference, part)| {
            let settle = parts
                .get(&part)
                .and_then(|p| p.script.as_ref())
                .and_then(|s| s.settle_us)
                .filter(|&s| s > 0)?;
            Some((reference, part, settle))
        })
        .collect();
    // The data wait is one, the largest (`AET-WO-4230` R6), after the
    // power-up wait where a part has one (`AET-WO-4422`).
    let wait = settles.iter().map(|s| s.2).max().unwrap_or(0);
    let power_up = scripted(topology)
        .iter()
        .map(|(_, part)| aethelgard_svd_hal::board::power_up_us(part))
        .max()
        .unwrap_or(0);
    let first = if power_up > 0 {
        format!(
            "after its power-up wait ({power_up} µs, AET-WO-4422), the bring-up waits once more"
        )
    } else {
        "the bring-up waits once".to_owned()
    };
    let mut out = Vec::new();
    for (reference, part, settle) in settles {
        let Some(script) = parts.get(&part).and_then(|p| p.script.as_ref()) else {
            continue;
        };
        let condition = script.start_up.required_settle().map_or_else(
            || "no start-up is printed (a stand-in)".to_owned(),
            |(us, c)| format!("{c} ({us} µs)"),
        );
        out.push(LedgerRow {
            id: format!("WAIT.{reference}"),
            family: "WAIT".into(),
            register: String::new(),
            field: reference.clone(),
            pos: 0,
            width: 0,
            access: "none",
            value: Some(settle),
            class: Class::SiliconOnly,
            judge: format!(
                "aethelgard_ir::parts at load (SettleBelowStartUp, WO §1.9): {part}'s settle_us {settle} µs, {condition}"
            ),
            note: format!(
                "{first}, after every scripted device's configuration and before any data read, for the largest settle_us among them ({wait} µs), which covers this one's because the devices power up together (AET-WO-4230 R6, the architect's ruling on Q-E); the twin runs the spin about 1.92 times long and models no instruction timing (AET-WO-4220 F2, D-B5), so only the bench shows the wait suffices; start-up: {}",
                script.start_up.condition
            ),
            acknowledged: None,
            reason: None,
            address: None,
        });
    }
    Ok(out)
}

fn model_rows(topology: &SolvedTopology) -> Vec<LedgerRow> {
    let mut out = Vec::new();
    for (reference, part) in scripted(topology) {
        for (_, what, source) in MODEL_SETS.iter().filter(|m| m.0 == part) {
            out.push(LedgerRow {
                id: format!("MODEL.{reference}.{what}"),
                family: "MODEL".into(),
                register: String::new(),
                field: format!("{reference} {what}"),
                pos: 0,
                width: 0,
                access: "none",
                value: Some(0),
                class: Class::IgnoredByModel,
                judge: (*source).to_owned(),
                note: format!("{part}: what silicon answers there is not modelled"),
                acknowledged: None,
                reason: None,
                address: None,
            });
        }
    }
    out
}

// ------------------------------------------------------------ the ledger

fn access_name(a: FieldAccess) -> &'static str {
    match a {
        FieldAccess::Written => "written",
        FieldAccess::Reset => "reset",
    }
}

fn id_of(f: &FieldUse) -> String {
    match f.access {
        FieldAccess::Written => f.id(),
        FieldAccess::Reset => format!("{}@reset", f.id()),
    }
}

/// The ledger's register rows, one per field `fields` lists (and `SR.MODF`
/// of each SPI controller), each classed by `table`.
pub fn register_rows(fields: &[FieldUse], table: &[Entry]) -> Result<Vec<LedgerRow>, LedgerError> {
    let facts = cmsis::register_facts().map_err(|e| LedgerError::Fields(e.to_string()))?;
    // The generated `Reset` enables the FPU before `main` (svd-hal
    // board/firmware.rs: `ldr r0, =0xE000ED88`, `orr r1, r1, #0x00F00000`,
    // `str`): a read-modify-write of `CPACR`'s CP10 and CP11 (bits 21:20 and
    // 23:22) to full access, `0b11`. `register_fields` lists only the board
    // crate's register writes, so the tier-2 completeness test found this one
    // missing (AET-WO-4230 §5.4).
    let mut uses: Vec<FieldUse> = [("CP10", 20u8), ("CP11", 22)]
        .into_iter()
        .map(|(field, pos)| FieldUse {
            family: "CORE".into(),
            register: "SCB.CPACR".into(),
            offset: CPACR_OFFSET,
            field: field.into(),
            pos,
            width: 2,
            access: FieldAccess::Written,
            value: Some(0b11),
            whole_word: false,
        })
        .collect();
    uses.extend_from_slice(fields);
    // The controllers' mode-fault flag, which the bring-up depends on staying
    // at reset (the architect's first-silicon note).
    let spis: Vec<String> = fields
        .iter()
        .filter(|f| f.family == "SPI")
        .filter_map(|f| f.register.split_once('.').map(|(i, _)| i.to_owned()))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    for spi in spis {
        let (pos, width) = facts
            .field("SPI_SR_MODF")
            .map_err(|e| LedgerError::Fields(e.to_string()))?;
        let offset = facts
            .layout("SPI")
            .and_then(|l| l.offset("SR", 0))
            .map_err(|e| LedgerError::Fields(e.to_string()))?;
        uses.push(FieldUse {
            family: "SPI".into(),
            register: format!("{spi}.SR"),
            offset,
            field: "MODF".into(),
            pos: u8::try_from(pos).unwrap_or(u8::MAX),
            width: u8::try_from(width).unwrap_or(u8::MAX),
            access: FieldAccess::Reset,
            value: Some(0),
            whole_word: false,
        });
    }
    let mut out = Vec::new();
    for f in &uses {
        let id = id_of(f);
        let (instance, register) = f
            .register
            .split_once('.')
            .ok_or_else(|| LedgerError::Unclassified { id: id.clone() })?;
        let e = classify(table, &f.family, register, &f.field, f.access, &id)?;
        let address = base(&facts, instance).map(|b| b + f.offset);
        out.push(LedgerRow {
            id,
            family: f.family.clone(),
            register: f.register.clone(),
            field: f.field.clone(),
            pos: f.pos,
            width: f.width,
            access: access_name(f.access),
            value: f.value,
            class: e.class,
            judge: e.judge.clone(),
            note: e.note.clone(),
            acknowledged: None,
            reason: None,
            address,
        });
    }
    Ok(out)
}

/// The system control block's base and `CPACR`'s offset in it: the address
/// the generated `Reset` writes, `0xE000ED88` (ST's device header does not
/// define the core's blocks; CMSIS's `core_cm7.h` is not vendored).
const SCB_BASE: u32 = 0xE000_ED00;
const CPACR_OFFSET: u32 = 0x88;

/// The bus address of `instance`'s register block: the flash controller's is
/// `FLASH_R_BASE`, not the memory at `FLASH_BASE` (svd-hal board.rs).
pub fn base(facts: &cmsis::RegisterFacts, instance: &str) -> Option<u32> {
    if instance == "SCB" {
        return Some(SCB_BASE);
    }
    let name = if instance == "FLASH" {
        "FLASH_R"
    } else {
        instance
    };
    facts.base(name).ok()
}

/// Counts and evidence over `rows`; refuses two rows with one id.
pub fn ledger_of(rows: Vec<LedgerRow>) -> Result<Ledger, LedgerError> {
    let mut seen = std::collections::BTreeSet::new();
    for r in &rows {
        if !seen.insert(r.id.as_str()) {
            return Err(LedgerError::Duplicate { id: r.id.clone() });
        }
    }
    let mut by_class: BTreeMap<&'static str, usize> =
        Class::ALL.iter().map(|c| (c.name(), 0)).collect();
    let mut by_family: BTreeMap<String, usize> = BTreeMap::new();
    for r in &rows {
        *by_class.entry(r.class.name()).or_default() += 1;
        *by_family.entry(r.family.clone()).or_default() += 1;
    }
    let unacknowledged = rows
        .iter()
        .filter(|r| r.class.unwitnessed().is_some() && r.acknowledged != Some(true))
        .count();
    Ok(Ledger {
        total: rows.len(),
        rows,
        counts: Counts {
            by_class,
            by_family,
            unacknowledged,
        },
        evidence: Class::ALL
            .iter()
            .map(|c| (c.name(), c.evidence()))
            .collect(),
    })
}

/// The witness ledger of the firmware `generate` writes for `topology`:
/// register fields only (the architect's ruling on Q-I), none acknowledged
/// yet ([`acknowledge`]).
pub fn build(topology: &SolvedTopology, table: &PinTable) -> Result<Ledger, LedgerError> {
    let fields =
        register_fields(topology, table).map_err(|e| LedgerError::Fields(e.to_string()))?;
    let mut rows = register_rows(&fields, &TABLE)?;
    motor_pupd(&mut rows, topology)?;
    gpio_rows(&mut rows, topology)?;
    ledger_of(rows)
}

/// What the twin cannot judge outside the register fields (the architect's
/// ruling on Q-I): each scripted device's start-up wait (`WAIT`,
/// `silicon-only`) and each register a part's model answers 0x00 with a
/// warning (`MODEL`, `ignored-by-model`). Never acknowledged, never blocking
/// a package; no `PIN_C` row (Q-I). `verify` adds [`off_domain_rows`], which
/// need the specification.
pub fn twin_limits(topology: &SolvedTopology) -> Result<Vec<LedgerRow>, LedgerError> {
    let mut rows = wait_rows(topology)?;
    rows.extend(model_rows(topology));
    rows.extend(identity_rows(topology)?);
    rows.extend(pin_rows(topology));
    Ok(rows)
}

/// Each path onto an MCU pin from off `mcu.supply` with no stated bound
/// (`AET-WO-1216b`, `1216` D2 as ruled): `OFFDOMAIN`, `silicon-only`, one row
/// per path in [`aethelgard_ir::off_domain::paths`]' order. `validate`'s step
/// 25 judges only a stated figure, so such a path is named here and never
/// passed: never acknowledged, never counted as judged, never blocking a
/// package. The IR walks the specification; this writes the rows
/// (`RUL-16`).
pub fn off_domain_rows(
    spec: &Specification,
    topology: &SolvedTopology,
) -> Result<Vec<LedgerRow>, LedgerError> {
    use aethelgard_ir::off_domain::{self, Bound, Lead};
    let fields = |e: aethelgard_ir::IrValidationError| LedgerError::Fields(e.to_string());
    let mut out = Vec::new();
    for p in off_domain::paths(spec).map_err(fields)? {
        let Bound::Unbounded(why) = &p.bound else {
            continue;
        };
        // The declared pin, else the one `solve` placed.
        let pin = p.pin.clone().or_else(|| {
            topology
                .assignments
                .get(&p.net)
                .map(|a| a.pin.clone())
                .or_else(|| topology.gpio.get(&p.net).map(|g| g.pin.clone()))
                .or_else(|| topology.adc_inputs.get(&p.net).map(|a| a.pin.clone()))
        });
        let (limit, cite) = off_domain::limit_at_zero(spec, pin.as_deref()).map_err(fields)?;
        let lead = match &p.lead {
            Lead::Leads(w) => format!(
                "its source can be up while `{}` is below 1 V ({w})",
                spec.mcu.supply
            ),
            Lead::After(w) => format!(
                "the drawn tree places its source after `{}` ({w})",
                spec.mcu.supply
            ),
        };
        out.push(LedgerRow {
            id: format!("OFFDOMAIN.{}", p.at),
            family: "OFFDOMAIN".into(),
            register: String::new(),
            field: p.net.clone(),
            pos: 0,
            width: 0,
            access: "none",
            value: None,
            class: Class::SiliconOnly,
            judge: format!(
                "not judged: no bound is stated for what {} drives onto `{}` ({why}), so validate's step 25 (DS12117 Rev 10 Table 10 at VDD = 0) cannot judge it; never a pass, the bench's (AET-WO-1216b, 1216 D2)",
                p.source, p.net
            ),
            note: format!(
                "{} on {}: at VDD = 0 the pin takes at most {limit} mV ({cite}); {lead}",
                p.class.name(),
                pin.as_deref().map_or("a pin the solver places".to_owned(), |x| format!("`{x}`")),
            ),
            acknowledged: None,
            reason: None,
            address: None,
        });
    }
    Ok(out)
}

/// The twin's limits on a pin device (`AET-WO-1211c`, the fidelity notes of
/// `1211` §4 as reasons): one row per input, per ADC input and per motor
/// output idling at a static level, naming what the twin cannot see of it.
/// None for a board with none.
fn pin_rows(topology: &SolvedTopology) -> Vec<LedgerRow> {
    use aethelgard_ir::pin_devices::Direction;
    let row = |family: &str, field: &str, judge: String, note: String| LedgerRow {
        id: format!("{family}.{field}"),
        family: family.into(),
        register: String::new(),
        field: field.to_owned(),
        pos: 0,
        width: 0,
        access: "none",
        value: None,
        class: Class::SiliconOnly,
        judge,
        note,
        acknowledged: None,
        reason: None,
        address: None,
    };
    let mut out = Vec::new();
    for (net, g) in topology
        .gpio
        .iter()
        .filter(|(_, g)| g.direction == Direction::Input)
    {
        out.push(row(
            "PIN",
            net,
            "none: the twin drives the input at the level its declared pull holds when the device asserts nothing, and reads it back through IDR; the pull is never witnessed (AET-WO-1211 §4 G2: an undriven input reads 0 whatever PUPDR holds) and the device is not modelled".to_owned(),
            format!(
                "pin device input on {}: no generated step reads an input, so the read shows that the level reached the pin, never that the firmware reacted (AET-WO-1211c M4, M4g)",
                g.pin
            ),
        ));
    }
    for (net, a) in topology.adc_inputs.iter().filter(|(_, a)| a.bits.is_some()) {
        out.push(row(
            "ADC",
            net,
            "none: the twin sets the channel's voltage and judges the code DR holds after the firmware's read; the transfer, the source impedance against the sampling time, the regulator's and calibration's timing and ADC2 are never witnessed (AET-WO-1211 §4 A0, A1, A6), and are the rules' and the bench's".to_owned(),
            format!("{} {} on {}", a.peripheral, a.channel, a.pin),
        ));
    }
    for (label, m, _) in topology.motor_outputs_in_order() {
        let Some(aethelgard_ir::motor::Idle::Level(level)) = m.pwm.as_ref().map(|p| p.idle) else {
            continue;
        };
        out.push(row(
            "IDLE",
            label,
            "none: Renode shows no output level before CEN and holds an idle high low until the first update event (AET-WO-1211 §4 O1-O2, H1-H2), so the static level is judged from one period after CEN (Q10, ruled) and the window before it is the bench's".to_owned(),
            format!(
                "motor output idling {}: on silicon OCxREF follows CCR from the update event the bring-up's EGR.UG raises, before CEN (RM0433 Rev 9 p. 1558)",
                match level {
                    aethelgard_ir::motor::Level::Low => "low",
                    aethelgard_ir::motor::Level::High => "high",
                }
            ),
        ));
    }
    out
}

/// Each identity read the firmware makes of a device the twin has no model
/// for (`AET-WO-4241`): `IDENTITY`, `silicon-only`. The firmware reads it
/// because the specification declares the device; no model answers it, so
/// every boot names it `identity_not_witnessable`, neither a pass nor a
/// failure, and only the bench reads the part's value. The device is
/// unmodelled exactly when the judge says so ([`aethelgard_twin::model::kind`]),
/// from the parts table, never from the firmware (`INV-07`).
fn identity_rows(topology: &SolvedTopology) -> Result<Vec<LedgerRow>, LedgerError> {
    let parts = aethelgard_ir::parts::table().map_err(|e| LedgerError::Fields(e.to_string()))?;
    let devices = topology
        .i2c_devices_in_order()
        .into_iter()
        .map(|(r, d)| {
            (
                r,
                &d.part,
                format!("{} at I2C address {:#04x}", d.peripheral, d.address),
            )
        })
        .chain(
            topology
                .spi_devices_in_order()
                .into_iter()
                .map(|(r, d)| (r, &d.part, format!("on {}", d.peripheral))),
        );
    let mut out = Vec::new();
    for (reference, part, wire) in devices {
        let unmodelled = aethelgard_twin::model::kind(part)
            .map_err(|e| LedgerError::Fields(e.to_string()))?
            .is_none();
        let Some(id) = parts.get(part).filter(|_| unmodelled).map(|p| &p.identity) else {
            continue;
        };
        let wrote: Vec<String> = id.write.iter().map(|b| format!("{b:#04x}")).collect();
        out.push(LedgerRow {
            id: format!("IDENTITY.{reference}"),
            family: "IDENTITY".into(),
            register: String::new(),
            field: reference.to_owned(),
            pos: 0,
            width: id.width,
            access: "none",
            value: Some(id.value),
            class: Class::SiliconOnly,
            judge: format!(
                "not witnessable in the twin (AET-WO-4241): Renode {} has no {part} model, so no device answers the read; every boot names it identity_not_witnessable, never a pass and never a failure",
                aethelgard_twin::platform::RENODE_VERSION
            ),
            note: format!(
                "{reference} ({part}) {wire}: the firmware writes {} and reads {} byte(s), which the part table says hold {:#x} under mask {:#x}; only the bench reads it. The read comes after every modelled step, so no modelled record's place moves; in the twin it waits out the firmware's bounded wait, which silicon does not, so the boot word and every later instant are later in the twin (each boot's verdict measures it: boot.not_witnessable)",
                wrote.join(" "),
                id.width,
                id.value,
                id.mask
            ),
            acknowledged: None,
            reason: None,
            address: None,
        });
    }
    Ok(out)
}

/// `AET-WO-4300j` D6: each motor-output pin's `PUPDR` field is the
/// independent rule's ([`silicon::implied_pupd`], by the declared fitment:
/// `fitted`, `00`, no internal pull, since the pull-down is the declared
/// external resistor, `AET-WO-4300i` D0; `open`, `10`, the firmware's
/// pull-down, the link `DNP`), not the table's same-source; any other value
/// is refused (`LedgerRuleDisagrees`). The pin is the assignment of the
/// output's net (`RUL-16`), never a role the table cannot see.
pub fn motor_pupd(rows: &mut [LedgerRow], topology: &SolvedTopology) -> Result<(), LedgerError> {
    for (net, m) in &topology.motor_outputs {
        let rule = silicon::implied_pupd(topology, net);
        let pin = topology
            .assignments
            .get(net)
            .map(|a| a.pin.as_str())
            .ok_or_else(|| LedgerError::Fields(format!("motor output `{net}` has no pin")))?;
        let (port, index) = port_index(pin)
            .ok_or_else(|| LedgerError::Fields(format!("motor output `{net}`'s pin `{pin}`")))?;
        let (register, field) = (format!("GPIO{port}.PUPDR"), format!("PUPD{index}"));
        let row = rows
            .iter_mut()
            .find(|r| r.access == "written" && r.register == register && r.field == field)
            .ok_or_else(|| LedgerError::Unclassified {
                id: format!("{register}.{field}"),
            })?;
        if row.value != Some(rule) {
            return Err(LedgerError::RuleDisagrees {
                id: row.id.clone(),
                value: row.value,
                rule,
                name: "implied_pupd",
            });
        }
        row.class = Class::IndependentRule;
        row.judge = MOTOR_PUPD_RULE.to_owned();
        let pull = match m.pull.fitment {
            PullFitment::Fitted => format!(
                "fitted: no internal pull, `00`, from the first GPIO init, its pull-down the declared external resistor {} through link {} (motor_outputs[].pull, AET-WO-4300i D0) from power-up",
                m.pull.resistor, m.pull.link
            ),
            PullFitment::Open => format!(
                "open: the firmware's internal pull-down, `10`, from the first GPIO init, link {} DNP, so the declared resistor {} holds nothing (AET-WO-4300j D6)",
                m.pull.link, m.pull.resistor
            ),
        };
        row.note = format!(
            "motor output `{net}` on {pin}, pull {pull}; the table's class for any other pin's field is same-source (no pull is modelled)"
        );
    }
    Ok(())
}

/// `pin` (`PA11`) as its port letter and index.
fn port_index(pin: &str) -> Option<(&str, &str)> {
    pin.strip_prefix('P')
        .and_then(|p| p.split_at_checked(1))
        .filter(|(port, n)| {
            port.bytes().all(|b| b.is_ascii_uppercase())
                && !n.is_empty()
                && n.bytes().all(|b| b.is_ascii_digit())
        })
}

/// `AET-WO-1211b` (`1211` §2.7 (b)): a pin device's GPIO input's `PUPDR`
/// field is independent-rule, its declared pull ([`silicon::implied_pupd`]),
/// or the ledger refuses (`LedgerRuleDisagrees`); and a pin device's GPIO
/// output's `BSRR` rows name its declared initial level, which the bring-up
/// writes before `MODER` (the table's `observed` text names a chip select's).
/// A chip select's rows are unchanged.
pub fn gpio_rows(rows: &mut [LedgerRow], topology: &SolvedTopology) -> Result<(), LedgerError> {
    use aethelgard_ir::pin_devices::Direction;
    let selects: std::collections::BTreeSet<&str> = topology
        .spi_devices
        .values()
        .map(|d| d.cs.as_str())
        .collect();
    for (net, g) in &topology.gpio {
        let pin = g.pin.as_str();
        let (port, index) = port_index(pin)
            .ok_or_else(|| LedgerError::Fields(format!("gpio `{net}`'s pin `{pin}`")))?;
        match g.direction {
            Direction::Input => {
                let (register, field) = (format!("GPIO{port}.PUPDR"), format!("PUPD{index}"));
                let rule = silicon::implied_pupd(topology, net);
                let row = rows
                    .iter_mut()
                    .find(|r| r.access == "written" && r.register == register && r.field == field)
                    .ok_or_else(|| LedgerError::Unclassified {
                        id: format!("{register}.{field}"),
                    })?;
                if row.value != Some(rule) {
                    return Err(LedgerError::RuleDisagrees {
                        id: row.id.clone(),
                        value: row.value,
                        rule,
                        name: "implied_pupd",
                    });
                }
                row.class = Class::IndependentRule;
                row.judge = INPUT_PUPD_RULE.to_owned();
                row.note = format!(
                    "pin device input `{net}` on {pin}: its declared MCU pull, written whole per port by `split` (AET-WO-1211b); the model stores the field and reacts to no pull (1211 §4 G2), so the rule alone judges it"
                );
            }
            Direction::Output if !selects.contains(net.as_str()) => {
                let level = match g.initial {
                    Some(aethelgard_ir::motor::Level::Low) => "low",
                    _ => "high",
                };
                let register = format!("GPIO{port}.BSRR");
                for field in [format!("BS{index}"), format!("BR{index}")] {
                    if let Some(row) = rows.iter_mut().find(|r| {
                        r.access == "written" && r.register == register && r.field == field
                    }) {
                        // The GPIO witness (`AET-WO-1211c`): the write and
                        // its order, never the pad (`1211` §4 G1).
                        row.class = Class::Observed;
                        row.judge = "the GPIO witness (AET-WO-1211c): the first BSRR word touching the pin carries the declared level's bit alone, before MODER makes the pin an output; never a pad level (AET-WO-1211 §4 G1), which only the bench reads".to_owned();
                        row.note = format!(
                            "pin device output `{net}` on {pin}: its declared initial level `{level}`, written before MODER makes it an output (AET-WO-1211b; RM0433 Rev 9 p. 534)"
                        );
                    }
                }
            }
            Direction::Output => {}
        }
    }
    Ok(())
}

// ------------------------------------------------------------ acknowledgement

/// Marks each row of an unwitnessed class acknowledged or not by `spec`
/// (`AET-WO-4230` R1): acknowledged exactly when the entry for its register
/// and class names its field, with that entry's reason. A field the
/// generator newly writes in an acknowledged register is therefore not
/// acknowledged. Nothing is dropped. Returns the ids of the rows left
/// unacknowledged, in the ledger's order.
pub fn acknowledge(ledger: &mut Ledger, spec: &Specification) -> Vec<String> {
    let mut missing = Vec::new();
    for r in &mut ledger.rows {
        let Some(class) = r.class.unwitnessed() else {
            continue;
        };
        let entry = spec
            .unwitnessed_acknowledgement(&r.register, class)
            .filter(|a| a.fields.contains(&r.field));
        r.acknowledged = Some(entry.is_some());
        r.reason = entry.map(|a| a.reason.clone());
        if entry.is_none() {
            missing.push(r.id.clone());
        }
    }
    ledger.counts.unacknowledged = missing.len();
    missing
}

/// The entries `acknowledge_unwitnessed` lacks, from a ledger [`acknowledge`]
/// has marked (`AET-WO-2307`): one per register and class with a row left
/// unacknowledged, sorted by register, then class. Its fields are those rows'
/// fields, sorted, each once. Where `spec` already has the entry for that
/// register and class, its fields are added: a reason written for some
/// fields cannot vouch for fields it never saw (the architect's ruling on F1).
/// Every reason is empty, which `validate` refuses (`InvalidSource`), so a
/// pasted entry cannot pass before a person writes it.
/// Every field is a ledger row of its register and class once [`stale`] has
/// found nothing in `spec`.
pub fn missing_entries(ledger: &Ledger, spec: &Specification) -> Vec<UnwitnessedAcknowledgement> {
    let mut missing: BTreeMap<(&str, UnwitnessedClass), BTreeSet<&str>> = BTreeMap::new();
    for r in &ledger.rows {
        if r.acknowledged == Some(false)
            && let Some(class) = r.class.unwitnessed()
        {
            missing
                .entry((&r.register, class))
                .or_default()
                .insert(&r.field);
        }
    }
    missing
        .into_iter()
        .map(|((register, class), mut fields)| {
            let held = spec.unwitnessed_acknowledgement(register, class);
            fields.extend(
                held.iter()
                    .flat_map(|a| a.fields.iter().map(String::as_str)),
            );
            UnwitnessedAcknowledgement {
                register: register.to_owned(),
                class: class.name().to_owned(),
                fields: fields.into_iter().map(str::to_owned).collect(),
                reason: String::new(),
            }
        })
        .collect()
}

/// An acknowledgement that names what the ledger lacks.
///
/// `AET-WO-1610` (5), D7 as ruled: the message is built from the ledger's
/// parsed values and indices, never from text the specification supplies,
/// so a planted field string cannot reach it. The stale fields are named by
/// their index in the entry's `fields`; the message ends with the ledger's
/// own fields for that register and class, quoted from its rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stale {
    /// Its index in `acknowledge_unwitnessed`.
    pub index: usize,
    /// The entry's register, shape-checked by `validate` (the refusal's
    /// `id`); never in the message.
    pub register: String,
    pub class: &'static str,
    /// The index in the entry's `fields` of each field the ledger has no
    /// row of for that register and class: all of them when the ledger
    /// lacks the register.
    pub at: Vec<usize>,
    /// The ledger's rows for that register and class, `(register, field)`
    /// as the ledger holds them, in its order; empty when it has none.
    pub held: Vec<(String, String)>,
}

impl Stale {
    pub const KIND: &'static str = "UnwitnessedAcknowledgementStale";

    /// The entry's JSON path.
    pub fn path(&self) -> String {
        format!("acknowledge_unwitnessed[{}].fields", self.index)
    }

    pub fn message(&self) -> String {
        let at: Vec<String> = self.at.iter().map(|i| format!("`fields[{i}]`")).collect();
        let held = match self.held.first() {
            None => format!(
                "the ledger has no field of this register as `{}`",
                self.class
            ),
            Some((register, _)) => format!(
                "the ledger's fields of `{register}` as `{}`: {}",
                self.class,
                self.held
                    .iter()
                    .map(|(_, f)| format!("`{f}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        };
        format!(
            "`{}` names {} that the witness ledger of this specification's firmware has no row of for this entry's register as `{}`: an acknowledgement names exactly the ledger's fields (AET-WO-4230 R1); {held}",
            self.path(),
            at.join(", "),
            self.class,
        )
    }
}

/// The first entry of `spec.acknowledge_unwitnessed` naming a field the
/// ledger has no row of for its register and class (a register the ledger
/// lacks included), in document order (`AET-WO-4230` R1).
pub fn stale(ledger: &Ledger, spec: &Specification) -> Option<Stale> {
    spec.acknowledge_unwitnessed
        .iter()
        .enumerate()
        .find_map(|(index, a)| {
            let class = a.class_kind()?;
            let held: Vec<(String, String)> = ledger
                .rows
                .iter()
                .filter(|r| r.register == a.register && r.class.unwitnessed() == Some(class))
                .map(|r| (r.register.clone(), r.field.clone()))
                .collect();
            let at: Vec<usize> = a
                .fields
                .iter()
                .enumerate()
                .filter(|(_, f)| !held.iter().any(|(_, h)| h == *f))
                .map(|(i, _)| i)
                .collect();
            (!at.is_empty()).then(|| Stale {
                index,
                register: a.register.clone(),
                class: class.name(),
                at,
                held,
            })
        })
}

/// One serial port whose peer deviation is declared, not cited
/// (`AET-WO-4230` R2, the architect's ruling on Q-A): the verdict names
/// each with its figure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeclaredPeer {
    pub port: String,
    pub peer_deviation_ppm: u32,
}

/// Every port of `spec` whose `peer_deviation_source` is `declared`, in the
/// specification's order.
pub fn declared_peers(spec: &Specification) -> Vec<DeclaredPeer> {
    spec.serial_ports
        .iter()
        .filter(|p| p.peer_deviation_source == PeerDeviationSource::Declared)
        .map(|p| DeclaredPeer {
            port: p.label.clone(),
            peer_deviation_ppm: p.peer_deviation_ppm,
        })
        .collect()
}

// ------------------------------------------------------------ silicon findings

/// Every SPI and I2C controller's independent rule and every USART's
/// `BRR` rule, as the verdict carries them (`AET-WO-4230` §1.7, R3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Silicon {
    pub spi: Vec<SpiFinding>,
    pub i2c: Vec<I2cFinding>,
    pub usart: Vec<UsartFinding>,
    /// `aethelgard_ir::kernel_clock::check`'s refusals (`AET-WO-4240e`):
    /// each enabled peripheral with no running kernel clock at its start.
    pub kernel_clock: Vec<aethelgard_ir::kernel_clock::KernelClockRefusal>,
    pub holds: bool,
}

/// [`silicon::check_brr`] for one serial port's USART.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UsartFinding {
    pub port: String,
    pub peripheral: String,
    #[serde(flatten)]
    pub brr: BrrFinding,
}

pub fn silicon(topology: &SolvedTopology) -> Silicon {
    let spi: Vec<SpiFinding> = topology
        .spi_controllers
        .iter()
        .map(|(p, c)| silicon::check_spi(p, c, &topology.clock))
        .collect();
    let i2c: Vec<I2cFinding> = topology
        .i2c_timings
        .iter()
        .map(|(p, t)| silicon::check_i2c_on(silicon::source_budget(&topology.clock), p, t))
        .collect();
    let usart: Vec<UsartFinding> = topology
        .serial_ports
        .iter()
        .map(|(port, p)| UsartFinding {
            port: port.clone(),
            peripheral: p.peripheral.clone(),
            brr: silicon::check_brr(
                &p.peripheral,
                &topology.clock,
                p.kernel_hz,
                p.framing.baud,
                p.brr,
            ),
        })
        .collect();
    let kernel_clock = aethelgard_ir::kernel_clock::check(topology);
    let holds = spi.iter().all(|f| f.holds)
        && i2c.iter().all(|f| f.holds)
        && usart.iter().all(|f| f.brr.holds)
        && kernel_clock.is_empty();
    Silicon {
        spi,
        i2c,
        usart,
        kernel_clock,
        holds,
    }
}

/// One message per controller whose rule does not hold, naming it; empty
/// exactly when `s.holds`.
pub fn silicon_failures(s: &Silicon) -> Vec<String> {
    let flags = |pairs: &[(&str, bool)]| -> String {
        pairs
            .iter()
            .filter(|(_, ok)| !ok)
            .map(|(n, _)| *n)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut out: Vec<String> = s
        .spi
        .iter()
        .filter(|f| !f.holds)
        .map(|f| {
            format!(
                "{}: aethelgard_ir::silicon::check_spi does not hold ({} false; kernel {} Hz, MBR {}, declared {} Hz)",
                f.peripheral,
                flags(&[
                    ("kernel_ok", f.kernel_ok),
                    ("mbr_ok", f.mbr_ok),
                    ("achieved_ok", f.achieved_ok)
                ]),
                f.kernel_hz,
                f.mbr,
                f.declared_hz
            )
        })
        .collect();
    out.extend(s.i2c.iter().filter(|f| !f.holds).map(|f| {
        let words: Vec<String> = f
            .timingr
            .iter()
            .filter(|w| !w.holds)
            .map(|w| format!("{} TIMINGR {:#010x}", w.mode, w.timingr))
            .collect();
        format!(
            "{}: aethelgard_ir::silicon::check_i2c does not hold ({}{}{})",
            f.peripheral,
            flags(&[
                ("kernel_ok", f.kernel_ok),
                ("cr1_ok", f.cr1_ok),
                ("modes_ok", f.modes_ok)
            ]),
            if words.is_empty() { "" } else { "; " },
            words.join(", ")
        )
    }));
    out.extend(s.usart.iter().filter(|f| !f.brr.holds).map(|f| {
        format!(
            "{} ({}): aethelgard_ir::silicon::check_brr does not hold (BRR {} at {} baud on a {} Hz kernel: kernel_ok {} (the topology's {} Hz, the rule's {} Hz), nearest {}, in range {})",
            f.peripheral,
            f.port,
            f.brr.brr,
            f.brr.baud,
            f.brr.kernel_hz,
            f.brr.kernel_ok,
            f.brr.topology_kernel_hz,
            f.brr.kernel_hz,
            f.brr.nearest,
            f.brr.in_range
        )
    }));
    out.extend(s.kernel_clock.iter().map(|r| {
        format!(
            "aethelgard_ir::kernel_clock::check refuses ({}): {r}",
            r.kind()
        )
    }));
    out
}

// ------------------------------------------------------------ the bench sheet

/// Registers the bench cannot read back: each field is write-only (`w`).
/// `GPIOx_BSRR` (RM0433 Rev 9 §11.4.7) and `I2C_ICR` (§47.9.8, p. 2015).
/// `SPI_IFCR` and `TIMx_EGR` are written to clear or to trigger an event, and
/// the bench sheet leaves them out as well: what they did is read in the
/// status register, not in them.
const WRITE_ONLY: [&str; 4] = ["BSRR", "ICR", "IFCR", "EGR"];

/// Whether a row belongs on the bench sheet: neither `independent-rule` nor
/// `observed`, a register row with a known value, in a register the bench
/// can read. The bench reads after the boot, so a reset row of a field the
/// firmware then writes is left out (its written row stands for it).
pub fn on_the_bench(ledger: &Ledger, r: &LedgerRow) -> bool {
    // A read-only field written inside a whole word (`AET-WO-4240e`): its
    // written value is not what reads back, so that row predicts nothing,
    // and the field's reset row, if any, keeps the bench's prediction.
    let read_only = |w: &LedgerRow| {
        w.access == "written"
            && w.register.split_once('.').is_some_and(|(_, reg)| {
                classify(
                    &TABLE,
                    &w.family,
                    reg,
                    &w.field,
                    FieldAccess::Written,
                    &w.id,
                )
                .is_ok_and(|e| e.read_only)
            })
    };
    let rewritten = r.access == "reset"
        && ledger.rows.iter().any(|w| {
            w.access == "written" && w.register == r.register && w.field == r.field && !read_only(w)
        });
    !rewritten
        && !read_only(r)
        && !r.class.judged()
        && r.address.is_some()
        && r.value.is_some()
        && !r
            .register
            .split_once('.')
            .is_some_and(|(_, reg)| WRITE_ONLY.contains(&reg))
}

/// The bench sheet's register rows (WO §1.7), as markdown in the shape of
/// `AET-WO-3302.bench.md` B7/B8: register and field, address, mask, expected
/// value, the command that reads it, why the twin cannot tell, and the
/// columns the bench fills in.
pub fn bench_rows(ledger: &Ledger) -> String {
    let mut out = String::from(
        "| Register (`FIELD`) | Address | Mask | Expected | Read | Why the twin cannot tell | Bench (raw) | Bench & mask | Agree? |\n|---|---|---|---|---|---|---|---|---|\n",
    );
    for r in ledger.rows.iter().filter(|r| on_the_bench(ledger, r)) {
        let (Some(address), Some(value)) = (r.address, r.value) else {
            continue;
        };
        let mask = if r.width >= 32 {
            u32::MAX
        } else {
            ((1u32 << r.width) - 1) << r.pos
        };
        let why = match r.class {
            Class::IgnoredByModel => "the model stores or acts on none of it",
            Class::SiliconOnly => "no model: the twin presents the declared value",
            _ => "no independent rule judges it, and the model does not react",
        };
        let _ = writeln!(
            out,
            "| {} (`{}`) | `{address:#010x}` | `{mask:#010x}` | `{:#010x}` | `probe-rs read --chip STM32H753ZITx b32 {address:#010x} 1` | {why} | | | |",
            r.register,
            r.field,
            value << r.pos
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_matches_a_digit_run_and_nothing_else() {
        assert!(matches("OT#", "OT0"));
        assert!(matches("OT#", "OT15"));
        assert!(!matches("OT#", "OT"));
        assert!(!matches("OT#", "OTX"));
        assert!(matches("OC#M[#:#]", "OC1M[2:0]"));
        assert!(!matches("OC#M[#:#]", "OC1M[3]"));
        assert!(matches("CRC#_#", "CRC33_17"));
        assert!(!matches("SPI#SEL", "SPI123SELX"));
    }

    #[test]
    fn every_entry_is_cited_and_no_two_entries_overlap() {
        for e in TABLE.iter() {
            assert!(cited(e), "{} {} {}", e.family, e.register, e.field);
        }
        // An entry's own pattern, its `#` replaced by a digit, matches only it.
        for (i, a) in TABLE.iter().enumerate() {
            let reg = a.register.replace('#', "1");
            let field = a.field.replace('#', "1");
            let hits: Vec<usize> = TABLE
                .iter()
                .enumerate()
                .filter(|(_, b)| {
                    b.family == a.family
                        && b.access == a.access
                        && matches(b.register, &reg)
                        && matches(&b.field, &field)
                })
                .map(|(j, _)| j)
                .collect();
            assert_eq!(hits, vec![i], "{} {} {}", a.family, a.register, a.field);
        }
    }

    #[test]
    fn observed_or_ignored_without_a_citation_is_refused() {
        for class in [Class::Observed, Class::IgnoredByModel] {
            let bare = e(
                "SPI",
                "CR1",
                "SPE",
                FieldAccess::Written,
                class,
                "a judge",
                "",
                "",
            );
            assert!(!cited(&bare), "{class:?}");
            let line = e(
                "SPI",
                "CR1",
                "SPE",
                FieldAccess::Written,
                class,
                "j",
                "STM32H7_SPI.cs L92",
                "",
            );
            assert!(cited(&line));
            let fb = e(
                "SPI",
                "CR1",
                "SPE",
                FieldAccess::Written,
                class,
                "j",
                "AET-WO-4300b FEEDBACK §10",
                "",
            );
            assert!(cited(&fb));
            let no_line = e(
                "SPI",
                "CR1",
                "SPE",
                FieldAccess::Written,
                class,
                "j",
                "STM32H7_SPI.cs L",
                "",
            );
            assert!(!cited(&no_line));
            let table = [bare];
            assert_eq!(
                classify(&table, "SPI", "CR1", "SPE", FieldAccess::Written, "x").unwrap_err(),
                LedgerError::Uncited { id: "x".into() }
            );
        }
        let no_judge = e(
            "SPI",
            "CR1",
            "SPE",
            FieldAccess::Written,
            Class::SameSource,
            " ",
            "",
            "",
        );
        assert!(!cited(&no_judge));
    }

    #[test]
    fn a_field_the_table_does_not_know_is_refused_by_name() {
        let err = classify(
            &TABLE,
            "SPI",
            "CFG1",
            "BPASS",
            FieldAccess::Written,
            "SPI1.CFG1.BPASS",
        )
        .unwrap_err();
        assert_eq!(
            err,
            LedgerError::Unclassified {
                id: "SPI1.CFG1.BPASS".into()
            }
        );
        assert_eq!(err.kind(), "LedgerFieldUnclassified");
        // The access is part of the key: a written select is the rule's, the
        // same field at reset a tag.
        assert_eq!(
            classify(
                &TABLE,
                "RCC",
                "D2CCIP1R",
                "SPI123SEL",
                FieldAccess::Written,
                "a"
            )
            .unwrap()
            .class,
            Class::IndependentRule
        );
        assert_eq!(
            classify(
                &TABLE,
                "RCC",
                "D2CCIP1R",
                "SPI123SEL",
                FieldAccess::Reset,
                "a"
            )
            .unwrap()
            .class,
            Class::IgnoredByModel
        );
        // A gate no generator emits (MDMA) is unknown.
        assert!(
            classify(
                &TABLE,
                "RCC",
                "AHB3ENR",
                "MDMAEN",
                FieldAccess::Written,
                "m"
            )
            .is_err()
        );
    }

    /// `AET-WO-4240v` §1.7: the PWR rows the bring-up writes are the IR
    /// rule's; the bits it polls, and the flash wait states at reset it
    /// depends on, only the bench measures.
    #[test]
    fn the_pwr_and_flash_latency_rows_are_classed() {
        use FieldAccess::{Reset as R, Written as W};
        for (register, field, access, class) in [
            ("CR3", "SCUEN", W, Class::IndependentRule),
            ("CR3", "LDOEN", W, Class::IndependentRule),
            ("CR3", "BYPASS", W, Class::IndependentRule),
            ("D3CR", "VOS", W, Class::IndependentRule),
            ("D3CR", "VOSRDY", W, Class::IndependentRule),
            ("CSR1", "ACTVOSRDY", R, Class::SiliconOnly),
            ("D3CR", "VOSRDY", R, Class::SiliconOnly),
        ] {
            let e = classify(&TABLE, "PWR", register, field, access, field).unwrap();
            assert_eq!(e.class, class, "PWR.{register}.{field}");
        }
        for field in ["LATENCY", "WRHIGHFREQ"] {
            let e = classify(&TABLE, "FLASH", "ACR", field, R, field).unwrap();
            assert_eq!(e.class, Class::SiliconOnly, "{field}");
        }
        // Nothing else of the PWR is classified: no other field is written.
        assert!(classify(&TABLE, "PWR", "CR3", "USB33DEN", W, "u").is_err());
        assert!(classify(&TABLE, "PWR", "CSR1", "ACTVOS", R, "a").is_err());
    }

    /// `AET-WO-4240b` §1.5: a row for each field the HSE bring-up writes or
    /// polls, by the header's field names; nothing else of `RCC_CR` is.
    #[test]
    fn the_hse_bring_up_rows_are_classed() {
        use FieldAccess::{Reset as R, Written as W};
        for (family, register, field, access, class) in [
            ("RCC", "CR", "HSEON", W, Class::Observed),
            ("RCC", "CR", "HSEBYP", W, Class::IgnoredByModel),
            ("RCC", "CR", "CSSHSEON", W, Class::SiliconOnly),
            ("RCC", "CR", "PLL1ON", W, Class::Observed),
            ("RCC", "CR", "HSERDY", R, Class::SiliconOnly),
            ("RCC", "CR", "PLL1RDY", R, Class::SiliconOnly),
            ("RCC", "PLLCKSELR", "PLLSRC", W, Class::IndependentRule),
            ("RCC", "PLLCKSELR", "DIVM1", W, Class::IndependentRule),
            ("RCC", "PLLCFGR", "PLL1RGE", W, Class::IndependentRule),
            ("RCC", "PLLCFGR", "PLL1VCOSEL", W, Class::IndependentRule),
            ("RCC", "PLLCFGR", "PLL1FRACEN", W, Class::IndependentRule),
            ("RCC", "PLLCFGR", "DIVP1EN", W, Class::IndependentRule),
            ("RCC", "PLLCFGR", "DIVQ1EN", W, Class::IndependentRule),
            ("RCC", "PLLCFGR", "DIVR1EN", W, Class::IndependentRule),
            ("RCC", "PLL1DIVR", "N1", W, Class::IndependentRule),
            ("RCC", "PLL1DIVR", "P1", W, Class::IndependentRule),
            ("RCC", "PLL1DIVR", "Q1", W, Class::IndependentRule),
            ("RCC", "PLL1DIVR", "R1", W, Class::IndependentRule),
            ("RCC", "CFGR", "SW", W, Class::Observed),
            ("RCC", "CFGR", "SWS", R, Class::Observed),
            ("FLASH", "ACR", "LATENCY", W, Class::IndependentRule),
            ("FLASH", "ACR", "WRHIGHFREQ", W, Class::IndependentRule),
        ] {
            let e = classify(&TABLE, family, register, field, access, field).unwrap();
            assert_eq!(e.class, class, "{family}.{register}.{field}");
        }
        // The other fields of each whole word: every one, by what judges it,
        // in `every_independent_rule_row_is_judged_by_an_ir_rule`.
        assert!(classify(&TABLE, "RCC", "CR", "HSEEXT", W, "h").is_err());
    }

    #[test]
    fn two_rows_with_one_id_are_refused() {
        let row = LedgerRow {
            id: "X.Y.Z".into(),
            family: "X".into(),
            register: "X.Y".into(),
            field: "Z".into(),
            pos: 0,
            width: 1,
            access: "written",
            value: Some(0),
            class: Class::SameSource,
            judge: ORACLE_ONLY.into(),
            note: String::new(),
            acknowledged: None,
            reason: None,
            address: None,
        };
        assert_eq!(
            ledger_of(vec![row.clone(), row]).unwrap_err(),
            LedgerError::Duplicate { id: "X.Y.Z".into() }
        );
    }

    /// `AET-WO-2308` (6), `AET-WO-4240d` F5: `independent-rule` is
    /// `RUL-20` (1), a rule in `aethelgard-ir`, so every such row's judge
    /// names one; the twin's clock rule, `aethelgard_twin`'s, makes no row
    /// `independent-rule`. The HSE bring-up's other whole-word fields are
    /// each `observed` with the Renode lines that store and act on it, or
    /// `ignored-by-model` with the line that drops it, and every one names
    /// the twin's clock rule; `PLLSRC`'s two bits are `judge_tree`'s.
    #[test]
    fn every_independent_rule_row_is_judged_by_an_ir_rule() {
        let named: Vec<String> = TABLE
            .iter()
            .filter(|e| e.class == Class::IndependentRule && !e.judge.contains("aethelgard_ir::"))
            .map(|e| format!("{}.{}.{}", e.family, e.register, e.field))
            .collect();
        assert_eq!(named, Vec::<String>::new());
        let row = |register: &str, field: &str| {
            classify(&TABLE, "RCC", register, field, FieldAccess::Written, field)
                .unwrap_or_else(|_| panic!("RCC.{register}.{field}"))
        };
        let observed = [
            ("CR", "HSION"),
            ("CR", "HSIDIV"),
            ("CR", "CSION"),
            ("CR", "HSI48ON"),
            ("CR", "PLL2ON"),
            ("CR", "PLL3ON"),
            ("CFGR", "TIMPRE"),
        ];
        let ignored = [
            ("CR", "HSIKERON"),
            ("CR", "HSIRDY"),
            ("CR", "HSIDIVF"),
            ("CR", "CSIRDY"),
            ("CR", "CSIKERON"),
            ("CR", "HSI48RDY"),
            ("CR", "D1CKRDY"),
            ("CR", "D2CKRDY"),
            ("CR", "HSERDY"),
            ("CR", "PLL1RDY"),
            ("CR", "PLL2RDY"),
            ("CR", "PLL3RDY"),
            ("CFGR", "SWS"),
            ("CFGR", "STOPWUCK"),
            ("CFGR", "STOPKERWUCK"),
            ("CFGR", "RTCPRE"),
            ("CFGR", "HRTIMSEL"),
            ("CFGR", "MCO1PRE"),
            ("CFGR", "MCO2PRE"),
            ("CFGR", "MCO1"),
            ("CFGR", "MCO2"),
        ];
        for (class, fields) in [
            (Class::Observed, &observed[..]),
            (Class::IgnoredByModel, &ignored[..]),
        ] {
            for &(register, field) in fields {
                let e = row(register, field);
                assert_eq!(e.access, FieldAccess::Written, "RCC.{register}.{field}");
                assert_eq!(e.class, class, "RCC.{register}.{field}");
                assert!(
                    e.source.starts_with("STM32H7_RCC.cs L"),
                    "RCC.{register}.{field}: {}",
                    e.source
                );
                assert!(
                    e.note.contains("aethelgard_twin::hse::judge_clock")
                        && e.note.contains("not an aethelgard-ir one"),
                    "RCC.{register}.{field}: {}",
                    e.note
                );
            }
        }
        for field in ["PLLSRC_CSI", "PLLSRC_HSE"] {
            let e = row("PLLCKSELR", field);
            assert_eq!(e.class, Class::IndependentRule, "{field}");
            assert!(
                e.judge.starts_with("aethelgard_ir::clock::judge_tree"),
                "{field}: {}",
                e.judge
            );
        }
    }
}
