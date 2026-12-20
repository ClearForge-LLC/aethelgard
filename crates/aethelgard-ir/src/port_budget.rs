//! `power.port_budgets` (`AET-WO-4423` B, A9, ruled 2026-12-20): ports that
//! share one domain's current, each capped per port, with a total and its
//! source.
//!
//! A port's draw is off the board, so no load row can name where it is
//! drawn. The block states it: each named connector draws at most
//! `port_milliamps` from `domain`, and together at most `milliamps`. Step 16d
//! judges the statement against what holds it. Each port's cap is carried by
//! its contacts on the domain and on a ground, each at most its row's rated
//! current (the connector row's `contact`; a mounting pad is no signal pin,
//! so it carries none). The total is part of the domain's load, which the
//! regulator is judged at.
//!
//! Optional: absent or empty declares none, judges nothing and relaxes
//! nothing (`RUL-14` as amended 2026-11-17).

use std::fmt;

use serde::de::value::MapAccessDeserializer;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::power::{Checked, Refusal, refuse};
use crate::{IrValidationError, Specification};

const CITE: &str = "AET-WO-4423 B (A9)";

/// Ports sharing one domain's current.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, remote = "Self")]
pub struct PortBudget {
    /// The regulated domain the ports draw from.
    pub domain: String,
    /// The connectors, by reference.
    pub connectors: Vec<String>,
    /// What each port draws at most, mA.
    pub port_milliamps: u32,
    /// What the ports draw together at most, mA.
    pub milliamps: u32,
    pub source: String,
}

crate::object_only!(PortBudget);

/// Step 16d of `validate`: each budget against the connectors and the tree,
/// each refusal by name.
pub(crate) fn check(
    spec: &Specification,
    checked: Option<&Checked>,
) -> Result<(), IrValidationError> {
    let (Some(power), Some(checked)) = (&spec.power, checked) else {
        return Ok(());
    };
    let split = crate::ground_split::net(spec);
    let ground = |net: &str| net == crate::GND || Some(net) == split;
    for (i, b) in power.port_budgets.iter().enumerate() {
        let path = |f: &str| format!("power.port_budgets[{i}].{f}");
        let no = |kind, id: &str, detail: String| Err(refuse(kind, id, detail, CITE));
        crate::board::source(&b.source, &path("source"))?;
        let earlier = &power.port_budgets[..i];
        if earlier.iter().any(|e| e.domain == b.domain) {
            // one budget per domain, so its total is the domain's whole
            return no(
                Refusal::PortBudgetDomain,
                &b.domain,
                format!("`{}` is named by two budgets", b.domain),
            );
        }
        let Some(load) = checked.domains.get(&b.domain).map(|d| d.load_milliamps) else {
            return no(
                Refusal::PortBudgetDomain,
                &b.domain,
                format!("`{}` is no regulated domain of the power tree", b.domain),
            );
        };
        if b.port_milliamps == 0 || b.milliamps == 0 {
            return no(
                Refusal::PowerValueInvalid,
                &b.domain,
                format!(
                    "{} and {} must each be above 0 mA",
                    path("port_milliamps"),
                    path("milliamps")
                ),
            );
        }
        if u64::from(b.milliamps) > load {
            return no(
                Refusal::PortBudgetOverLoad,
                &b.domain,
                format!(
                    "the ports draw up to {} mA from `{}`, more than its load of {load} mA, at which its regulator is judged",
                    b.milliamps, b.domain
                ),
            );
        }
        if b.connectors.is_empty() {
            return no(
                Refusal::PortBudgetConnector,
                &b.domain,
                format!("{} names no connector", path("connectors")),
            );
        }
        for (k, r) in b.connectors.iter().enumerate() {
            if b.connectors[..k].contains(r) || earlier.iter().any(|e| e.connectors.contains(r)) {
                return no(
                    Refusal::PortBudgetConnector,
                    r,
                    format!("{r} is named twice in `power.port_budgets`"),
                );
            }
            let Some(c) = spec.connectors.iter().find(|c| &c.reference == r) else {
                return no(
                    Refusal::PortBudgetConnector,
                    r,
                    format!("{r} is no declared connector"),
                );
            };
            let Some(rating) = crate::connectors::part(&c.part).and_then(|p| p.contact) else {
                return no(
                    Refusal::PortBudgetUnrated,
                    r,
                    format!("{r}'s part `{}` holds no contact rating", c.part),
                );
            };
            let count = |on: &dyn Fn(&str) -> bool| {
                c.pins
                    .iter()
                    .filter(|p| p.net.as_deref().is_some_and(on))
                    .count() as u64
            };
            for (side, n) in [
                (format!("on `{}`", b.domain), count(&|n| n == b.domain)),
                ("on a ground".to_owned(), count(&ground)),
            ] {
                let carried = n * u64::from(rating.milliamps);
                if u64::from(b.port_milliamps) > carried {
                    return no(
                        Refusal::PortBudgetOverContact,
                        r,
                        format!(
                            "{r} draws up to {} mA, and its {n} contact(s) {side} carry {carried} mA at {} mA each ({}, {}; a mounting pad carries none)",
                            b.port_milliamps,
                            rating.milliamps,
                            rating.cited.document,
                            rating.cited.section
                        ),
                    );
                }
            }
        }
    }
    Ok(())
}
