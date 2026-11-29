//! The design rules DRC judges by, and every rule-bearing file the gate
//! writes into its scratch copy (`RUL-03` as amended, `INV-07`). None of it
//! is read from the board under judgement.
//!
//! What the gate writes, and why each piece (`AET-WO-1300` S3, run
//! 42428065833, ruled D5 on PR #40):
//! - a `(setup …)` block with no clearance token, replacing the board's. A
//!   board's own `clearance_min` there sets the board minimum and beats the
//!   project's, so it must never survive;
//! - a `.kicad_pro` whose Default net class and board minimum carry the
//!   rules. With the gate's setup token-free, its `min_clearance` is the only
//!   board minimum;
//! - a `.kicad_dru` with the same minimums as custom rules, the only file
//!   that catches a looser net class or rule.
//!
//! The project shape is the one the spike measured KiCad 10.0.7 reading in
//! full (net class, `min_clearance` and `rule_severities`).

use crate::sexpr::mm;

/// The engine's floor: KiCad's default net-class clearance and track width,
/// 0.2 mm each (`aethelgard_ir::board::FLOOR_UM`). A specification declares
/// its own rules at or above it (`board.rules`, `AET-WO-4100`); `validate`
/// refuses one below it. Spacing between voltage domains is bounded by each
/// domain's spacing to ground, so one minimum covers isolation as well.
pub const FLOOR_NM: i64 = aethelgard_ir::board::FLOOR_UM as i64 * 1000;

/// Where a rule set came from, as the verdict reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Specification,
    KicadDefault,
}

impl Source {
    pub fn name(self) -> &'static str {
        match self {
            Source::Specification => "specification",
            Source::KicadDefault => "kicad-default",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rules {
    pub source: Source,
    /// Every copper-to-copper clearance, and the board minimum.
    pub clearance_nm: i64,
    /// The narrowest track; `None` where KiCad's default sets no minimum.
    pub min_track_width_nm: Option<i64>,
    /// Each declared class and pair's own rules (`AET-WO-1308`), none without
    /// a specification.
    pub classes: Vec<ClassRules>,
    /// Each declared thermal array's via (`AET-WO-1309`), none without a
    /// specification. A through-hole join is not a KiCad rule: KiCad's
    /// refill ignores a custom `zone_connection` (measured, FEEDBACK B2), so
    /// the pad carries it and `route::check` judges it.
    pub arrays: Vec<crate::stack::ThermalPad>,
    /// The Default net class's via, diameter and drill: the board's own
    /// (the engine's, or the ring rule's where the fabricator's tolerances
    /// are declared, `AET-WO-1314`).
    pub via_nm: (i64, i64),
}

/// One class's or pair's rules, by the board's net names: its tracks exactly
/// its width, and, where the class declares one, its vias exactly that via
/// with at least its ring. A track wider or narrower than its class, or a
/// via other than its class's, is a DRC finding (measured, `AET-WO-1308` P4:
/// KiCad 10.0.7 reports a rule keyed on the net name at both bounds).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassRules {
    /// `class_<name>` or `pair_<name>`.
    pub name: String,
    pub nets: Vec<String>,
    pub width_nm: i64,
    /// Diameter and drill.
    pub via_nm: Option<(i64, i64)>,
    /// The class's neck (`AET-WO-4415c`): its width and the parts at whose
    /// courtyard it applies; none for a pair.
    pub neck: Option<(i64, Vec<String>)>,
}

impl Rules {
    /// The rules a specification declares (`board.rules`), from its declared
    /// board ([`crate::stack::Stack::of`]): its clearance and track width,
    /// each at or above the floor once `validate` has passed.
    pub fn from_stack(stack: &crate::stack::Stack) -> Rules {
        let classes = stack
            .classes
            .iter()
            .map(|c| ClassRules {
                name: format!("class_{}", c.name),
                nets: c.nets.clone(),
                width_nm: c.rule.width_nm,
                via_nm: c.via_declared.then_some((c.rule.via_nm, c.rule.drill_nm)),
                neck: c.neck.as_ref().map(|n| (n.width_nm, n.parts.clone())),
            })
            .chain(stack.pairs.iter().map(|p| ClassRules {
                name: format!("pair_{}", p.name),
                nets: p.nets.to_vec(),
                width_nm: p.width_nm,
                via_nm: None,
                neck: None,
            }))
            .collect();
        Rules {
            source: Source::Specification,
            clearance_nm: stack.clearance_nm,
            min_track_width_nm: Some(stack.width_nm),
            classes,
            arrays: stack.thermal.clone(),
            via_nm: (stack.via_nm, stack.drill_nm),
        }
    }

    /// KiCad's own defaults, written by the gate rather than left to the
    /// board: a 0.2 mm Default net class and no track-width minimum.
    pub fn kicad_default() -> Rules {
        Rules {
            source: Source::KicadDefault,
            clearance_nm: FLOOR_NM,
            min_track_width_nm: None,
            classes: Vec::new(),
            arrays: Vec::new(),
            via_nm: (crate::route::VIA_NM, crate::route::DRILL_NM),
        }
    }

    /// The board minimum: the specification's clearance, or KiCad's `0` for
    /// its defaults, which set none.
    fn board_minimum_nm(&self) -> i64 {
        match self.source {
            Source::Specification => self.clearance_nm,
            Source::KicadDefault => 0,
        }
    }

    /// The `.kicad_pro` for a copy named `<stem>`: the board minimum and the
    /// Default net class for DRC, and ERC's library checks ignored. The
    /// scratch copy holds the schematic alone, its symbols embedded, so there
    /// is no library to compare against (ruled D3). The spike measured this
    /// shape: KiCad 10.0.7 read the net class, `min_clearance` and
    /// `rule_severities` from it (runs 42427541833 and 42428065833).
    pub fn project(&self, stem: &str) -> String {
        let clearance = mm(self.clearance_nm);
        let min_clearance = mm(self.board_minimum_nm());
        let min_track = mm(self.min_track_width_nm.unwrap_or(0));
        let width = mm(self.min_track_width_nm.unwrap_or(FLOOR_NM));
        let (via, drill) = (mm(self.via_nm.0), mm(self.via_nm.1));
        format!(
            r#"{{
  "board": {{
    "design_settings": {{
      "meta": {{ "version": 2 }},
      "rules": {{ "min_clearance": {min_clearance}, "min_track_width": {min_track} }},
      "rule_severities": {{ }}
    }}
  }},
  "erc": {{ "meta": {{ "version": 0 }}, "rule_severities": {{ "lib_symbol_issues": "ignore", "lib_symbol_mismatch": "ignore", "footprint_link_issues": "ignore" }} }},
  "meta": {{ "filename": "{stem}.kicad_pro", "version": 1 }},
  "net_settings": {{
    "classes": [
      {{ "name": "Default", "clearance": {clearance}, "track_width": {width}, "via_diameter": {via}, "via_drill": {drill}, "microvia_diameter": 0.3, "microvia_drill": 0.1, "diff_pair_gap": 0.25, "diff_pair_via_gap": 0.25, "diff_pair_width": 0.2, "wire_width": 6, "bus_width": 12, "line_style": 0, "pcb_color": "rgba(0, 0, 0, 0.000)", "schematic_color": "rgba(0, 0, 0, 0.000)", "priority": 2147483647 }}
    ],
    "meta": {{ "version": 3 }}
  }}
}}
"#
        )
    }

    /// The `.kicad_dru`: the same minimums as custom rules.
    pub fn custom_rules(&self) -> String {
        let prefix = match self.source {
            Source::Specification => "specification",
            Source::KicadDefault => "kicad_default",
        };
        let mut out = format!(
            "(version 1)\n(rule \"{prefix}_clearance\"\n\t(constraint clearance (min {}mm)))\n",
            mm(self.clearance_nm)
        );
        if let Some(w) = self.min_track_width_nm {
            out.push_str(&format!(
                "(rule \"{prefix}_track_width\"\n\t(constraint track_width (min {}mm)))\n",
                mm(w)
            ));
        }
        // A later rule beats an earlier one for the same constraint, so each
        // class's own width replaces the board minimum on its nets (P4).
        for c in &self.classes {
            let nets = c
                .nets
                .iter()
                .map(|n| format!("A.NetName == '{n}'"))
                .collect::<Vec<_>>()
                .join(" || ");
            let w = mm(c.width_nm);
            out.push_str(&format!(
                "(rule \"{}_track_width\"\n\t(condition \"{nets}\")\n\t(constraint track_width (min {w}mm) (max {w}mm)))\n",
                c.name
            ));
            if let Some((d, h)) = c.via_nm {
                out.push_str(&format!(
                    "(rule \"{}_via\"\n\t(condition \"A.Type == 'Via' && ({nets})\")\n\t(constraint via_diameter (min {d}mm) (max {d}mm))\n\t(constraint hole_size (min {h}mm) (max {h}mm))\n\t(constraint annular_width (min {r}mm)))\n",
                    c.name,
                    d = mm(d),
                    h = mm(h),
                    r = mm((d - h) / 2),
                ));
            }
        }
        // A thermal array's vias exactly as its rule sizes them: the vias in
        // its part's courtyard, where no other via of any net may stand
        // (`route::check`). These come after the classes, so they win. Count
        // and sites are not KiCad's to judge; `route::check` compares them
        // with the rule.
        for t in &self.arrays {
            out.push_str(&format!(
                "(rule \"thermal_{r}_{p}\"\n\t(condition \"A.Type == 'Via' && A.intersectsCourtyard('{r}')\")\n\t(constraint via_diameter (min {d}mm) (max {d}mm))\n\t(constraint hole_size (min {h}mm) (max {h}mm))\n\t(constraint annular_width (min {a}mm)))\n",
                r = t.reference,
                p = t.pad,
                d = mm(t.via_nm),
                h = mm(t.drill_nm),
                a = mm((t.via_nm - t.drill_nm) / 2),
            ));
        }
        // A class's neck at each listed part (`AET-WO-4415c`, ruled
        // 2026-11-29T19:47Z): every track of the class whose copper meets the
        // part's courtyard exactly the neck's width. After every class rule,
        // so it wins there, and the rest of the net stays its class's
        // (measured, `spike/4415/4415c/MEASURE-Q2.md`).
        for c in &self.classes {
            let Some((w, parts)) = &c.neck else { continue };
            let nets = c
                .nets
                .iter()
                .map(|n| format!("A.NetName == '{n}'"))
                .collect::<Vec<_>>()
                .join(" || ");
            for part in parts {
                out.push_str(&format!(
                    "(rule \"neck_{}_{part}\"\n\t(condition \"({nets}) && A.intersectsCourtyard('{part}')\")\n\t(constraint track_width (min {w}mm) (max {w}mm)))\n",
                    c.name,
                    w = mm(*w),
                ));
            }
        }
        out
    }
}

/// The `(setup …)` block the gate writes over the board's: no clearance
/// token, so the gate's project holds the board minimum alone (D5).
pub const SETUP: &str = "(setup\n\t\t(pad_to_mask_clearance 0)\n\t)";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_specification_sets_every_minimum_and_kicad_default_only_the_net_class() {
        let spec = Rules {
            arrays: Vec::new(),
            via_nm: (crate::route::VIA_NM, crate::route::DRILL_NM),
            source: Source::Specification,
            clearance_nm: FLOOR_NM,
            min_track_width_nm: Some(FLOOR_NM),
            classes: Vec::new(),
        };
        assert_eq!(spec.source.name(), "specification");
        let pro = spec.project("input");
        assert!(pro.contains("\"min_clearance\": 0.2,"));
        assert!(pro.contains("\"min_track_width\": 0.2 "));
        assert!(pro.contains("\"clearance\": 0.2,"));
        assert!(pro.contains("\"filename\": \"input.kicad_pro\""));
        let dru = spec.custom_rules();
        assert!(dru.contains("(rule \"specification_clearance\""));
        assert!(dru.contains("(constraint clearance (min 0.2mm))"));
        assert!(dru.contains("(constraint track_width (min 0.2mm))"));

        let default = Rules::kicad_default();
        assert_eq!(default.source.name(), "kicad-default");
        let pro = default.project("input");
        assert!(pro.contains("\"min_clearance\": 0,"));
        assert!(pro.contains("\"clearance\": 0.2,"));
        let dru = default.custom_rules();
        assert!(dru.contains("(constraint clearance (min 0.2mm))"));
        assert!(!dru.contains("track_width"));
    }

    /// Each class's width is its tracks' exact width, and its declared via
    /// its vias' exact size with at least its ring, by net name, after the
    /// board minimum so that it replaces it (`AET-WO-1308` P4, measured).
    #[test]
    fn a_class_writes_its_exact_width_and_via() {
        let rules = Rules {
            arrays: Vec::new(),
            via_nm: (crate::route::VIA_NM, crate::route::DRILL_NM),
            source: Source::Specification,
            clearance_nm: FLOOR_NM,
            min_track_width_nm: Some(FLOOR_NM),
            classes: vec![
                ClassRules {
                    neck: None,
                    name: "class_power".into(),
                    nets: vec!["VDD_3V3".into(), "GND".into()],
                    width_nm: 250_000,
                    via_nm: Some((700_000, 300_000)),
                },
                ClassRules {
                    neck: None,
                    name: "pair_USB".into(),
                    nets: vec!["/D+".into(), "/D-".into()],
                    width_nm: 200_000,
                    via_nm: None,
                },
            ],
        };
        let dru = rules.custom_rules();
        let tail = "(rule \"class_power_track_width\"\n\t(condition \"A.NetName == 'VDD_3V3' || A.NetName == 'GND'\")\n\t(constraint track_width (min 0.25mm) (max 0.25mm)))\n(rule \"class_power_via\"\n\t(condition \"A.Type == 'Via' && (A.NetName == 'VDD_3V3' || A.NetName == 'GND')\")\n\t(constraint via_diameter (min 0.7mm) (max 0.7mm))\n\t(constraint hole_size (min 0.3mm) (max 0.3mm))\n\t(constraint annular_width (min 0.2mm)))\n(rule \"pair_USB_track_width\"\n\t(condition \"A.NetName == '/D+' || A.NetName == '/D-'\")\n\t(constraint track_width (min 0.2mm) (max 0.2mm)))\n";
        assert!(dru.ends_with(tail), "{dru}");
        assert!(dru.starts_with("(version 1)\n(rule \"specification_clearance\""));
        // No class: the file is today's, byte for byte.
        let none = Rules {
            arrays: Vec::new(),
            classes: Vec::new(),
            ..rules
        };
        assert_eq!(
            none.custom_rules(),
            "(version 1)\n(rule \"specification_clearance\"\n\t(constraint clearance (min 0.2mm)))\n(rule \"specification_track_width\"\n\t(constraint track_width (min 0.2mm)))\n"
        );
    }

    #[test]
    fn a_necked_class_writes_one_courtyard_rule_per_part_after_every_class() {
        let class = |name: &str, net: &str, neck: Option<(i64, Vec<String>)>| ClassRules {
            name: name.into(),
            nets: vec![net.into()],
            width_nm: 1_000_000,
            via_nm: None,
            neck,
        };
        let rules = Rules {
            arrays: Vec::new(),
            via_nm: (crate::route::VIA_NM, crate::route::DRILL_NM),
            source: Source::Specification,
            clearance_nm: FLOOR_NM,
            min_track_width_nm: Some(FLOOR_NM),
            classes: vec![
                class(
                    "class_RF",
                    "VDD_3V3_RF",
                    Some((200_000, vec!["U31".into(), "U30".into()])),
                ),
                class("class_LATER", "VBAT", None),
            ],
        };
        let dru = rules.custom_rules();
        let rule = |name: &str| dru.find(&format!("(rule \"{name}\"")).unwrap();
        for part in ["U31", "U30"] {
            assert!(dru.contains(&format!(
                "(rule \"neck_class_RF_{part}\"\n\t(condition \"(A.NetName == 'VDD_3V3_RF') && A.intersectsCourtyard('{part}')\")\n\t(constraint track_width (min 0.2mm) (max 0.2mm)))\n"
            )), "{dru}");
            // KiCad lets the later rule win (measured): after every class rule
            assert!(rule(&format!("neck_class_RF_{part}")) > rule("class_LATER_track_width"));
        }
        // a class with no neck writes none
        assert_eq!(dru.matches("neck_").count(), 2);
    }

    #[test]
    fn the_setup_block_carries_no_clearance_token() {
        let setup = crate::sexpr::parse(SETUP).unwrap();
        assert_eq!(setup.head(), Some("setup"));
        assert!(!SETUP.contains("clearance_min") && !SETUP.contains("trace_clearance"));
    }

    #[test]
    fn the_rules_file_is_balanced_s_expressions() {
        for rules in [
            Rules::kicad_default(),
            Rules {
                arrays: Vec::new(),
                via_nm: (crate::route::VIA_NM, crate::route::DRILL_NM),
                source: Source::Specification,
                clearance_nm: FLOOR_NM,
                min_track_width_nm: Some(FLOOR_NM),
                classes: vec![ClassRules {
                    neck: None,
                    name: "class_power".into(),
                    nets: vec!["VDD_3V3".into(), "GND".into()],
                    width_nm: 250_000,
                    via_nm: Some((700_000, 300_000)),
                }],
            },
        ] {
            let wrapped = format!("(file {})", rules.custom_rules());
            assert!(crate::sexpr::parse(&wrapped).is_ok(), "{wrapped}");
        }
    }

    /// The Default net class's via is the board's own: the engine's 0.6/0.3
    /// mm, or the ring rule's where the tolerances are declared
    /// (`AET-WO-1314`), never a constant written in the project.
    #[test]
    fn the_projects_default_via_is_the_boards() {
        let mut stack = crate::stack::reference();
        let plain = Rules::from_stack(&stack).project("p");
        assert!(
            plain.contains("\"via_diameter\": 0.6, \"via_drill\": 0.3,"),
            "{plain}"
        );
        stack.via_nm = 750_000;
        let ruled = Rules::from_stack(&stack).project("p");
        assert!(
            ruled.contains("\"via_diameter\": 0.75, \"via_drill\": 0.3,"),
            "{ruled}"
        );
    }
}
