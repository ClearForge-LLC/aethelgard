//! The `aethelgard` binary: subcommands over the crates and the external
//! tools, one JSON object out, documented exit codes (`docs/architecture.md`
//! `RUL-10`). The codes are listed in this crate's `README.md`.

#![forbid(unsafe_code)]

mod analog;
mod anchor;
mod campaign;
mod doctor;
mod elf;
mod extract;
mod fab;
mod fill;
mod firmware;
mod hwdef;
mod init;
mod input;
mod kani;
mod kicad;
mod mcp;
mod pinout;
mod pinwitness;
mod propose;
mod rebind;
mod renode;
mod run;
mod said;
mod speeds;
mod tree;
mod tviburi;
mod verdict;
mod verify;

use std::ffi::OsString;
use std::fs::{self, DirBuilder, File};
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use aethelgard_ir::Specification;
use clap::error::ErrorKind;
use clap::{Parser, Subcommand};
use serde::Serialize;
use serde_json::error::Category;

use input::MAX_INPUT_BYTES;

const EXIT_FAIL: u8 = 1;
const EXIT_INVALID_SPEC: u8 = 2;
const EXIT_UNREADABLE: u8 = 3;
const EXIT_TOOL_UNAVAILABLE: u8 = 4;
const EXIT_TOOL_ERROR: u8 = 5;
/// `propose`: the run's failure is a generator defect, and a generator report
/// was written (`AET-WO-3200`).
const EXIT_GENERATOR_REPORT: u8 = 6;
/// `verify` only: every gate that could run passed, but the specification
/// declares `board.drawn: false`, so it has no ERC and is never verified
/// (`INV-03`; `AET-WO-1607` D2, ruled 02:15Z). Distinct from `1`, a gate
/// failure.
const EXIT_NOT_VERIFIED: u8 = 7;
/// The subcommands that print one JSON line per record, then their verdict's
/// line; every other prints exactly one. `mcp` reads this, not a name of its own.
const LINE_PER_RECORD: [&str; 1] = ["campaign"];
const EXIT_USAGE: u8 = 64;
const EXIT_INTERNAL: u8 = 70;

#[derive(Parser)]
// `--version` names the commit too (`AET-WO-1802` (2)).
#[command(name = "aethelgard", version = aethelgard_cli::identity::IDENTITY.as_str(), about, arg_required_else_help = false)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Write one specification from a template held in this binary to a new file. Every value a person must own (the project name, every citation) is left empty, which validate refuses by name and path until it is filled. Never overwrites.
    Init {
        /// The template: i2c-spi-bench (examples/sentinel-02-bench.json: a 2-layer STM32H753 board with one I2C sensor and one SPI sensor).
        #[arg(long, value_parser = clap::builder::PossibleValuesParser::new(init::TEMPLATES.map(|t| t.name)))]
        template: String,
        /// The file to write; it must not exist (a file, directory, FIFO or symlink there is refused). No directory is created.
        #[arg(long)]
        out: PathBuf,
    },
    /// Validate one JSON Specification read from stdin, or from --file.
    Validate {
        /// Read the specification from this file instead of stdin.
        #[arg(long)]
        file: Option<PathBuf>,
    },
    /// Solve one Specification's pins and print the SolvedTopology.
    Solve {
        /// The specification file.
        #[arg(long)]
        file: PathBuf,
    },
    /// Validate and solve one Specification, then write its KiCad schematic, bill of materials and placed board into a directory.
    Emit {
        /// The specification file.
        #[arg(long)]
        file: PathBuf,
        /// The directory to write <project_name>.kicad_sch, <project_name>.bom.csv and <project_name>.kicad_pcb into; created if absent.
        #[arg(long)]
        out: PathBuf,
    },
    /// Validate and solve one Specification, then write everything it produces into an empty or absent directory: kicad/ (as emit writes it), and board/, the board crate with its firmware crate in board/firmware/ and the Renode platform board/<project_name>.repl. Starts no process. With a subcommand, generate one artifact instead (hwdef).
    #[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
    Generate {
        #[command(subcommand)]
        what: Option<GenerateCommand>,
        /// The specification file.
        #[arg(long, required = true)]
        spec: Option<PathBuf>,
        /// The directory to write into; it must be empty or absent.
        #[arg(long, required = true)]
        out: Option<PathBuf>,
    },
    /// Build a board crate's firmware/ crate offline for the part, in the sandbox, and print the verdict with the ELF's sha256.
    Build {
        /// The board crate directory, holding firmware/. It is copied, minus a
        /// top-level target/, and the copy is built.
        #[arg(long = "crate")]
        crate_dir: PathBuf,
        /// Where to write the ELF; it must not exist.
        #[arg(long)]
        out: PathBuf,
    },
    /// Regenerate everything from one Specification into scratch, run every gate on exactly those bytes, and print one verdict naming every artifact's hash and every gate's result.
    Verify {
        /// The specification file.
        #[arg(long)]
        spec: PathBuf,
        /// Fault scenarios whose base is --spec, run as campaign runs them.
        #[arg(long, num_args = 1.., action = clap::ArgAction::Append)]
        scenarios: Vec<PathBuf>,
        /// First compare this directory with the generated tree, byte for byte; any difference fails and no gate runs.
        #[arg(long)]
        against: Option<PathBuf>,
        /// Requires --scenarios (INV-03 counts the fault campaign). Only if every gate passes, write the fabrication package (Gerbers, drill, placement, BOM, firmware ELF, FAB-NOTES.md, MANIFEST.json) into this directory, which must be empty or absent; the verdict names every file's sha256.
        #[arg(long, conflicts_with = "against_fab", requires = "scenarios")]
        fab_out: Option<PathBuf>,
        /// Requires --scenarios. Derive the fabrication package again and compare it with this directory, file by file; any file that differs, is missing or is extra fails.
        #[arg(long, requires = "scenarios")]
        against_fab: Option<PathBuf>,
        /// With --fab-out: re-bind this committed package to the specification (AET-WO-4300k, ruled 11:25Z). Records fabrication readiness even when unmet. Writes only if the derived package matches the committed package except for permitted binding metadata.
        #[arg(long, requires = "fab_out")]
        rebind: Option<PathBuf>,
    },
    /// Bound each I2C line's capacitance, and each SPI bus's SCK and MOSI, from above from a routed board's copper, and judge each bound against the specification's declared bound. Runs no tool.
    Extract {
        /// The routed .kicad_pcb file.
        #[arg(long)]
        board: PathBuf,
        /// The specification whose lines are judged.
        #[arg(long)]
        spec: PathBuf,
    },
    /// Run a check and print its verdict: KiCad's on a board or schematic, or the output speed check on a specification.
    Check {
        #[command(subcommand)]
        check: CheckCommand,
    },
    /// Prove one Kani harness in a crate and print the verdict.
    Prove {
        /// The crate directory. It is copied, minus a top-level target/, and
        /// the copy is judged.
        #[arg(long = "crate")]
        crate_dir: PathBuf,
        /// The harness to prove: its name, or its path such as proofs::add_in_range.
        /// It must name exactly one harness.
        #[arg(long, value_parser = harness_name)]
        harness: String,
        /// The specification the crate is judged against: the verdict's
        /// harness_provenance is `generated` only when the crate is byte for
        /// byte the board crate `generate` writes for it.
        #[arg(long)]
        spec: Option<PathBuf>,
    },
    /// Load a platform in Renode, list the machine it built, and print the verdict.
    Simulate {
        /// A .repl file, or @path inside Renode's own tree, such as
        /// @platforms/boards/nucleo_h753zi.repl. With --firmware, it must be
        /// exactly the platform emitted for --spec.
        #[arg(long)]
        platform: PathBuf,
        /// Boot this ELF on the platform and judge the boot by the
        /// specification. Needs --spec, and --for or --foreign.
        #[arg(long, requires_all = ["spec", "window"])]
        firmware: Option<PathBuf>,
        /// The specification the boot is judged by. Needs --firmware.
        #[arg(long, requires = "firmware")]
        spec: Option<PathBuf>,
        /// The virtual time the boot runs: an integer with ns, us or ms, at
        /// most 100ms on every board, a whole number of 10 ns instructions.
        /// Needs --firmware.
        #[arg(long = "for", id = "for_time", value_name = "TIME", requires = "firmware", value_parser = virtual_time, group = "window")]
        for_time: Option<u64>,
        /// Judge the boot as a foreign firmware's, one this project did not
        /// generate (AET-WO-4400e): declared here, never inferred from the
        /// ELF; the verdict's boot says judge foreign. Its value is the
        /// virtual time the boot runs, as --for's, at most the foreign
        /// window. Needs --firmware; not with --for.
        #[arg(long, value_name = "TIME", requires = "firmware", value_parser = foreign_time, group = "window")]
        foreign: Option<u64>,
        /// A declared input for a foreign run (AET-WO-4400i): a JSON file of
        /// timed MAVLink 2 frames for one declared serial port, sent at their
        /// stated virtual times, the board at rest. Its sha256 is the
        /// verdict's; a frame that is not MAVLink, forces the arm or skips a
        /// check is refused by name. Needs --foreign.
        #[arg(long, value_name = "FILE", requires = "foreign")]
        input: Option<PathBuf>,
        /// Archive the input run in DIR, a new directory named by its run id
        /// (trace 21), which `replay --archive` re-judges with no file. Needs
        /// --input.
        #[arg(long, value_name = "DIR", requires = "input")]
        archive: Option<PathBuf>,
        /// Tests only (`AET-WO-1918` (2), `AET-WO-1919` (2)): the wall-clock
        /// hang guard of this call's every Renode, a boot's or a load's, in
        /// milliseconds, at most `renode::BOOT_BOUNDS`'s 120 s, so a test
        /// that waits a hang out need not wait 120 s. A wall kill is a
        /// refusal, never a verdict, so this cannot change any verdict a run
        /// reaches; the verdict records it (`wall_bound_ms`). `verify`,
        /// `campaign` and the MCP tools have no such flag.
        #[arg(long, hide = true, value_name = "MS", value_parser = clap::value_parser!(u64).range(1..=renode::BOOT_BOUNDS.wall.as_secs() * 1000))]
        wall_bound_ms: Option<u64>,
    },
    /// Run each fault scenario through simulate --firmware's path, archive every record of each run, and print one JSON line per scenario, then a summary.
    Campaign {
        /// The scenario files, run in the order given. Each names its base
        /// specification relative to its own directory, inside the current
        /// directory.
        #[arg(long, required = true, num_args = 1.., action = clap::ArgAction::Append)]
        scenarios: Vec<PathBuf>,
        /// The firmware ELF every scenario boots.
        #[arg(long)]
        firmware: PathBuf,
        /// The archive directory; each run is a new directory inside it, named by its run id.
        #[arg(long)]
        archive: PathBuf,
    },
    /// Replay one archived run from its trace alone, and print its state-sequence hash: a campaign run's verdict, or for a foreign input run (simulate --foreign --input --archive) its input_verdict, the input's witness re-judged from the trace, which is not the run's verdict.
    Replay {
        /// The run directory.
        #[arg(long)]
        archive: PathBuf,
    },
    /// Attribute one archived campaign run to the electrical or the software half, from its trace alone, naming the rule and the evidence events.
    Attribute {
        /// The run directory.
        #[arg(long)]
        archive: PathBuf,
    },
    /// Propose a specification change for one archived campaign run, from its attribution, and write it (or a generator report, or why nothing is proposed) into an empty directory. Never applies a change or edits a gate.
    Propose {
        /// The run directory.
        #[arg(long)]
        archive: PathBuf,
        /// The scenario file the run ran: the same bytes, with its base resolved as campaign resolves it.
        #[arg(long)]
        scenario: PathBuf,
        /// The directory to write proposal.json, and proposed-spec.json or generator-report.json, into; it must be empty or absent.
        #[arg(long)]
        out: PathBuf,
    },
    /// Report whether this host can run every subcommand: the binary's version, the sandbox the tools would run in, the scratch directory, and each external tool's version, naming each missing piece and the subcommands it blocks.
    Doctor,
    /// Serve every other subcommand as an MCP tool on stdin and stdout.
    Mcp,
}

#[derive(Subcommand)]
enum GenerateCommand {
    /// Write ArduPilot's hwdef.dat for a SolvedTopology, from the topology and the parts tables alone (AET-WO-4400b). Starts no process.
    Hwdef {
        /// The SolvedTopology JSON.
        #[arg(long)]
        topology: PathBuf,
        /// Where to write hwdef.dat; it must not exist.
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Subcommand)]
enum CheckCommand {
    /// KiCad's design rule check on a board (kicad-cli pcb drc).
    Drc {
        /// The .kicad_pcb file.
        #[arg(long)]
        board: PathBuf,
        /// Judge by the rules this specification declares, and first refuse a board that is not its declared board (copper layers, planes, thickness, through vias); without it, by KiCad's defaults. Either way the gate writes every rule file itself.
        #[arg(long)]
        spec: Option<PathBuf>,
        /// Also check the board against this .kicad_sch (KiCad's schematic parity). It is copied beside the board and judged with it.
        #[arg(long)]
        schematic: Option<PathBuf>,
    },
    /// KiCad's electrical rule check on a schematic (kicad-cli sch erc).
    Erc {
        /// The .kicad_sch file.
        #[arg(long)]
        schematic: PathBuf,
    },
    /// KiCad's fill of a board under its own rules (AET-WO-4423 A3b): the board prepared as check drc prepares it, refilled and saved by kicad-cli twice (islands removed, and kept), each fill read back and measured exactly: the islands removed, and each filled pad's contact. The removing run is the DRC witness.
    Fill {
        /// The .kicad_pcb file the engine emitted.
        #[arg(long)]
        board: PathBuf,
        /// The specification whose rules the board is filled and judged under.
        #[arg(long)]
        spec: PathBuf,
        /// CI's (`AET-WO-4423` B, ruled (i)): judge the measured fill against
        /// ci/expect/s03-bound-fill.tsv, its `a3` board's facts, the `base`
        /// board's pad contacts, and the sense pins the board derives. The
        /// file is Sentinel-03's expectation, no general format, so the flag
        /// is hidden, as `simulate --wall-bound-ms` is: `--help` and the MCP
        /// tools do not offer it.
        #[arg(long, hide = true)]
        expect: Option<PathBuf>,
        /// Also write the measured rows to this new file (never overwritten), tab-separated: how the expectation file is written.
        #[arg(long)]
        rows: Option<PathBuf>,
        /// Also write the base rows to this new file: the same board filled without the sense keep-outs it derives, stripped from this check's own copy (the board is handed in as emitted).
        #[arg(long)]
        base_rows: Option<PathBuf>,
    },
    /// The MCU's support network (AET-WO-4300g): KiCad's netlist of the schematic (kicad-cli sch export netlist) judged against the MCU's row and the specification, each bounded capacitor measured on the board. Never reads the emitter's choices.
    Support {
        /// The .kicad_sch file, whose netlist KiCad exports.
        #[arg(long)]
        schematic: PathBuf,
        /// The .kicad_pcb file: where each pad sits, for the bounded distances.
        #[arg(long)]
        board: PathBuf,
        /// The specification: the MCU's part and supply, its domains and its connectors.
        #[arg(long)]
        spec: PathBuf,
    },
    /// Judge what a linked STM32H753 firmware writes to its GPIO registers at reset (gpio_default_config in the ELF) against a SolvedTopology: forward, reverse and package. Starts no process.
    Pinout {
        /// The SolvedTopology JSON the firmware was meant to realise.
        #[arg(long)]
        topology: PathBuf,
        /// The linked firmware ELF (ELF32, little-endian, EM_ARM).
        #[arg(long)]
        elf: PathBuf,
        /// ArduPilot's generated hwdef.h: its VAL_GPIOx_MODER/AFRL/AFRH must equal the ELF's, or the check refuses.
        #[arg(long = "hwdef-h")]
        hwdef_h: Option<PathBuf>,
        /// A declared allow-list: pins outside the topology the firmware may configure, each exactly as declared, and why.
        #[arg(long)]
        allow: Option<PathBuf>,
    },
    /// Each generated pin's output speed against DS12117 Table 149: SPI SCK and MOSI judged at their declared rate, supply and load; every other line named with why it is out of scope. No tool runs.
    Speeds {
        /// The specification.
        #[arg(long)]
        spec: PathBuf,
    },
}

#[derive(Serialize)]
struct ValidReport<'a> {
    ok: bool,
    project_name: &'a str,
    voltage_domains: usize,
    net_constraints: usize,
    /// The lifecycle banner (`AET-WO-4210` D1); absent when it is empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    lifecycle: Vec<String>,
    /// A declared crystal's load: informational, never a pass (`AET-WO-4418`
    /// I3, ruled 2026-12-02T09:36Z (a)); absent without a crystal.
    #[serde(skip_serializing_if = "Option::is_none")]
    hse_load: Option<HseLoad>,
}

/// The crystal's load capacitors in series, its row's `CL`, and the stray
/// capacitance that would make up the difference. No held source bounds the
/// stray, so the load is not judged; AN2867's 5 pF is an example only.
#[derive(Serialize)]
struct HseLoad {
    series_femtofarads: u64,
    cl_femtofarads: u64,
    implied_stray_femtofarads: u64,
    arithmetic: String,
    judged: &'static str,
    example: &'static str,
}

/// [`HseLoad`] of a declared crystal with a crystal row; `None` otherwise
/// (`validate` has refused a crystal without one, or a series over `CL`).
fn hse_load(spec: &Specification) -> Option<HseLoad> {
    let Some(aethelgard_ir::clock::Hse::Crystal(c)) = &spec.mcu.hse else {
        return None;
    };
    let row = aethelgard_ir::power_parts::table().ok()?.get(&c.part)?;
    let aethelgard_ir::power_parts::Kind::Crystal(x) = &row.kind else {
        return None;
    };
    let cl = u64::try_from(x.load_femtofarads.value).ok()?;
    let [c1, c2] = c.load_caps_femtofarads;
    let series = c1.checked_mul(c2)? / c1.checked_add(c2)?.max(1);
    let stray = cl.checked_sub(series)?;
    let pf = |ff: u64| format!("{}", ff as f64 / 1000.0);
    Some(HseLoad {
        series_femtofarads: series,
        cl_femtofarads: cl,
        implied_stray_femtofarads: stray,
        arithmetic: format!(
            "CL - CL1·CL2/(CL1 + CL2) = {} - {}·{}/({} + {}) = {} - {} = {} pF",
            pf(cl),
            pf(c1),
            pf(c2),
            pf(c1),
            pf(c2),
            pf(cl),
            pf(series),
            pf(stray)
        ),
        judged: "not judged: no held source bounds Cs",
        example: "AN2867 Rev 25 §3.3, pp. 12-13, uses Cs = 5 pF: an example, not a bound",
    })
}

#[derive(Serialize)]
struct Refusal {
    ok: bool,
    error: RefusalBody,
}

#[derive(Serialize)]
struct RefusalBody {
    kind: &'static str,
    id: Option<String>,
    /// Who is in conflict: on every refusal of the solver, empty or not, and
    /// on a validation refusal that names someone (`MissingBusConstraint`,
    /// which `solve` made before `AET-WO-1206`), so each prints the same bytes
    /// from every command. Absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    claimants: Option<Box<[String]>>,
    /// The JSON path of the refused field (`InvalidIdentifier` only); absent otherwise.
    /// Boxed, as `entries` is a version, to keep the refusal within clippy's error size.
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<Box<str>>,
    message: String,
    /// Every version change an older specification lacks, in order
    /// (`UnsupportedSchemaVersion` only, `AET-WO-1215`): one row of
    /// `aethelgard_ir::versions::CHANGES` each, paths only. Absent otherwise,
    /// and for a newer version.
    #[serde(skip_serializing_if = "Option::is_none")]
    entries: Option<Lacking>,
}

/// A specification's version, serialized as the rows of
/// `aethelgard_ir::versions::CHANGES` it lacks; a version, not the slice, so
/// the refusal stays within clippy's error size.
#[derive(Clone, Copy)]
struct Lacking(u32);

impl Serialize for Lacking {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        aethelgard_ir::versions::lacked_by(self.0).serialize(s)
    }
}

impl Refusal {
    fn new(kind: &'static str, id: Option<&str>, message: String) -> Self {
        Self {
            ok: false,
            error: RefusalBody {
                kind,
                id: id.map(str::to_owned),
                claimants: None,
                path: None,
                message,
                entries: None,
            },
        }
    }

    fn at(mut self, path: Option<&str>) -> Self {
        self.error.path = path.map(Box::from);
        self
    }

    /// `entries` for a specification of `version`, when it lacks a row.
    fn lacking(mut self, version: u32) -> Self {
        self.error.entries =
            (!aethelgard_ir::versions::lacked_by(version).is_empty()).then_some(Lacking(version));
        self
    }

    fn claimed(mut self, claimants: Vec<String>) -> Self {
        self.error.claimants = Some(claimants.into_boxed_slice());
        self
    }
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().collect();
    match args.get(1).and_then(|a| a.to_str()) {
        Some(run::REAPER_ARG) => run::reaper_main(&args[2..]),
        Some(run::CONFINE_ARG) => run::confine_main(&args[2..]),
        Some(run::GUARD_ARG) => run::guard_main(&args[2..]),
        _ => {}
    }
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(err)
            if matches!(
                err.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ) =>
        {
            // Help and version are the only output that is not JSON.
            return match err.print() {
                Ok(()) => ExitCode::SUCCESS,
                Err(_) => ExitCode::from(EXIT_INTERNAL),
            };
        }
        Err(err) => {
            let rendered = err.render().to_string();
            diagnose(rendered.trim_end());
            let first = rendered.lines().next().unwrap_or_default();
            let mut message = first.strip_prefix("error: ").unwrap_or(first).to_owned();
            // MCP clients receive the JSON verdict without the diagnostic on stderr.
            if err.kind() == clap::error::ErrorKind::MissingRequiredArgument
                && let Some(clap::error::ContextValue::Strings(missing)) =
                    err.get(clap::error::ContextKind::InvalidArg)
            {
                message.push(' ');
                message.push_str(&missing.join(", "));
            }
            return emit(&Refusal::new("UsageError", None, message), EXIT_USAGE);
        }
    };
    // Only a CLI that `mcp` started dies with its parent (ruled on PR #34): Linux
    // sends the signal when the parent *thread* ends, which would kill a CLI that
    // any other multi-threaded caller runs, and `mcp` starts every CLI from its
    // main thread. `mcp` never arms it on itself, nor do the reaper and guardian,
    // which must outlive this process to clean up after it.
    if let Some(named) = std::env::var_os(run::PARENT_PID_VAR)
        && !matches!(cli.command, Command::Mcp)
    {
        let Some(parent) = run::pid_arg(&named) else {
            let message = format!("{} is not a pid", run::PARENT_PID_VAR);
            return emit(&Refusal::new("UsageError", None, message), EXIT_USAGE);
        };
        if let Err(e) =
            rustix::process::set_parent_process_death_signal(Some(rustix::process::Signal::KILL))
        {
            diagnose(&format!("cannot set the parent-death signal: {e}"));
            return ExitCode::from(EXIT_INTERNAL);
        }
        // A parent that died before the signal was armed never sends it.
        if std::os::unix::process::parent_id() != parent {
            diagnose("the process that started this one is gone");
            return ExitCode::from(EXIT_INTERNAL);
        }
    }

    let judged = match cli.command {
        Command::Init { template, out } => return init::init(&template, &out),
        Command::Validate { file } => return validate(file.as_deref()),
        Command::Solve { file } => return solve(&file),
        Command::Emit { file, out } => return emit_design(&file, &out),
        Command::Generate {
            what: Some(GenerateCommand::Hwdef { topology, out }),
            ..
        } => {
            return match hwdef::generate(&topology, &out) {
                Ok(r) => emit(&r, 0),
                Err(stop) => stopped(stop),
            };
        }
        Command::Generate {
            what: None,
            spec: Some(spec),
            out: Some(out),
        } => return generate_tree(&spec, &out),
        Command::Generate { .. } => {
            unreachable!("clap requires --spec and --out without a subcommand")
        }
        Command::Build { crate_dir, out } => firmware::build(&crate_dir, &out),
        Command::Verify {
            spec,
            scenarios,
            against,
            fab_out,
            against_fab,
            rebind,
        } => {
            let fab = match (fab_out, against_fab) {
                (Some(out), _) if let Some(committed) = rebind => {
                    Some(verify::FabMode::Rebind { out, committed })
                }
                (Some(dir), _) => Some(verify::FabMode::Write(dir)),
                (None, Some(dir)) => Some(verify::FabMode::Compare(dir)),
                (None, None) => None,
            };
            return verify::verify(&spec, &scenarios, against.as_deref(), fab.as_ref());
        }
        Command::Extract { board, spec } => return extract::extract(&board, &spec),
        Command::Check {
            check:
                CheckCommand::Drc {
                    board,
                    spec,
                    schematic,
                },
        } => check_kicad(
            kicad::Check::Drc,
            &board,
            spec.as_deref(),
            schematic.as_deref(),
        ),
        Command::Check {
            check: CheckCommand::Erc { schematic },
        } => check_kicad(kicad::Check::Erc, &schematic, None, None),
        Command::Check {
            check:
                CheckCommand::Fill {
                    board,
                    spec,
                    expect,
                    rows,
                    base_rows,
                },
        } => fill::check(
            &board,
            &spec,
            expect.as_deref(),
            rows.as_deref(),
            base_rows.as_deref(),
        ),
        Command::Check {
            check:
                CheckCommand::Support {
                    schematic,
                    board,
                    spec,
                },
        } => check_support(&schematic, &board, &spec),
        Command::Check {
            check:
                CheckCommand::Pinout {
                    topology,
                    elf,
                    hwdef_h,
                    allow,
                },
        } => {
            return match pinout::check(&topology, &elf, hwdef_h.as_deref(), allow.as_deref()) {
                Ok(v) => emit(&v, if v.judgement.ok { 0 } else { EXIT_FAIL }),
                Err(stop) => stopped(stop),
            };
        }
        Command::Check {
            check: CheckCommand::Speeds { spec },
        } => return speeds::speeds(&spec),
        Command::Prove {
            crate_dir,
            harness,
            spec,
        } => prove(&crate_dir, &harness, spec.as_deref()),
        Command::Simulate {
            platform,
            firmware,
            spec,
            for_time,
            foreign,
            input,
            archive,
            wall_bound_ms,
        } => match (firmware, spec, for_time.or(foreign)) {
            // `AET-WO-4400j` D3: past 5 s only with a declared input.
            (_, _, Some(ns))
                if foreign.is_some()
                    && input.is_none()
                    && ns > renode::foreign::FOREIGN_MAX_VIRTUAL_NS =>
            {
                let message = format!(
                    "--foreign {} ms is more than the ruled {} ms of a run with no --input; {} ms, FOREIGN_INPUT_MAX_VIRTUAL_NS, is a declared input's",
                    ns as f64 / 1e6,
                    renode::foreign::FOREIGN_MAX_VIRTUAL_NS / 1_000_000,
                    renode::foreign::FOREIGN_INPUT_MAX_VIRTUAL_NS / 1_000_000
                );
                return emit(&Refusal::new("UsageError", None, message), EXIT_USAGE);
            }
            (Some(firmware), Some(spec), Some(virtual_ns)) => {
                let topology = match solved(&spec) {
                    Ok((_, topology, _)) => topology,
                    Err(code) => return code,
                };
                let pins = match aethelgard_twin::pins::plan(&topology, &Default::default()) {
                    Ok(p) => p,
                    Err(e) => return stopped(twin_stop(e)),
                };
                simulate_with(
                    &platform,
                    Some(Boot {
                        firmware,
                        topology,
                        virtual_ns,
                        scenario: String::new(),
                        held: Vec::new(),
                        absent: Default::default(),
                        open: Default::default(),
                        motors_open: Default::default(),
                        rail: None,
                        foreign: foreign.is_some(),
                        pins,
                        bounds: run::Bounds {
                            wall: wall_bound_ms.map_or(
                                default_wall(foreign.is_some(), virtual_ns),
                                Duration::from_millis,
                            ),
                            ..renode::BOOT_BOUNDS
                        },
                    }),
                    input.map(|i| (i, archive)),
                    renode::LOAD_BOUNDS.wall,
                )
            }
            // clap's `requires` makes the three all-or-none.
            _ => simulate_with(
                &platform,
                None,
                None,
                wall_bound_ms.map_or(renode::LOAD_BOUNDS.wall, Duration::from_millis),
            ),
        },
        Command::Campaign {
            scenarios,
            firmware,
            archive,
        } => return campaign::run(&scenarios, &firmware, &archive),
        // A foreign input run's archive (AET-WO-4400i, D6 R1); every other
        // run goes to the campaign's replay, unchanged.
        Command::Replay { archive } => match renode::foreign::replay_archive(&archive) {
            Some(Ok(r)) => return emit(&r, 0),
            Some(Err(stop)) => return stopped(stop),
            None => return campaign::replay(&archive),
        },
        Command::Attribute { archive } => return campaign::attribute(&archive),
        Command::Propose {
            archive,
            scenario,
            out,
        } => return propose::propose(&archive, &scenario, &out),
        Command::Doctor => return doctor::doctor(),
        Command::Mcp => return mcp::serve(),
    };
    match judged {
        Ok(v) => emit(&v, exit_of(&v)),
        Err(stop) => stopped(stop),
    }
}

/// A verdict's exit: 0 on `pass`, 7 on `not_verified` (`AET-WO-4418` V1),
/// 1 on `fail`.
fn exit_of(v: &verdict::Verdict) -> u8 {
    match (v.ok, v.verdict) {
        (true, _) => 0,
        (false, "not_verified") => EXIT_NOT_VERIFIED,
        (false, _) => EXIT_FAIL,
    }
}

/// Prints a `Stop` as the refusal it is and returns its exit code.
pub(crate) fn stopped(stop: run::Stop) -> ExitCode {
    let code = stop.code;
    refused(
        &Refusal::new(stop.kind, stop.id.as_deref(), stop.message),
        code,
    )
}

/// `--for`: an integer, no leading zero, then `ns`, `us` or `ms`; at most the
/// ruled 100 ms (`aethelgard_twin::boot::MAX_VIRTUAL_NS`), and a whole number
/// of instructions at the platform's 100 MIPS, so the instruction witness is
/// exact.
fn virtual_time(s: &str) -> Result<u64, String> {
    time_up_to(s, aethelgard_twin::boot::MAX_VIRTUAL_NS)
}

/// `--foreign`: as `--for`, up to the foreign window
/// ([`renode::foreign::FOREIGN_INPUT_MAX_VIRTUAL_NS`], `AET-WO-4400j` D3);
/// a run with no `--input` is held to [`renode::foreign::FOREIGN_MAX_VIRTUAL_NS`]
/// once the arguments are read.
fn foreign_time(s: &str) -> Result<u64, String> {
    time_up_to(s, renode::foreign::FOREIGN_INPUT_MAX_VIRTUAL_NS)
}

fn time_up_to(s: &str, max: u64) -> Result<u64, String> {
    let (digits, scale) = if let Some(d) = s.strip_suffix("ns") {
        (d, 1)
    } else if let Some(d) = s.strip_suffix("us") {
        (d, 1_000)
    } else if let Some(d) = s.strip_suffix("ms") {
        (d, 1_000_000)
    } else {
        return Err("a virtual time is an integer then ns, us or ms, such as 10ms".into());
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) || digits.starts_with('0') {
        return Err(format!(
            "`{digits}` is not a positive integer without a leading zero"
        ));
    }
    let ns = digits
        .parse::<u64>()
        .ok()
        .and_then(|n| n.checked_mul(scale))
        .filter(|&ns| ns <= max)
        .ok_or_else(|| format!("{s} is more than the ruled {} ms", max / 1_000_000))?;
    let per = 1000 / aethelgard_twin::boot::MIPS;
    if ns % per != 0 {
        return Err(format!(
            "{s} is not a whole number of {per} ns instructions"
        ));
    }
    Ok(ns)
}

/// A harness name is a Rust path: letters, digits, `_` and `::`. Anything
/// else could not name a harness, and could be read by Kani as something else.
fn harness_name(s: &str) -> Result<String, String> {
    let ok = !s.is_empty()
        && s.split("::").all(|part| {
            !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        });
    if ok {
        Ok(s.to_owned())
    } else {
        Err("a harness is a Rust path such as add_in_range or proofs::add_in_range".to_owned())
    }
}

/// Where a root CLI keeps scratch when `TMPDIR` is not set (`AET-WO-1601` §1.4).
const ROOT_SCRATCH: &str = "/var/lib/aethelgard";

/// Where any other CLI keeps scratch when `TMPDIR` is not set, under `HOME`.
const USER_SCRATCH: &str = ".cache/aethelgard";

/// `ScratchUnsafe`, exit 4: no tool runs in a scratch directory that breaks
/// the rule (`AET-WO-1601` §1.4, `INV-06`).
fn scratch_unsafe(id: &Path, message: String) -> run::Stop {
    run::Stop {
        code: EXIT_TOOL_UNAVAILABLE,
        kind: "ScratchUnsafe",
        id: Some(id.display().to_string()),
        message,
    }
}

/// The directory every call's scratch directory is made in (`AET-WO-1601`
/// §1.4): `TMPDIR` if it is set, which must exist; otherwise
/// [`ROOT_SCRATCH`] for root and `$HOME/`[`USER_SCRATCH`] for anyone else,
/// created if missing. Cargo and rustup read configuration from every
/// ancestor of a tool's working directory (FEEDBACK §1.1, S9 and S10), so the
/// base and each of its ancestors must be a directory owned by root or by this
/// process's effective uid and writable by no group and no other user: a
/// file another uid could create there could be read as configuration.
/// `/tmp` breaks the rule. As root, each must also be searchable by others,
/// or the tool uid could not reach its own directory. The real path must be
/// spelled in `[A-Za-z0-9/._-]` alone, so no tool's command language (the
/// Renode monitor's `@path`) reads a space or a `;` in it (`AET-WO-2100` F25).
/// Anything else is refused; nothing else is tried.
fn scratch_base() -> Result<PathBuf, run::Stop> {
    let euid = rustix::process::geteuid();
    let root = euid.is_root();
    let base = match std::env::var_os("TMPDIR").filter(|v| !v.is_empty()) {
        Some(tmpdir) => PathBuf::from(tmpdir),
        None => {
            let base = if root {
                PathBuf::from(ROOT_SCRATCH)
            } else {
                match std::env::var_os("HOME").map(PathBuf::from) {
                    Some(home) if home.is_absolute() => home.join(USER_SCRATCH),
                    _ => {
                        return Err(scratch_unsafe(
                            Path::new("HOME"),
                            "neither TMPDIR nor an absolute HOME is set, so there is no private place for scratch"
                                .to_owned(),
                        ));
                    }
                }
            };
            let mode = if root { 0o711 } else { 0o700 };
            DirBuilder::new()
                .recursive(true)
                .mode(mode)
                .create(&base)
                .map_err(|e| {
                    scratch_unsafe(&base, format!("cannot create {}: {e}", base.display()))
                })?;
            base
        }
    };
    let real = fs::canonicalize(&base)
        .map_err(|e| scratch_unsafe(&base, format!("{}: {e}", base.display())))?;
    if !real
        .as_os_str()
        .as_encoded_bytes()
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(b))
    {
        return Err(scratch_unsafe(
            &real,
            format!(
                "{} holds a character outside [A-Za-z0-9/._-], which a tool's command language could read as its own",
                real.display()
            ),
        ));
    }
    for dir in real.ancestors() {
        let meta = fs::symlink_metadata(dir)
            .map_err(|e| scratch_unsafe(dir, format!("{}: {e}", dir.display())))?;
        let mode = meta.permissions().mode();
        let why = if !meta.is_dir() {
            Some("is not a directory".to_owned())
        } else if meta.uid() != 0 && meta.uid() != euid.as_raw() {
            Some(format!(
                "belongs to uid {}, neither root nor this user",
                meta.uid()
            ))
        } else if mode & 0o022 != 0 {
            Some(format!(
                "is writable by its group or by others (mode {:o})",
                mode & 0o7777
            ))
        } else if root && mode & 0o001 == 0 {
            Some(format!(
                "cannot be searched by the tool uid {} (mode {:o})",
                run::TOOL_UID,
                mode & 0o7777
            ))
        } else {
            None
        };
        if let Some(why) = why {
            return Err(scratch_unsafe(
                dir,
                format!(
                    "scratch would live under {}, and {} {why}: another user could plant configuration a tool reads. Set TMPDIR to a directory only you or root can write",
                    real.display(),
                    dir.display()
                ),
            ));
        }
    }
    Ok(real)
}

/// The call's private temporary directory: `root/status-*` for the reaper,
/// `root/tool/` for everything the tool may write. Removed on drop. As root,
/// `root` is root's with group [`run::TOOL_GID`] and mode 0710, so the tool
/// uid alone can pass through it, and `tool/` is root's (0700) until a tool
/// first runs in it (`run::Invocation`, `AET-WO-1601` §1.2).
struct Scratch {
    root: PathBuf,
    tool: PathBuf,
}

impl Scratch {
    fn new() -> Result<Self, run::Stop> {
        let base = scratch_base()?;
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = base.join(format!("aethelgard-{}-{nanos}", std::process::id()));
        let fail = |e: io::Error| {
            run::Stop::tool_error(
                "aethelgard",
                format!("cannot create a temporary directory: {e}"),
            )
        };
        // The guardian starts before the directory exists, so no instant of this
        // process's death leaves the directory unguarded. It removes the
        // directory if this process dies first.
        let mut guardian = std::env::current_exe()
            .and_then(|me| {
                std::process::Command::new(me)
                    .arg(run::GUARD_ARG)
                    .arg(run::CLI_PID_ARG)
                    .arg(std::process::id().to_string())
                    .arg(&root)
                    .env_clear()
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .process_group(0)
                    .spawn()
            })
            .map_err(fail)?;
        if let Err(e) = DirBuilder::new().mode(0o700).create(&root) {
            // Not ours, if it already existed: the guardian must not remove it.
            let _ = guardian.kill();
            let _ = guardian.wait();
            return Err(fail(e));
        }
        let scratch = Self {
            tool: root.join("tool"),
            root,
        };
        if rustix::process::geteuid().is_root() {
            // The tool uid may pass through to its own directory, and no one
            // else may (AET-WO-1601 §1.2). The directory is new and its parent
            // is writable by root alone, so no one can have swapped it.
            let unavailable = |e: io::Error| {
                run::Stop::sandbox(
                    "uid",
                    format!("cannot give the tool uid its way into scratch: {e}"),
                )
            };
            std::os::unix::fs::lchown(&scratch.root, None, Some(run::TOOL_GID))
                .map_err(unavailable)?;
            fs::set_permissions(&scratch.root, fs::Permissions::from_mode(0o710))
                .map_err(unavailable)?;
        }
        DirBuilder::new()
            .mode(0o700)
            .create(&scratch.tool)
            .map_err(fail)?;
        Ok(scratch)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// What `check drc --spec` judged on the board beside KiCad's rules, for its
/// parts ([`drc_parts`]): each count `None` when the part was not judged.
#[derive(Default)]
struct DrcJudged {
    /// Coupled pairs judged on the copper.
    pairs: Option<usize>,
    /// The power tree's loop rules judged.
    loops: Option<usize>,
    /// Declared IMU seats judged by the read-back (`ImuOrientationDisagrees`).
    seats: Option<usize>,
    /// The outline judged against `board.max_outline_um` ([`outline_judged`]).
    outline: Option<usize>,
    /// Each radio module's antenna and link judged ([`radio_judged`]).
    radio: Option<usize>,
}

/// `check drc`'s parts (`AET-WO-1609`, ruled D3): the coupled pairs, judged
/// on the board's copper only with `--spec` and `diff_pairs` (each pair), and
/// the power tree's loop rules only with `--spec` and `power` (each loop rule
/// judged). Each is decided by the predicate `check_kicad` itself tests:
/// `Stack::of`'s pairs are the specification's `diff_pairs`.
///
/// `AET-WO-1610` (3), D1-D3 as ruled: the IMU seats, judged with `--spec`
/// for each SPI device that declares `orientation` (`Stack::of`'s `imus`,
/// counted by `check_kicad`),
/// and the outline, judged with `--spec` and `board.max_outline_um`. Each is
/// off by its key when the specification does not set it, so a board with no
/// declared orientation or bound says so rather than nothing.
fn drc_parts(spec: Option<&Specification>, judged: &DrcJudged) -> Vec<verdict::Ran> {
    use verdict::Ran;
    let Some(spec) = spec else {
        return ["drc.pairs", "drc.power", "drc.orientation", "drc.outline"]
            .map(|g| Ran::off(g, "--spec"))
            .into();
    };
    let n = |c: Option<usize>| c.unwrap_or(0) as u64;
    vec![
        Ran::part(
            "drc.pairs",
            !spec.diff_pairs.is_empty(),
            n(judged.pairs),
            "diff_pairs",
        ),
        Ran::part("drc.power", spec.power.is_some(), n(judged.loops), "power"),
        // `Stack::of`'s `imus` are exactly the SPI devices that declare an
        // orientation (`aethelgard_eda::schematic::seats`), so a count of 0
        // is a specification that declares none (`RUL-16`: the CLI does not
        // read the specification's device list).
        Ran::part(
            "drc.orientation",
            n(judged.seats) > 0,
            n(judged.seats),
            "spi_devices[].orientation",
        ),
        Ran::part(
            "drc.outline",
            spec.board.max_outline_um.is_some(),
            n(judged.outline),
            "board.max_outline_um",
        ),
    ]
    .into_iter()
    // `AET-WO-4411`: a row only where a module is declared, so no verdict on
    // a board without one moves (`INV-08`).
    .chain(
        (!spec.declared_radio_modules().is_empty())
            .then(|| Ran::part("drc.radio", true, n(judged.radio), "radio_modules")),
    )
    .collect()
}

/// An outline's `(start, end)` corners, in nm.
type Corners = ((i64, i64), (i64, i64));

/// The board's outline: its one `Edge.Cuts` `gr_rect`, as `(start, end)`
/// in nm, read from the strict tree alone; anything else on `Edge.Cuts` is
/// `unreadable`'s refusal ([`outline_judged`], [`radio_judged`]).
fn edge_rect(
    tree: &aethelgard_eda::strict::Tree,
    unreadable: &dyn Fn(String) -> run::Stop,
) -> Result<Corners, run::Stop> {
    use aethelgard_eda::strict;
    // Every top-level graphic on `Edge.Cuts`, by `layer` or `layers` (the
    // strict reader takes either), of any shape: one `gr_rect` and nothing
    // else, or the extent is not that rectangle's (adversarial review 3).
    let mut edges = Vec::new();
    for item in tree.root().lists() {
        let Some(head) = item.head().filter(|h| h.starts_with("gr_")) else {
            continue;
        };
        for key in ["layer", "layers"] {
            let named = item.one(key).map_err(|e| unreadable(e.to_string()))?;
            if named.is_some_and(|l| l.texts().any(|t| t == "Edge.Cuts")) {
                edges.push((head, item.clone()));
                break;
            }
        }
    }
    let [("gr_rect", edge)] = edges.as_slice() else {
        let found: Vec<String> = edges.iter().map(|(h, _)| format!("`{h}`")).collect();
        return Err(unreadable(format!(
            "it must be one `Edge.Cuts` `gr_rect` and nothing else on `Edge.Cuts`, and the board has {}{}",
            edges.len(),
            if found.is_empty() {
                String::new()
            } else {
                format!(": {}", found.join(", "))
            }
        )));
    };
    let corner = |head: &str| {
        let node = edge
            .one(head)
            .map_err(|e| unreadable(e.to_string()))?
            .ok_or_else(|| unreadable(format!("the outline has no `{head}`")))?;
        match (strict::number(&node, 1), strict::number(&node, 2)) {
            (Some(x), Some(y)) => Ok((x, y)),
            _ => Err(unreadable(format!(
                "the outline's `{head}` is not two numbers"
            ))),
        }
    };
    Ok((corner("start")?, corner("end")?))
}

/// `AET-WO-4411`: each radio module on the board `check drc --spec` reads,
/// judged from its radio parts row, never from its footprint's own zones
/// (`INV-07`):
/// - the footprint at the reference is the row's, unturned
///   (`RadioFootprintWrong`);
/// - its U0TXD pad carries the port's RX net and its U0RXD pad the port's
///   TX net (`RadioUartMiswired`); KiCad's parity holds the pads' nets to
///   the schematic's, which the emitter draws from the solved port;
/// - the antenna area, with the row's clearance beside it and beyond it
///   (HDG-C3 Figure 21), meets no part of the outline: the antenna
///   overhangs the board's edge (`RadioAntennaOnBoard`, ruled D2).
///
/// `Some(n)` for `n` modules judged, `None` for none.
fn radio_judged(
    tree: &aethelgard_eda::strict::Tree,
    spec: &Specification,
) -> Result<Option<usize>, run::Stop> {
    use aethelgard_eda::strict;
    let modules = spec.declared_radio_modules();
    if modules.is_empty() {
        return Ok(None);
    }
    let stop = |kind: &'static str, id: &str, message: String| run::Stop {
        code: EXIT_UNREADABLE,
        kind,
        id: Some(id.to_owned()),
        message,
    };
    let unreadable = |why: String| run::Stop {
        code: EXIT_UNREADABLE,
        kind: "BoardUnreadable",
        id: None,
        message: format!("a radio module is declared, so the board's outline is judged: {why}"),
    };
    let ((ox0, oy0), (ox1, oy1)) = edge_rect(tree, &unreadable)?;
    let (ox0, ox1, oy0, oy1) = (ox0.min(ox1), ox0.max(ox1), oy0.min(oy1), oy0.max(oy1));
    let table = aethelgard_ir::radio::table().map_err(|e| unreadable(e.to_string()))?;
    for m in modules {
        let r = m.reference.as_str();
        let row = table
            .get(&m.part)
            .ok_or_else(|| unreadable(format!("`{}` has no radio parts row", m.part)))?;
        let port = spec
            .serial_ports
            .iter()
            .find(|p| p.label == m.serial_port)
            .ok_or_else(|| unreadable(format!("no serial port `{}`", m.serial_port)))?;
        // The footprint whose Reference is the module's.
        let mut found = Vec::new();
        for fp in tree
            .root()
            .lists()
            .filter(|i| i.head() == Some("footprint"))
        {
            let reference = fp
                .field("Reference")
                .map_err(|e| unreadable(e.to_string()))?;
            if reference == Some(r) {
                found.push(fp);
            }
        }
        let [fp] = found.as_slice() else {
            return Err(stop(
                "RadioFootprintWrong",
                r,
                format!(
                    "the board has {} footprints with reference `{r}`, not one",
                    found.len()
                ),
            ));
        };
        let at = fp
            .one("at")
            .map_err(|e| unreadable(e.to_string()))?
            .ok_or_else(|| unreadable(format!("`{r}` has no `at`")))?;
        let turned = strict::number(&at, 3).unwrap_or(0);
        if fp.arg(1) != Some(row.footprint.as_str()) || turned != 0 {
            return Err(stop(
                "RadioFootprintWrong",
                r,
                format!(
                    "`{r}` is `{}` at {} degrees, and its row is `{}`, unturned",
                    fp.arg(1).unwrap_or(""),
                    turned / 1_000_000,
                    row.footprint
                ),
            ));
        }
        let (Some(x), Some(y)) = (strict::number(&at, 1), strict::number(&at, 2)) else {
            return Err(unreadable(format!("`{r}`'s `at` is not two numbers")));
        };
        // Its UART pads, by the nets KiCad's parity holds to the schematic.
        // Each pad once, and its one net (the strict reader's `one` refuses
        // a repeat).
        let net_of = |pad: &str| -> Result<Option<String>, run::Stop> {
            let pads: Vec<_> = fp.all("pad").filter(|p| p.arg(1) == Some(pad)).collect();
            let [p] = pads.as_slice() else {
                return Err(unreadable(format!("`{r}` has {} pads `{pad}`", pads.len())));
            };
            Ok(p.one("net")
                .map_err(|e| unreadable(e.to_string()))?
                .and_then(|n| n.arg(1).map(str::to_owned)))
        };
        // through a UART crossing, the crossing's B side (`AET-WO-4411` (c1))
        let (txd, rxd) = aethelgard_ir::power::module_uart_nets(spec, port);
        for (pad, want, line) in [
            (&row.uart.tx_number, &txd, "U0TXD"),
            (&row.uart.rx_number, &rxd, "U0RXD"),
        ] {
            let label = format!("/{}", aethelgard_eda::pcb::escape(want));
            let got = net_of(pad)?;
            if got.as_deref() != Some(label.as_str()) {
                return Err(stop(
                    "RadioUartMiswired",
                    r,
                    format!(
                        "`{r}` pad {pad} ({line}) is on {}, and port `{}` needs it on `{want}` ({})",
                        got.map_or("no net".to_owned(), |g| format!("`{g}`")),
                        port.label,
                        table.cite(&row.uart.at)
                    ),
                ));
            }
        }
        // The antenna area and its clearance, in board nm.
        let a = row.antenna.area_um;
        let c = row.antenna.clearance_um;
        let edge = y + a.y1 * 1000;
        let (cx0, cx1, cy0, cy1) = (
            x + (a.x0 - c) * 1000,
            x + (a.x1 + c) * 1000,
            y + (a.y0 - c) * 1000,
            edge,
        );
        if cx0 < ox1 && ox0 < cx1 && cy0 < oy1 && oy0 < cy1 {
            let mm = |nm: i64| format!("{:.3}", nm as f64 / 1e6);
            return Err(stop(
                "RadioAntennaOnBoard",
                r,
                format!(
                    "`{r}`'s antenna area and its {} mm clearance ({} to {} x {} to {} mm) meet the outline ({} to {} x {} to {} mm): the antenna must overhang the board's edge, with no board beside or beyond it ({}; {})",
                    c / 1000,
                    mm(cx0),
                    mm(cx1),
                    mm(cy0),
                    mm(cy1),
                    mm(ox0),
                    mm(ox1),
                    mm(oy0),
                    mm(oy1),
                    table.cite(&row.antenna.clearance_at),
                    table.cite(&row.antenna.placement_at)
                ),
            ));
        }
        // At the corner Espressif marks (HDG-C3 Figure 19 position 3, the
        // feed point on the right, datasheet Figure 10-1): the antenna edge
        // on the board's top edge (one snap, 0.05 mm, either way), and the
        // body's feed side within the row's bound of the right edge.
        let feed = ox1 - (x + a.x1 * 1000);
        if (oy0 - edge).abs() > 50_000 || feed < 0 || feed > row.antenna.feed_edge_max_um * 1000 {
            return Err(stop(
                "RadioNotAtCorner",
                r,
                format!(
                    "`{r}` is not at the top-right corner: its antenna edge is {} mm from the board's top edge, and its feed side {} mm from the right edge, at most {} ({}; {})",
                    (oy0 - edge) as f64 / 1e6,
                    feed as f64 / 1e6,
                    row.antenna.feed_edge_max_um as f64 / 1e3,
                    table.cite(&row.antenna.feed_at),
                    table.cite(&row.antenna.placement_at)
                ),
            ));
        }
    }
    Ok(Some(modules.len()))
}

/// `AET-WO-1610` (3), D3 as ruled: a declared `board.max_outline_um` judged
/// on the board `check drc` reads, not only at `validate` and `emit`. The
/// outline is the board's one `Edge.Cuts` `gr_rect`, read from the strict
/// tree alone (no wider reader, so `check drc` gains no refusal but this
/// one's), and compared as the placer compares its own outline (`aethelgard_eda`
/// `pcb.rs`, `OutlineUnreachable`): its width against the bound's width and
/// its height against the bound's height. `Some(1)` when judged and held,
/// `None` with no bound; a board wider or taller is refused
/// `OutlineExceedsBound`, and one with no single such rectangle
/// `BoardUnreadable`.
fn outline_judged(
    tree: &aethelgard_eda::strict::Tree,
    spec: &Specification,
) -> Result<Option<usize>, run::Stop> {
    let Some(bound) = spec.board.max_outline_um else {
        return Ok(None);
    };
    let stop = |kind: &'static str, message: String| run::Stop {
        code: EXIT_UNREADABLE,
        kind,
        id: None,
        message,
    };
    let unreadable = |why: String| {
        stop(
            "BoardUnreadable",
            format!("board.max_outline_um is declared, so the board's outline is judged: {why}"),
        )
    };
    let ((x0, y0), (x1, y1)) = edge_rect(tree, &unreadable)?;
    let (w, h) = (x1.abs_diff(x0), y1.abs_diff(y0));
    let (bw, bh) = (
        u64::from(bound.width) * 1000,
        u64::from(bound.height) * 1000,
    );
    if w > bw || h > bh {
        let mm = |nm: u64| format!("{:.3}", nm as f64 / 1e6);
        return Err(stop(
            "OutlineExceedsBound",
            format!(
                "the board's `Edge.Cuts` outline is {} x {} mm, and board.max_outline_um is {} x {} mm: over by {} x {} mm",
                mm(w),
                mm(h),
                mm(bw),
                mm(bh),
                mm(w.saturating_sub(bw)),
                mm(h.saturating_sub(bh)),
            ),
        ));
    }
    Ok(Some(1))
}

/// A generated `simulate`'s part (`AET-WO-1609`, ruled D3): the HSE clock
/// rule ([`aethelgard_twin::hse::clock_rule`]), set only for a topology with
/// an HSE, so `mcu.hse` turns it on, and judged, once, only after the boot
/// word, as `renode::judge` reads the clock's accesses then. `booted` is
/// `None` when the run's end was never read (it ended at a bound).
fn simulate_parts(clock: bool, booted: Option<bool>) -> Vec<verdict::Ran> {
    use verdict::Ran;
    vec![match (clock, booted) {
        (false, _) => Ran::off("simulate.hse_clock", "mcu.hse"),
        (true, Some(true)) => Ran::judged("simulate.hse_clock", 1),
        (true, Some(false)) => Ran::not_reached(
            "simulate.hse_clock",
            "the firmware never wrote its boot word",
        ),
        (true, None) => Ran::not_reached(
            "simulate.hse_clock",
            "the run ended at a bound, so its end was never read",
        ),
    }]
}

/// Asks the tool its version, in the same sandbox as the judging run. A tool
/// that will not say is unusable (exit 4).
fn version(inv: run::Invocation<'_>) -> Result<String, run::Stop> {
    let name = inv.tool.name;
    version_of(name, &inv.run()?)
}

/// The first line of a tool's `--version` output, which must have exited 0.
fn version_of(name: &str, out: &run::Output) -> Result<String, run::Stop> {
    match (&out.ended, out.first_line()) {
        (run::Ended::Code(0), Some(v)) => Ok(v),
        (ended, _) => Err(run::Stop::unusable(
            name,
            format!("`{name}` did not report a version ({ended:?})"),
        )),
    }
}

fn check_kicad(
    check: kicad::Check,
    path: &Path,
    spec: Option<&Path>,
    schematic: Option<&Path>,
) -> Result<verdict::Verdict, run::Stop> {
    let original = input::file_check(path)?;
    let mut declared = None;
    let mut read_spec_value = None;
    let (rules, spec_sha256) = match spec {
        Some(file) => {
            let (spec, sha256) = read_spec(Some(file)).map_err(stop_of)?;
            let stack = aethelgard_eda::stack::Stack::of(&spec).map_err(undeclared)?;
            let rules = aethelgard_eda::rules::Rules::from_stack(&stack);
            declared = Some(stack);
            read_spec_value = Some((spec.clone(), sha256.clone()));
            (rules, Some(sha256))
        }
        None => (aethelgard_eda::rules::Rules::kicad_default(), None),
    };
    // The copy is scanned and prepared before the tool is looked for, so a
    // board carrying its own rules is refused whatever is installed, and the
    // bytes judged are the bytes scanned.
    let scratch = Scratch::new()?;
    let input = input::file(&original, &scratch.tool.join(check.copy_name()))?;
    if matches!(check, kicad::Check::Erc) {
        kicad::refuse_sheets(&input.copy)?;
    }
    let board = kicad::prepare(check, &input.copy, &scratch.tool, &rules)?;
    // With `--spec` the board is judged against the declared board before
    // KiCad runs (`AET-WO-4100`): its copper layers, planes, thickness and
    // vias, by name, never by the board's own claims (`RUL-03`).
    let mut pairs = None;
    let mut judged = DrcJudged::default();
    if let (Some(stack), Some(tree)) = (&declared, &board) {
        aethelgard_eda::route::declared(tree, stack).map_err(|d| run::Stop {
            code: EXIT_UNREADABLE,
            kind: d.kind,
            id: None,
            message: d.message,
        })?;
        // `declared` judged every declared IMU's seat (`AET-WO-1610` D2).
        judged.seats = Some(stack.imus.len());
        if let Some((spec, _)) = &read_spec_value {
            judged.outline = outline_judged(tree, spec)?;
            judged.radio = radio_judged(tree, spec)?;
        }
        // Declared coupled pairs are judged on the board's copper, read and
        // joined by geometry first (`AET-WO-1308` §1.3): KiCad has no rule
        // for a pair it cannot recognise by name. Extraction's allowlist runs
        // first, so copper the pair judge does not read (an arc, a stray
        // shape) is refused as `extract` refuses it (`AET-WO-3303` §1.3).
        if !stack.pairs.is_empty() {
            let read = aethelgard_eda::extract::read_tree(tree, stack).map_err(|r| run::Stop {
                code: EXIT_UNREADABLE,
                kind: r.kind,
                id: r.id,
                message: r.message,
            })?;
            let reports =
                aethelgard_eda::route::pairs(&read.board, &read.routed).map_err(|message| {
                    run::Stop {
                        code: EXIT_UNREADABLE,
                        kind: "PairNotCoupled",
                        id: None,
                        message,
                    }
                })?;
            pairs = Some(reports.into_iter().map(verdict::PairRecord::from).collect());
        }
    }
    // A power tree's layout rules, judged from the same board (`AET-WO-4300d2`).
    let mut power = None;
    let mut power_findings = Vec::new();
    if let (Some(stack), Some(tree), Some((spec, sha256))) = (&declared, &board, &read_spec_value)
        && spec.power.is_some()
    {
        let (record, findings) = power_gate(spec, sha256, stack, tree)?;
        power = Some(record);
        power_findings = findings;
    }
    // KiCad's parity check reads the schematic named like the board, beside
    // it; the copy is scanned like the board before any tool runs, and the
    // board is judged on the strict reading `prepare` made of it.
    let schematic = match (schematic, &board) {
        (Some(path), Some(board)) => {
            let copy = input::file(path, &scratch.tool.join(kicad::Check::Erc.copy_name()))?;
            kicad::prepare_parity(board, &copy.copy)?;
            Some(copy)
        }
        _ => None,
    };
    // `AET-WO-4427` (a), ruled (C) 2026-12-26T19:00Z: a board whose copper
    // carries stitch vias (`route::connectivity`) is saved after KiCad's
    // refill, in this check's own scratch copy, and each stitch's `F.Cu`
    // join is judged on that fill (`fill::unjoined`): credited only as
    // measured, and refused by name where it is missing. The input is never
    // saved (`RUL-03`); a board with no stitch runs as before.
    // On a board whose sense branches derive an `F.Cu` keep-out, a board the
    // via judge refuses is refused here too, by its reason: its stitches
    // cannot be judged (`extract` refuses it alike). belt-and-suspenders:
    // no board reaches this refusal first. Sense branches are declared only
    // with a power tree, so `power_gate` has already run this same
    // `route::connectivity` on the board and refused it by this kind; this
    // call holds the stitches `check drc` judges to the judge's own, should
    // `power_gate`'s order or reach ever change.
    let stitches = match (&declared, &board) {
        (Some(stack), Some(tree)) if matches!(check, kicad::Check::Drc) => {
            match aethelgard_eda::route::read(tree, stack) {
                Ok((b, r))
                    if aethelgard_eda::route::sense::rects(&b, &r)
                        .iter()
                        .any(|(_, l, _)| *l == aethelgard_eda::route::Layer::F) =>
                {
                    aethelgard_eda::route::connectivity(&b, &r).map_err(|message| run::Stop {
                        code: EXIT_UNREADABLE,
                        kind: "NetLabelsDisagree",
                        id: None,
                        message,
                    })?
                }
                _ => Vec::new(),
            }
        }
        _ => Vec::new(),
    };
    // Every fill read back must be KiCad's own: a stitched board whose copy
    // already carries a fill is refused before KiCad runs, so a save KiCad
    // did not make leaves no fill to credit.
    if !stitches.is_empty() {
        let filled = run::tool_file(&scratch.tool, &input.copy, MAX_INPUT_BYTES)
            .map_err(|e| e.to_string())
            .and_then(|b| String::from_utf8(b).map_err(|_| "not UTF-8".to_owned()))
            .and_then(|t| aethelgard_eda::saved::zones(&t))
            .map(|zones| zones.iter().map(|z| z.fills.len()).sum::<usize>());
        if filled != Ok(0) {
            return Err(run::Stop {
                code: EXIT_UNREADABLE,
                kind: "BoardFilled",
                id: None,
                message: format!(
                    "the board has stitch vias and carries a fill ({}): a stitch's F.Cu join is credited only from KiCad's own fill, so the board is checked unfilled",
                    filled.map_or_else(|e| e, |n| format!("{n} filled polygon(s)"))
                ),
            });
        }
    }
    let held = if stitches.is_empty() {
        None
    } else {
        Some(
            run::Writable::open(&scratch.tool, Path::new(&check.copy_name()))
                .map_err(|e| run::Stop::sandbox("uid", e))?,
        )
    };
    let tool = run::Tool::find("kicad-cli")?;
    let invocation = |args: Vec<OsString>, status: &str| run::Invocation {
        tool: &tool,
        args,
        env: Vec::new(),
        workdir: &scratch.tool,
        cwd: scratch.tool.clone(),
        status: scratch.root.join(status),
        read_only: tool.dirs(),
        read_write: Vec::new(),
        writable: held.iter().collect(),
    };
    let version = version(invocation(run::args(["version"]), "status-version"))?;
    let report = scratch.tool.join("report.json");
    let [noun, verb] = check.verb();
    let mut args = run::args([noun, verb, "--exit-code-violations", "--format", "json"]);
    // Zones are emitted unfilled; KiCad fills them in memory to judge, and
    // the board is never saved, because its saved fills are not
    // deterministic (`RUL-03` as amended 2026-11-08).
    if matches!(check, kicad::Check::Drc) {
        args.push("--refill-zones".into());
    }
    if held.is_some() {
        args.push("--save-board".into());
    }
    if schematic.is_some() {
        args.push("--schematic-parity".into());
    }
    args.push("-o".into());
    args.push(report.clone().into_os_string());
    args.push(input.copy.clone().into_os_string());
    let out = invocation(args, "status-run").run()?;
    let code = out.code("kicad-cli")?;
    let mut findings = kicad::judge(check, code, &scratch.tool, &report, &version)?;
    findings.extend(power_findings);
    if held.is_some() {
        let bytes = run::tool_output(
            "kicad-cli",
            "saved board",
            &scratch.tool,
            &input.copy,
            MAX_INPUT_BYTES,
        )?;
        let saved = String::from_utf8(bytes)
            .map_err(|_| "the saved board is not UTF-8".to_owned())
            .and_then(|t| aethelgard_eda::saved::zones(&t))
            .map_err(|e| run::Stop::tool_error("kicad-cli", format!("the saved board: {e}")))?;
        if let Some(tree) = &board {
            aethelgard_eda::fill::zones(tree)
                .and_then(|zones| aethelgard_eda::fill::matched(&zones, &saved, "check drc"))
                .map_err(|e| run::Stop::tool_error("kicad-cli", e))?;
        }
        findings.extend(
            aethelgard_eda::fill::unjoined(&saved, &stitches)
                .into_iter()
                .map(|message| verdict::Finding {
                    kind: "StitchNotJoined".to_owned(),
                    severity: "error".to_owned(),
                    message,
                    location: Vec::new(),
                }),
        );
    }
    let mut v = verdict::Verdict::new(
        check.name(),
        &input,
        &tool,
        version,
        code,
        out.sandbox,
        findings,
    );
    v.included_severities = Some(&kicad::SEVERITIES);
    if matches!(check, kicad::Check::Drc) {
        v.rules = Some(rules.source.name());
        // `AET-WO-1607` (6): the banner of the specification `--spec` names.
        v.lifecycle = read_spec_value
            .as_ref()
            .map(|(spec, _)| spec.lifecycle_banner().unwrap_or_default())
            .unwrap_or_default();
        v.specification_sha256 = spec_sha256;
        judged.pairs = pairs.as_ref().map(Vec::len);
        judged.loops = power.as_ref().map(|p| p.loops.len());
        v.ran = drc_parts(read_spec_value.as_ref().map(|(spec, _)| spec), &judged);
        v.pairs = pairs;
        v.power = power;
        v.schematic = schematic.map(|s| verdict::InputReport {
            path: s.original.display().to_string(),
            sha256: s.sha256,
        });
    }
    Ok(v)
}

/// `check support` (`AET-WO-4300g` §1.5): the schematic is copied, refused
/// unless flat, and KiCad exports its netlist in the sandbox; the netlist is
/// read strictly and judged by `aethelgard_eda::support` against the MCU's row
/// and the specification, with the board read strictly for where each pad
/// sits. A finding fails the check; a file the gate cannot read is refused.
fn check_support(
    schematic: &Path,
    board: &Path,
    spec: &Path,
) -> Result<verdict::Verdict, run::Stop> {
    let (spec, sha256) = read_spec(Some(spec)).map_err(stop_of)?;
    let unreadable = |kind: &'static str| {
        move |message: String| run::Stop {
            code: EXIT_UNREADABLE,
            kind,
            id: None,
            message,
        }
    };
    let scratch = Scratch::new()?;
    let input = input::file(schematic, &scratch.tool.join(kicad::Check::Erc.copy_name()))?;
    kicad::refuse_sheets(&input.copy)?;
    kicad::prepare(
        kicad::Check::Erc,
        &input.copy,
        &scratch.tool,
        &aethelgard_eda::rules::Rules::kicad_default(),
    )?;
    let board = input::file(board, &scratch.root.join("board.kicad_pcb"))?;
    let text = fs::read(&board.copy)
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .ok_or_else(|| unreadable("MalformedBoard")("the board is not UTF-8".to_owned()))?;
    let tree = aethelgard_eda::board::read(&text).map_err(|r| run::Stop {
        code: EXIT_UNREADABLE,
        kind: r.kind(),
        id: r.id().map(str::to_owned),
        message: r.to_string(),
    })?;
    let stack = aethelgard_eda::stack::Stack::of(&spec).map_err(undeclared)?;
    let (placed, _) =
        aethelgard_eda::route::read(&tree, &stack).map_err(unreadable("BoardUnreadable"))?;
    let tool = run::Tool::find("kicad-cli")?;
    let invocation = |args: Vec<OsString>, status: &str| run::Invocation {
        tool: &tool,
        args,
        env: Vec::new(),
        workdir: &scratch.tool,
        cwd: scratch.tool.clone(),
        status: scratch.root.join(status),
        read_only: tool.dirs(),
        read_write: Vec::new(),
        writable: Vec::new(),
    };
    let version = version(invocation(run::args(["version"]), "status-version"))?;
    let net = scratch.tool.join("input.net");
    let mut args = run::args(["sch", "export", "netlist", "--format", "kicadsexpr", "-o"]);
    args.push(net.clone().into_os_string());
    args.push(input.copy.clone().into_os_string());
    let out = invocation(args, "status-run").run()?;
    let code = out.code("kicad-cli")?;
    if code != 0 {
        return Err(run::Stop::tool_error(
            "kicad-cli",
            format!("kicad-cli sch export netlist exited {code}"),
        ));
    }
    // S2x (`AET-WO-4419`): the tool chose what sits at this name.
    let netlist = run::tool_output(
        "kicad-cli",
        "exported netlist",
        &scratch.tool,
        &net,
        run::MAX_CAPTURE as u64,
    )?;
    let netlist = String::from_utf8(netlist).map_err(|_| {
        run::Stop::tool_error("kicad-cli", "the exported netlist is not UTF-8".to_owned())
    })?;
    let tree = aethelgard_eda::strict::netlist(&netlist).map_err(|r| run::Stop {
        code: EXIT_UNREADABLE,
        kind: r.kind(),
        id: r.id().map(str::to_owned),
        message: r.to_string(),
    })?;
    let netlist =
        aethelgard_eda::support::netlist(&tree).map_err(unreadable("MalformedNetlist"))?;
    let record =
        aethelgard_eda::support::judge(&spec, &netlist, &placed).map_err(|m| run::Stop {
            code: EXIT_INVALID_SPEC,
            kind: "SupportUnjudgeable",
            id: None,
            message: m,
        })?;
    let findings = record
        .findings
        .iter()
        .map(|f| verdict::Finding {
            kind: f.kind.to_owned(),
            severity: "error".to_owned(),
            message: f.message.clone(),
            location: Vec::new(),
        })
        .collect();
    let mut v = verdict::Verdict::new(
        "support",
        &input,
        &tool,
        version,
        code,
        out.sandbox,
        findings,
    );
    v.lifecycle = spec.lifecycle_banner().unwrap_or_default();
    v.specification_sha256 = Some(sha256);
    v.support = Some(verdict::SupportRecord::from((
        record,
        verdict::InputReport {
            path: board.original.display().to_string(),
            sha256: board.sha256,
        },
    )));
    Ok(v)
}

/// `check drc --spec` on a specification with a power tree (`AET-WO-4300d2`
/// §1.3-§1.4): the board read and its labels proved by copper, each loop rule
/// measured, each domain's source and return pad on its net (`K5`), each
/// class named with its width, and every rule the board cannot show named.
/// A rule the board breaks is a finding; a board the rules cannot be read
/// from is refused.
fn power_gate(
    spec: &Specification,
    sha256: &str,
    stack: &aethelgard_eda::stack::Stack,
    tree: &aethelgard_eda::strict::Tree,
) -> Result<(verdict::PowerRecord, Vec<verdict::Finding>), run::Stop> {
    use aethelgard_eda::{loops, route};
    let stop = |code: u8, kind: &'static str| {
        move |message: String| run::Stop {
            code,
            kind,
            id: None,
            message,
        }
    };
    let table = mcu_pin_table(&spec.mcu.part).map_err(stop_of)?;
    let solved = aethelgard_ir::solve(spec, &table, sha256)
        .map_err(|e| stop(EXIT_INVALID_SPEC, e.kind())(e.to_string()))?;
    let rules = loops::rules(spec, &solved, &table)
        .map_err(|e| stop(EXIT_INVALID_SPEC, e.kind())(e.to_string()))?;
    let (b, r) = route::read(tree, stack).map_err(stop(EXIT_UNREADABLE, "BoardUnreadable"))?;
    route::connectivity(&b, &r).map_err(stop(EXIT_UNREADABLE, "NetLabelsDisagree"))?;
    // Each buck's thermal array against its rule (count, size, sites) and each
    // through-hole pad's join, as declared (`1309` D1, D2; §1.5): KiCad's
    // `thermal_*` rule bounds a via's size and drill, not the array (adversarial
    // pass A1).
    route::check(&b, &r).map_err(stop(EXIT_UNREADABLE, "ClearanceViolated"))?;
    let records = loops::judge(&b, &rules).map_err(stop(EXIT_UNREADABLE, "LoopPartMissing"))?;
    let finding = |kind: &str, message: String| verdict::Finding {
        kind: kind.to_owned(),
        severity: "error".to_owned(),
        message,
        location: Vec::new(),
    };
    let mut findings = Vec::new();
    if let Err(m) = loops::source_pads(&b, &solved, spec) {
        findings.push(finding("source_pad", m));
    }
    for l in records.iter().filter(|l| l.verdict == "fail") {
        let worst = l.pads.iter().map(|g| g.gap_um).max().unwrap_or(0);
        findings.push(finding(
            "loop_rule",
            format!(
                "{} is {worst} um from {} (pads {}), over the {} um bound: {}",
                l.part,
                l.ic,
                l.pads
                    .iter()
                    .map(|g| format!("{} to {}", g.pad, g.pin))
                    .collect::<Vec<_>>()
                    .join(", "),
                l.bound_um,
                l.rule
            ),
        ));
    }
    let classes = stack
        .classes
        .iter()
        .map(|c| verdict::ClassRecord {
            name: c.name.clone(),
            width_um: c.rule.width_nm / 1000,
            via_um: c
                .via_declared
                .then_some((c.rule.via_nm / 1000, c.rule.drill_nm / 1000)),
            nets: c.nets.clone(),
        })
        .collect();
    Ok((
        verdict::PowerRecord {
            loops: records.into_iter().map(verdict::LoopRecord::from).collect(),
            classes,
            conditions: loops::conditions(spec),
        },
        findings,
    ))
}

/// The board crate `generate` writes for the specification in `file`, its
/// paths relative to the crate, and the specification's lifecycle banner;
/// every refusal as a `Stop`, with `solve`'s and `generate`'s kinds and codes.
/// The crate is generated alone ([`aethelgard_cli::generate::board_tree`]):
/// the schematic and the routed board are neither drawn nor judged here
/// (`AET-WO-1919` (1) (G)).
type GeneratedBoard = (std::collections::BTreeMap<String, String>, Vec<String>);

fn generated_board(file: &Path) -> Result<GeneratedBoard, run::Stop> {
    let (spec, sha256) = read_spec(Some(file)).map_err(stop_of)?;
    let invalid = |kind: &'static str, id: Option<&str>, message: String| run::Stop {
        code: EXIT_INVALID_SPEC,
        kind,
        id: id.map(str::to_owned),
        message,
    };
    let table = mcu_pin_table(&spec.mcu.part).map_err(stop_of)?;
    let topology = aethelgard_ir::solve(&spec, &table, &sha256)
        .map_err(|err| invalid(err.kind(), err.id(), err.to_string()))?;
    let files = aethelgard_cli::generate::board_tree(&spec, &topology, &table).map_err(|err| {
        run::Stop {
            code: if err.internal() {
                EXIT_INTERNAL
            } else {
                EXIT_INVALID_SPEC
            },
            kind: err.kind(),
            id: err.id().map(str::to_owned),
            message: err.to_string(),
        }
    })?;
    Ok((
        tree::subtree(&files, &format!("{}/", aethelgard_cli::generate::BOARD_DIR)),
        spec.lifecycle_banner().unwrap_or_default(),
    ))
}

/// `generated` when the crate copied at `copy` is byte for byte `generated`
/// (every file, none missing and none extra); `supplied` otherwise, and
/// always without `--spec` (`AET-WO-3301` §1.4). The whole crate, not only
/// `src/proofs.rs`: a harness file that matches while the code it proves was
/// rewired is not the generated harness.
fn provenance(
    copy: &Path,
    generated: Option<&std::collections::BTreeMap<String, String>>,
) -> Result<&'static str, run::Stop> {
    Ok(match generated {
        Some(board) if tree::diff(copy, board, &[])?.is_empty() => "generated",
        _ => "supplied",
    })
}

/// What `prove` runs Kani with: cargo, `cargo-kani`, the variables they read
/// and the directories they may read, `target` their target directory. One
/// definition, which `doctor`'s version probe shares (`AET-WO-1604` §1.1).
struct KaniToolchain {
    cargo: run::Tool,
    cargo_kani: run::Tool,
    env: Vec<(&'static str, OsString)>,
    read_only: Vec<PathBuf>,
}

fn kani_toolchain(target: &Path) -> Result<KaniToolchain, run::Stop> {
    let cargo = run::Tool::find("cargo")?;
    let cargo_kani = run::Tool::find("cargo-kani")?;
    let kani_home = run::required_var("KANI_HOME", true)?;
    let rustup_home = run::required_var("RUSTUP_HOME", true)?;
    let path_var = run::required_var("PATH", false)?;
    let mut read_only = cargo.dirs();
    read_only.extend(cargo_kani.dirs());
    read_only.push(PathBuf::from(&kani_home));
    read_only.push(PathBuf::from(&rustup_home));
    let env = vec![
        ("KANI_HOME", kani_home),
        ("RUSTUP_HOME", rustup_home),
        ("PATH", path_var),
        ("CARGO_TARGET_DIR", target.to_path_buf().into_os_string()),
    ];
    Ok(KaniToolchain {
        cargo,
        cargo_kani,
        env,
        read_only,
    })
}

fn prove(
    crate_dir: &Path,
    harness: &str,
    spec: Option<&Path>,
) -> Result<verdict::Verdict, run::Stop> {
    input::dir_check(crate_dir)?;
    // A --spec that cannot be generated, and a crate the pre-flight refuses
    // (`AET-WO-1603` §1.2), are refused before any tool is looked for.
    let (generated, lifecycle) = spec.map(generated_board).transpose()?.unzip();
    let scratch = Scratch::new()?;
    let input = input::crate_dir(crate_dir, &scratch.tool.join("crate"))?;
    firmware::preflight(&input.copy, &input.copy)?;
    let KaniToolchain {
        cargo,
        cargo_kani,
        env,
        read_only,
    } = kani_toolchain(&scratch.tool.join("target"))?;
    // The copy, as copied and before Kani touches it, against the generated
    // crate: every file, none missing and none extra (`AET-WO-3301` §1.4).
    let provenance = provenance(&input.copy, generated.as_ref())?;
    // Cargo writes the Cargo.lock a crate without one needs into the crate's
    // root, so as root that one directory takes new files from the tool uid;
    // nothing in it can be changed (AET-WO-1601 adversarial F4a).
    if rustix::process::geteuid().is_root() {
        run::add_only(&input.copy).map_err(|e| {
            run::Stop::sandbox("uid", format!("cannot open the crate to its lockfile: {e}"))
        })?;
    }
    let invocation = |args: Vec<OsString>, cwd: &Path, status: &str| run::Invocation {
        tool: &cargo,
        args,
        env: env.clone(),
        workdir: &scratch.tool,
        cwd: cwd.to_path_buf(),
        status: scratch.root.join(status),
        read_only: read_only.clone(),
        // Cargo starts its own children with stdin from /dev/null, which
        // every tool may read and write (`run::confine`).
        read_write: Vec::new(),
        writable: Vec::new(),
    };
    let version = version(invocation(
        run::args(["kani", "--version"]),
        &scratch.tool,
        "status-version",
    ))?;
    let mut run_args = run::args(["kani", "--harness"]);
    run_args.push(harness.into());
    // A path names exactly one harness only with --exact, because --harness
    // alone matches substrings; a bare name is checked against what ran.
    if harness.contains("::") {
        run_args.push("--exact".into());
    }
    let out = invocation(run_args, &input.copy, "status-run").run()?;
    let code = out.code("cargo-kani")?;
    let findings = kani::judge(code, &out, harness)?;
    let mut v = verdict::Verdict::new(
        "prove",
        &input,
        &cargo_kani,
        version,
        code,
        out.sandbox,
        findings,
    );
    v.lifecycle = lifecycle.unwrap_or_default();
    v.harness = Some(harness.to_owned());
    v.harness_provenance = Some(provenance);
    v.cover_count = Some(kani::cover_count(&out));
    Ok(v)
}

/// `simulate --firmware`'s inputs, once `--spec` is solved.
struct Boot {
    firmware: PathBuf,
    topology: aethelgard_ir::SolvedTopology,
    virtual_ns: u64,
    /// The campaign scenario's name and the lines it holds low; `simulate
    /// --firmware` has neither (`AET-WO-2300`).
    scenario: String,
    held: Vec<campaign::HeldLow>,
    /// The SPI devices the scenario leaves absent (`AET-WO-4200` D4).
    absent: std::collections::BTreeSet<String>,
    /// The serial ports the scenario holds open on their RX line
    /// (`AET-WO-2302` D5), by label.
    open: std::collections::BTreeSet<String>,
    /// The motor outputs the scenario holds open (`AET-WO-4310` (5)), by
    /// label: each one's observer is left unconnected.
    motors_open: std::collections::BTreeSet<String>,
    /// A campaign scenario's declared droop (`AET-WO-2301`); `None` otherwise.
    rail: Option<analog::Rail>,
    /// `simulate --foreign` (`AET-WO-4400e` D3): judged by the foreign judge.
    foreign: bool,
    /// What the twin drives and reads of the specification's pin devices,
    /// with the scenario's holds and values (`AET-WO-1211c`).
    pins: aethelgard_twin::pins::Pins,
    /// The reaper's bounds on the boot: [`renode::BOOT_BOUNDS`], except under
    /// `simulate --wall-bound-ms`, a test's hang guard (`AET-WO-1918` (2)),
    /// which the verdict then records. The campaign, and so `verify`, always
    /// sets the constant.
    bounds: run::Bounds,
}

/// A boot ready to run: every input copied and checked, every expectation
/// computed from the topology.
struct Ready {
    firmware: input::Input,
    image_sha256: String,
    executable: Vec<(u64, u64)>,
    self_loops: Vec<u64>,
    vector_table: u32,
    image: aethelgard_twin::boot::Image,
    /// Each motor output's observer, solved values and static check
    /// (`AET-WO-4300a`).
    motors: Vec<renode::Motor>,
    /// Each serial port's expectations and silicon check (`AET-WO-4300b`).
    serial: Vec<renode::Serial>,
    /// The boot's fresh capture directory, inside the tool's own scratch;
    /// `None` without a serial port.
    capture: Option<PathBuf>,
    /// The undisturbed boot's, for a droop with a serial port
    /// (`AET-WO-2305` §1.2); `None` otherwise.
    capture_undisturbed: Option<PathBuf>,
    boot_word: u32,
    specification_sha256: String,
    virtual_ns: u64,
    topology: aethelgard_ir::SolvedTopology,
    scenario: String,
    held: Vec<campaign::HeldLow>,
    /// The SPI devices a campaign scenario leaves absent behind their chip
    /// selects (`AET-WO-4200` D4).
    absent: std::collections::BTreeSet<String>,
    /// The motor outputs the scenario holds open (`AET-WO-4310` (5)).
    motors_open: std::collections::BTreeSet<String>,
    rail: Option<analog::Rail>,
    /// The foreign firmware's memory regions, when judged as one
    /// (`AET-WO-4400e`); `None` for a generated firmware.
    foreign: Option<Vec<(&'static str, aethelgard_twin::boot::Region)>>,
    /// The foreign firmware's loaded flash segments, read back after the run;
    /// empty for a generated firmware.
    flash: Vec<elf::FlashLoad>,
    /// Where the foreign firmware's `AP_HAL::panic` starts, which the judge
    /// hooks (`AET-WO-1609`); `None` for a generated firmware.
    panic: Option<u64>,
    /// Each fault vector's number and handler, which the foreign judge hooks
    /// (`AET-WO-2314`); empty for a generated firmware.
    faults: Vec<(u32, u64)>,
    /// The generated firmware's PWR rule (`AET-WO-4240v` §1.6); `None` for a
    /// foreign firmware, which is never given it.
    pwr: Option<aethelgard_twin::serial::PwrRule>,
    /// The generated firmware's HSE bring-up rule (`AET-WO-4240b` §1.6);
    /// `None` for a board with no HSE and for a foreign firmware.
    clock: Option<aethelgard_twin::hse::ClockRule>,
    /// What the twin drives and reads of the pin devices (`AET-WO-1211c`).
    pins: aethelgard_twin::pins::Pins,
    /// A guarded run's opt-in (`AET-WO-4417`); `None` for a stock run.
    tviburi: Option<Opted>,
}

/// A guarded run's opt-in (`AET-WO-4417`): what the board declares that the
/// guards need, and the restate files a subset leaves out. It is the run's
/// one stock-or-guarded switch, and every guarded step keys off it.
struct Opted {
    board: aethelgard_twin::guard::Board,
    skip: std::collections::BTreeSet<&'static str>,
}

/// A guarded run's opt-in with its bound release; `None` for a stock run.
type Guard<'a> = Option<(&'a Opted, &'a tviburi::Loaded)>;

/// The topology asks for what the twin cannot lower (exit 2), or the
/// vendored header failed its own check (a corrupted build, as for `solve`).
fn twin_stop(err: aethelgard_twin::TwinError) -> run::Stop {
    // A name the header does not define is the topology's fault (adversarial
    // C3); a header that fails its own checks is a corrupted build.
    let code = match err {
        aethelgard_twin::TwinError::Register(
            aethelgard_svd_hal::cmsis::RegisterError::Undefined { .. },
        ) => EXIT_INVALID_SPEC,
        aethelgard_twin::TwinError::Register(_) => EXIT_INTERNAL,
        _ => EXIT_INVALID_SPEC,
    };
    run::Stop {
        code,
        kind: err.kind(),
        id: None,
        message: err.to_string(),
    }
}

/// The PWR rule a boot is judged by (`AET-WO-4240v` §1.6): the generated
/// firmware's, from the topology; none for a foreign firmware, which is
/// never given it.
fn pwr_of(
    foreign: bool,
    topology: &aethelgard_ir::SolvedTopology,
) -> Result<Option<aethelgard_twin::serial::PwrRule>, run::Stop> {
    match foreign {
        true => Ok(None),
        false => aethelgard_twin::serial::pwr_rule(topology)
            .map(Some)
            .map_err(twin_stop),
    }
}

/// Copies and checks a boot's inputs before any tool is looked for: the
/// platform must be exactly the one emitted for the topology (R6, F1), and
/// the firmware must pass the ELF checks (R2).
fn ready(
    platform: &Path,
    boot: Boot,
    scratch: &Scratch,
) -> Result<(input::Input, Ready), run::Stop> {
    // Each clock serves one run kind and never crosses (`AET-WO-4400g`,
    // ruled on PR #229): the solved clock is the generated firmware's, a
    // declared one a foreign firmware's. A foreign run without one is
    // refused first, before any input is read, as `INV-06` refuses a missing
    // fact; a generated run drops a declared one (`AET-WO-4412` D1 (a)).
    if boot.foreign && boot.topology.foreign_clock.is_none() {
        return Err(run::Stop::refused(
            "ForeignClockUndeclared",
            "--foreign needs the firmware's clock declared in the specification (`mcu.foreign_clock`, AET-WO-4400g); without it the twin would build the timers and USARTs at the solved clock, which is the generated firmware's, not this firmware's (INV-06)".to_owned(),
        ));
    }
    let boot = if boot.foreign {
        boot
    } else {
        Boot {
            topology: aethelgard_cli::generate::generated(&boot.topology),
            ..boot
        }
    };
    if let Err(err) = aethelgard_cli::generate::simulable(&boot.topology) {
        return Err(run::Stop {
            code: EXIT_INVALID_SPEC,
            kind: err.kind(),
            id: None,
            message: err.to_string(),
        });
    }
    if platform.as_os_str().as_encoded_bytes().starts_with(b"@") {
        return Err(run::Stop::refused(
            "PlatformNotEmitted",
            "with --firmware, --platform is the emitted .repl file, not a path inside Renode's tree"
                .to_owned(),
        ));
    }
    let platform = input::file(platform, &scratch.tool.join("platform.repl"))?;
    let emitted = aethelgard_twin::platform::emit(&boot.topology).map_err(twin_stop)?;
    let copied = fs::read(&platform.copy)
        .map_err(|e| run::Stop::unreadable(format!("cannot read the platform's copy: {e}")))?;
    if copied != emitted.as_bytes() {
        return Err(run::Stop::refused(
            "PlatformNotEmitted",
            format!(
                "{} is not the platform aethelgard-twin emits for specification {}",
                platform.original.display(),
                boot.topology.specification_sha256
            ),
        ));
    }
    let firmware = input::file(&boot.firmware, &scratch.tool.join("firmware.elf"))?;
    let bytes = fs::read(&firmware.copy)
        .map_err(|e| run::Stop::unreadable(format!("cannot read the firmware's copy: {e}")))?;
    let memory = aethelgard_twin::boot::memory().map_err(twin_stop)?;
    let boot_word = aethelgard_twin::boot::boot_word().map_err(twin_stop)?;
    // A foreign firmware is held to its own memory rule and none of the
    // generated runtime's contract (`AET-WO-4400e`): no boot word, no
    // self-loop, no serial injection, no motor window.
    let foreign = match boot.foreign {
        true => Some(elf::foreign_memory()?),
        false => None,
    };
    let checked = match &foreign {
        Some(regions) => elf::check_foreign(&bytes, regions)?,
        None => elf::check(&bytes, &memory, boot_word)?,
    };
    // `foreign_memory` puts flash first.
    let flash = match &foreign {
        Some(regions) => elf::flash_loads(&bytes, &regions[0].1)?,
        None => Vec::new(),
    };
    // The panic the foreign judge hooks (`AET-WO-1609`): a firmware whose
    // symbol table does not name it cannot be judged for it, so it is
    // refused by name, never booted without the hook (`INV-06`).
    let panic = match &foreign {
        Some(_) => Some(
            elf::function(&bytes, renode::foreign::PANIC_SYMBOL)?.ok_or_else(|| {
                run::Stop::refused(
                    "ForeignPanicSymbolMissing",
                    format!(
                        "the firmware's symbol table names no function `{}` (ArduPilot's AP_HAL::panic), which the foreign judge hooks to fail a run that panics",
                        renode::foreign::PANIC_SYMBOL
                    ),
                )
            })?,
        ),
        None => None,
    };
    // A firmware that names ArduPilot's panic is ArduPilot, which runs its own
    // clock tree for the oscillator: the declared clock is held to it, by name
    // (`AET-WO-4412` D1 (b), ruled 2026-11-26T11:26Z).
    if let (Some(_), Some(c)) = (&panic, &boot.topology.foreign_clock) {
        aethelgard_ir::ardupilot_clock::hold(
            c,
            boot.topology.clock.hse.as_ref().map(|h| &h.declared),
        )
        .map_err(|e| run::Stop::refused(e.kind(), e.to_string()))?;
    }
    let vector_table =
        u32::try_from(memory.flash.start).expect("FLASH_BANK1_BASE is a 32-bit value");
    // The fault handlers the foreign judge hooks (`AET-WO-2314`), from the
    // vector table the boot points VTOR at: one it cannot hook is refused
    // by name, never booted without the hook (`INV-06`).
    let faults = match &foreign {
        Some(_) => renode::foreign::fault_handlers(&bytes, vector_table, &checked.executable)?,
        None => Vec::new(),
    };
    let image = aethelgard_twin::boot::expected(&boot.topology).map_err(twin_stop)?;
    let pwr = pwr_of(boot.foreign, &boot.topology)?;
    let clock = match boot.foreign {
        true => None,
        false => aethelgard_twin::hse::clock_rule(&boot.topology).map_err(twin_stop)?,
    };
    let motors = match boot.foreign {
        true => Vec::new(),
        false => renode::motors(&boot.topology).map_err(twin_stop)?,
    };
    // `AET-WO-4300b`: each port's frame is derived from the firmware's own
    // sha256. It goes in one quantum after the last boot's boot word, port
    // after port (`AET-WO-2302` D4), by the CLI's own hooks; the boot word's
    // instant is known only after the run, so `simulate` refuses before it
    // only what no boot word can save, from the earliest instant, and the
    // judge names the rest after it.
    let sha = aethelgard_twin::serial::sha256_bytes(&firmware.sha256).ok_or_else(|| {
        run::Stop::unreadable(format!(
            "the firmware's sha256 `{}` is not hex",
            firmware.sha256
        ))
    })?;
    let mut serial = match boot.foreign {
        true => Vec::new(),
        false => renode::serials(&boot.topology, &sha).map_err(twin_stop)?,
    };
    for s in &mut serial {
        s.open = boot.open.contains(&s.port.label);
    }
    let capture = match serial.is_empty() {
        true => None,
        false => Some(capture_dir(scratch, "capture")?),
    };
    // The undisturbed boot's own, for a droop (`AET-WO-2305` §1.2).
    let capture_undisturbed = match (serial.is_empty(), boot.rail.is_some()) {
        (false, true) => Some(capture_dir(scratch, "capture-undisturbed")?),
        _ => None,
    };
    Ok((
        platform,
        Ready {
            firmware,
            image_sha256: checked.sha256,
            executable: checked.executable,
            self_loops: checked.self_loops,
            vector_table,
            image,
            motors,
            serial,
            capture,
            capture_undisturbed,
            boot_word,
            specification_sha256: boot.topology.specification_sha256.clone(),
            virtual_ns: boot.virtual_ns,
            topology: boot.topology,
            scenario: boot.scenario,
            held: boot.held,
            absent: boot.absent,
            motors_open: boot.motors_open,
            rail: boot.rail,
            foreign,
            flash,
            panic,
            faults,
            pwr,
            clock,
            pins: boot.pins,
            // Stock, until stage e sets it from the specification's opt-in
            // (`AET-WO-4417`, ruled 2026-11-30T05:41Z).
            tviburi: None,
        },
    ))
}

/// `RecoveryBoundPastRun` (`AET-WO-2305` §1.2, ruled 2026-11-20): every
/// release's probe, at the release, its nudge and the recovery bound, must
/// lie inside the boot and before the next reset is asserted, or the droop
/// is refused by name once the bound is known, never cut short. The rail's
/// own span was checked before any run (`check_droop`).
fn recovery_fits(
    resets: &[aethelgard_chaos::power::Reset],
    bound_ns: u64,
    virtual_ns: u64,
) -> Result<(), run::Stop> {
    for (k, r) in resets.iter().enumerate() {
        let Some(release) = r.released_ns else {
            continue;
        };
        let next = resets
            .get(k + 1)
            .map_or(virtual_ns, |n| n.asserted_ns.min(virtual_ns));
        match aethelgard_chaos::power::probe_ns(release, bound_ns) {
            Some(probe) if probe <= next => {}
            probe => {
                return Err(run::Stop::refused(
                    "RecoveryBoundPastRun",
                    format!(
                        "the release at {release} ns is probed at {} ns (its boot's start and the recovery bound, {bound_ns} ns: the undisturbed boot word and one quantum), past {next} ns, {}",
                        probe.map_or_else(|| "an instant past u64".to_owned(), |p| p.to_string()),
                        if next < virtual_ns {
                            "where the next reset is asserted"
                        } else {
                            "the boot's end"
                        }
                    ),
                ));
            }
        }
    }
    Ok(())
}

/// `SerialInjectionPastWindow`: the frames go in at `injection_ns`, and the
/// firmware needs the quantum after it to echo them, all inside the board's
/// window, `MAX_VIRTUAL_NS`, named by `window`. The frames'
/// later bytes, paced a character apart (adversarial pass 4, ADV4-2), are
/// the wire budget's ([`serial_wire_fits`]), which holds them all.
fn serial_fits(injection_ns: u64) -> Result<(), run::Stop> {
    let (window, window_ns) = (
        aethelgard_twin::boot::WINDOW,
        aethelgard_twin::boot::MAX_VIRTUAL_NS,
    );
    if aethelgard_twin::serial::fits(injection_ns, window_ns) {
        return Ok(());
    }
    Err(run::Stop::refused(
        "SerialInjectionPastWindow",
        format!(
            "the serial frames go in at {injection_ns} ns and the firmware echoes them in the {} ns after, past {window} of {window_ns} ns from the earliest boot word (AET-WO-4300b, AET-WO-2302)",
            aethelgard_twin::boot::QUANTUM_NS
        ),
    ))
}

/// `SerialWireTimePastWindow` (the PM's rulings on adversarial F5 and pass
/// 2's H1): every port's pattern and one echoed character at its solved
/// actual baud, and the frame as the composition paces it (pass 4, ADV4-2),
/// summed over the ports in the specification's order (the firmware serves
/// them one after another), from the injection at `injection_ns`, inside the
/// board's window. The twin renders no pattern's wire time, so this is
/// judged before the boot.
fn serial_wire_fits(serial: &[renode::Serial], injection_ns: u64) -> Result<(), run::Stop> {
    let (window, window_ns) = (
        aethelgard_twin::boot::WINDOW,
        aethelgard_twin::boot::MAX_VIRTUAL_NS,
    );
    let Some((s, times, end)) = renode::wire_past_window(serial, injection_ns, window_ns) else {
        return Ok(());
    };
    Err(run::Stop::refused(
        "SerialWireTimePastWindow",
        format!(
            "serial port `{}` ({}, {}): {}, from the earliest injection at {injection_ns} ns, past {window} of {window_ns} ns (AET-WO-4300b, AET-WO-2302)",
            s.port.label,
            s.port.peripheral,
            aethelgard_twin::serial::describe(&s.port.framing),
            match (times, end) {
                (Some((char_ns, wire, sum)), Some(end)) => format!(
                    "its pattern ({} characters), the frame ({}) and one echoed character take {wire} ns on the wire at {} mbaud ({char_ns} ns a character, the frame's {} ns apart), {}ending at {end} ns",
                    s.pattern.len(),
                    aethelgard_twin::serial::FRAME_LEN,
                    s.silicon.actual_millibaud,
                    s.spacing_ns.unwrap_or_default(),
                    if sum > wire {
                        format!(
                            "{sum} ns after the ports before it in the specification's order, which the firmware serves first, "
                        )
                    } else {
                        String::new()
                    }
                ),
                _ => format!(
                    "its wire time at {} mbaud cannot be computed",
                    s.silicon.actual_millibaud
                ),
            }
        ),
    ))
}

/// The boot's capture directory, made fresh inside the tool's scratch before
/// any tool runs there. As root, it is the one directory there the tool uid
/// may add to (`run::add_only`): Renode creates each port's file in it, and
/// can change nothing the CLI made (`AET-WO-1601` §1.2).
fn capture_dir(scratch: &Scratch, name: &str) -> Result<PathBuf, run::Stop> {
    let dir = scratch.tool.join(name);
    DirBuilder::new().mode(0o700).create(&dir).map_err(|e| {
        run::Stop::tool_error(
            "aethelgard",
            format!("cannot create the capture directory: {e}"),
        )
    })?;
    if rustix::process::geteuid().is_root() {
        run::add_only(&dir).map_err(|e| {
            run::Stop::sandbox(
                "uid",
                format!("cannot open the capture directory to the tool: {e}"),
            )
        })?;
    }
    Ok(dir)
}

/// The capture directory after the run, read by the CLI: at most
/// [`renode::CAPTURE_MAX_FILES`] entries, each a regular file beneath it,
/// reached by no link, of at most [`renode::CAPTURE_MAX_BYTES`]; anything
/// else is named, never read past.
fn read_capture(dir: &Path) -> renode::Captured {
    let mut c = renode::Captured::default();
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            c.problems.push(format!("cannot be read: {e}"));
            return c;
        }
    };
    let mut names = Vec::new();
    // Listed to one past the cap, so a tool's million names cost nothing.
    for entry in entries.take(renode::CAPTURE_MAX_FILES + 1) {
        match entry {
            Ok(e) => names.push(e.file_name()),
            Err(e) => c.problems.push(format!("cannot be listed: {e}")),
        }
    }
    if names.len() > renode::CAPTURE_MAX_FILES {
        c.problems.push(format!(
            "holds more than {} entries, so none is read",
            renode::CAPTURE_MAX_FILES
        ));
        return c;
    }
    names.sort();
    for name in names {
        let shown = name.to_string_lossy().escape_debug().to_string();
        let Some(text) = name.to_str() else {
            c.problems.push(format!("`{shown}` is not a UTF-8 name"));
            continue;
        };
        match run::tool_file(dir, &dir.join(text), renode::CAPTURE_MAX_BYTES) {
            Ok(bytes) => c.files.push((text.to_owned(), bytes)),
            Err(e) => c.problems.push(format!("`{shown}` {e}")),
        }
    }
    c
}

/// Renode as `simulate` runs it, found on `PATH`: its installation's root,
/// and what it may read. One definition, which `doctor`'s version probe
/// shares (`AET-WO-1604` §1.1).
struct Renode {
    tool: run::Tool,
    root: PathBuf,
    read_only: Vec<PathBuf>,
}

fn renode_tool() -> Result<Renode, run::Stop> {
    let tool = run::Tool::find("renode")?;
    let root = fs::canonicalize(&tool.path)
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .ok_or_else(|| {
            run::Stop::unusable("renode", "cannot resolve renode's installation".to_owned())
        })?;
    let mut read_only = tool.dirs();
    read_only.extend([
        root.clone(),
        PathBuf::from("/proc"),
        PathBuf::from("/dev/urandom"),
    ]);
    Ok(Renode {
        tool,
        root,
        read_only,
    })
}

/// The variables every Renode run gets.
fn renode_env() -> Vec<(&'static str, OsString)> {
    // .NET would otherwise try to open its diagnostic IPC socket, which the
    // seccomp filter refuses; this removes even the attempt (PR #15, S2-F).
    // W^X's double mapping truncates a memfd to 2 TiB, which RLIMIT_FSIZE
    // refuses with SIGXFSZ; without it Renode starts under the cap
    // (AET-WO-1601 §1.6, measured; FEEDBACK).
    vec![
        ("DOTNET_EnableDiagnostics", "0".into()),
        ("DOTNET_EnableWriteXorExecute", "0".into()),
    ]
}

/// Writes the configuration every Renode run reads into `dir`, the tool's
/// scratch, and returns its path.
fn renode_config(dir: &Path) -> Result<PathBuf, run::Stop> {
    let config = dir.join(renode::CONFIG_FILE);
    fs::write(&config, renode::config(dir)).map_err(|e| {
        run::Stop::unusable(
            "renode",
            format!("cannot write Renode's configuration: {e}"),
        )
    })?;
    Ok(config)
}

fn simulate(platform: &Path, boot: Option<Boot>) -> Result<verdict::Verdict, run::Stop> {
    simulate_with(platform, boot, None, renode::LOAD_BOUNDS.wall)
}

/// `simulate`, with a foreign run's declared input and its archive
/// directory (`AET-WO-4400i`). A load's Renode, with no boot, is bounded by
/// `load_wall` (`AET-WO-1919` (2)).
/// A boot's hang guard when no test sets one: [`renode::BOOT_BOUNDS`]'s, or a
/// foreign run's scaled to its window ([`renode::foreign_boot_wall`],
/// `AET-WO-4412`, ruled 2026-11-26T21:47Z (a)).
fn default_wall(foreign: bool, virtual_ns: u64) -> Duration {
    if foreign {
        renode::foreign_boot_wall(virtual_ns)
    } else {
        renode::BOOT_BOUNDS.wall
    }
}

fn simulate_with(
    platform: &Path,
    boot: Option<Boot>,
    declared: Option<(PathBuf, Option<PathBuf>)>,
    load_wall: Duration,
) -> Result<verdict::Verdict, run::Stop> {
    let default = boot.as_ref().map_or(renode::LOAD_BOUNDS.wall, |b| {
        default_wall(b.foreign, b.virtual_ns)
    });
    let bounds = boot.as_ref().map_or(
        run::Bounds {
            wall: load_wall,
            ..renode::LOAD_BOUNDS
        },
        |b| b.bounds,
    );
    let scratch = Scratch::new()?;
    let ready = match boot {
        Some(boot) => Some(ready(platform, boot, &scratch)?),
        None => {
            if !platform.as_os_str().as_encoded_bytes().starts_with(b"@") {
                input::file_check(platform)?;
            }
            None
        }
    };
    // A declared input is read, checked and given its rest before any tool
    // is looked for, so each refusal needs no Renode (`AET-WO-4400i`).
    let declared = match (&ready, declared) {
        (Some((_, r)), Some((path, archive))) => {
            if let Some(dir) = &archive {
                input::dir_check(dir)?;
            }
            let (shown, file) = renode::foreign::read_input(&path)?;
            let d = renode::foreign::declare(
                shown,
                file,
                &r.topology,
                &r.image.identity.checks,
                r.virtual_ns,
            )?;
            Some((d, archive))
        }
        _ => None,
    };
    // A foreign run's reset macro (`AET-WO-4412` (4)), a script in the
    // scratch, made before any tool runs, as the timeline below is.
    let reset_script = match &ready {
        Some((_, r)) if r.foreign.is_some() => {
            let script = scratch.tool.join("reset.resc");
            fs::write(
                &script,
                renode::foreign::reset_script(&r.image, r.vector_table),
            )
            .map_err(|e| {
                run::Stop::tool_error("aethelgard", format!("cannot write the reset macro: {e}"))
            })?;
            Some(script)
        }
        _ => None,
    };
    // The input's timeline, a script in the scratch, and the port's capture,
    // both made before any tool runs, so the first hand-over seals them with
    // the rest of the scratch: root writes nowhere a tool has had.
    let timeline = match (&declared, &ready) {
        (Some((d, _)), Some((_, r))) => {
            let capture = capture_dir(&scratch, "capture-input")?;
            let script = scratch.tool.join("input.resc");
            fs::write(
                &script,
                renode::foreign::timeline(d, &capture, r.virtual_ns),
            )
            .map_err(|e| {
                run::Stop::tool_error(
                    "aethelgard",
                    format!("cannot write the input's timeline: {e}"),
                )
            })?;
            // Its events after the first end read run between the end reads
            // (`AET-WO-4400j` D4), in `commands`.
            Some((
                script,
                capture,
                renode::foreign::timeline_tail(d, r.virtual_ns),
            ))
        }
        _ => None,
    };
    // The analog pre-pass runs before Renode is looked for, and its fault
    // decision fixes the platform the boot loads (AET-WO-2200 §1.4).
    // A guarded run's release, bound before the pass writes the platform it
    // rewrites (Q8). Only a guarded run looks for Renode this early, so a
    // stock run's first refusal is as before.
    let release = match ready.as_ref().and_then(|(_, r)| r.tviburi.as_ref()) {
        Some(_) => Some(tviburi::release(&renode_tool()?.root)?),
        None => None,
    };
    let analog = match &ready {
        Some((_, r)) => Some(analog_pass(
            r,
            &scratch,
            r.tviburi.as_ref().zip(release.as_ref()),
        )?),
        None => None,
    };
    let Renode {
        tool,
        root,
        read_only,
    } = renode_tool()?;
    let (input, ready) = match ready {
        Some((input, ready)) => (input, Some(ready)),
        None => (
            input::platform(platform, &root, &scratch.tool.join("platform.repl"))?,
            None,
        ),
    };
    let invocation = |args: Vec<OsString>, status: &str| run::Invocation {
        tool: &tool,
        args,
        env: renode_env(),
        workdir: &scratch.tool,
        cwd: scratch.tool.clone(),
        status: scratch.root.join(status),
        read_only: read_only.clone(),
        read_write: Vec::new(),
        writable: Vec::new(),
    };
    // The models of our own the loaded platform declares, each the CLI's own
    // copy, hashed again as written, before any tool runs, so the copies are
    // sealed with the rest of the scratch (`AET-WO-4220` D6).
    let loaded = match &analog {
        Some((_, booted)) => booted.path.as_path(),
        None => input.copy.as_path(),
    };
    let models = own_models(loaded, &scratch.tool)?;
    // Every Renode this call starts reads one configuration, the droop's
    // through the bridge included (`AET-WO-2204` D4, F6).
    let config = renode_config(&scratch.tool)?;
    let with_config = |rest: &[&str]| {
        let mut a = run::args(["--config".as_ref(), config.as_os_str()]);
        a.extend(run::args(rest));
        a
    };
    // Under the call's hang guard, with no memory cap (`AET-WO-1919` (2)).
    let reported =
        invocation(with_config(&["--version"]), "status-version").run_bounded(run::Bounds {
            wall: bounds.wall,
            ..renode::LOAD_BOUNDS
        })?;
    if matches!(reported.ended, run::Ended::Bounded(_)) {
        return Err(renode::hung("its `--version`", bounds.wall));
    }
    let version = version_of("renode", &reported)?;
    // Every verdict names the build Renode reported (`AET-WO-4400g` §1.5), and a boot's archive does (`AET-WO-2205`
    // §1.1). The build is the pinned one because Renode's set is (`run::TOOL_SETS`, AET-WO-4420): a stock 1.17.0
    // judges nested interrupts wrongly with no warning (`AET-WO-1605`) and hard-faults unmodified ArduPilot
    // (`AET-WO-4400f` §2).
    let build = renode::build(&reported.stdout);
    // A declared droop: the rail is solved once, before the boot, and its
    // crossings become the resets the boot renders (`AET-WO-2301`, ruled D1).
    let droop = match ready.as_ref().and_then(|r| r.rail.as_ref()) {
        Some(rail) => {
            let solved = analog::rail(
                rail,
                ready.as_ref().map_or(0, |r| r.virtual_ns),
                &scratch.root.join("rail"),
                &scratch.root.join("status-rail"),
            )?;
            let resets = aethelgard_chaos::power::schedule(rail.droop.bor_level, &solved.crossings)
                .map_err(|e| run::Stop::tool_error(analog::BRIDGE, e.to_owned()))?;
            Some((rail, solved, resets))
        }
        None => None,
    };
    let booted = analog.as_ref().map(|(_, booted)| booted.clone());
    let plan_with = |resets, recovery_bound_ns, capture| {
        ready
            .as_ref()
            .zip(booted.as_ref())
            .map(|(r, booted)| renode::BootPlan {
                platform: &booted.path,
                models: &models,
                firmware: &r.firmware.copy,
                virtual_ns: r.virtual_ns,
                boot_word: r.boot_word,
                vector_table: r.vector_table,
                image: &r.image,
                executable: &r.executable,
                self_loops: &r.self_loops,
                motors: &r.motors,
                instances: &booted.instances,
                resets,
                recovery_bound_ns,
                serial: &r.serial,
                capture,
                pwr: r.pwr.as_ref(),
                clock: r.clock.as_ref(),
                pins: &r.pins,
                tviburi: booted.guarded.as_ref(),
            })
    };
    let resets = droop
        .as_ref()
        .map_or(&[][..], |(_, _, resets)| resets.as_slice());
    // The recovery bound (`AET-WO-2305` §1.2, ruled 2026-11-20): when the
    // droop releases a reset, the same prepared boot runs first with no
    // reset, through the same bridge, and its boot word's instant plus one
    // quantum bounds each recovery. Its own capture directory, so the
    // droop's boot opens its files new.
    let mut undisturbed_guards = Vec::new();
    let undisturbed = match plan_with(
        &[],
        None,
        ready
            .as_ref()
            .and_then(|r| r.capture_undisturbed.as_deref()),
    ) {
        Some(base) if resets.iter().any(|r| r.released_ns.is_some()) => {
            let commands = base.commands();
            let args = with_config(&["--disable-gui", "--console", "--plain", "-e", &commands]);
            let out = analog::boot(
                &invocation(args, "status-undisturbed"),
                &tool.path,
                base.log_filter(),
                bounds,
            )?;
            // Its guards' findings are named in the run's verdict (F22).
            let (word, found) = renode::undisturbed(&base, &out, bounds.wall)?;
            undisturbed_guards = found;
            Some(word)
        }
        _ => None,
    };
    let recovery_bound_ns = undisturbed
        .flatten()
        .and_then(aethelgard_chaos::power::recovery_bound);
    if let (Some(bound), Some(r)) = (recovery_bound_ns, &ready) {
        recovery_fits(resets, bound, r.virtual_ns)?;
    }
    let plan = plan_with(
        resets,
        recovery_bound_ns,
        ready.as_ref().and_then(|r| r.capture.as_deref()),
    );
    // A rendered release moves the injection (`AET-WO-4300b`): when even
    // its earliest instant, one quantum after the last boot's start, and the
    // ports' wire time from it pass `MAX_VIRTUAL_NS`, no boot word can save
    // it, and it is refused by name before the boot runs, never cut short
    // (the ruling's amendment 3). The real instant is the judge's
    // (`serial_wire_past_run`, `AET-WO-2302`).
    if let (Some(i), Some(r)) = (
        plan.as_ref().and_then(renode::BootPlan::injection_ns),
        &ready,
    ) {
        serial_fits(i)?;
        serial_wire_fits(&r.serial, i)?;
    }
    if let (Some(r), Some((pass, booted))) = (&ready, &analog) {
        booted_is_emitted(
            &booted.path,
            r,
            pass,
            r.tviburi.as_ref().zip(release.as_ref()),
        )?;
    }
    let foreign = ready.as_ref().and_then(|r| r.foreign.as_ref());
    // Each declared serial port's CR2 options, from the topology alone
    // (`AET-WO-2311`, `INV-07`).
    let foreign_serial = match (&ready, foreign) {
        (Some(r), Some(_)) => aethelgard_twin::serial::options(&r.topology).map_err(twin_stop)?,
        _ => Vec::new(),
    };
    // The data witnesses at the rest's values, by device (`AET-WO-4400i` D4).
    let mut rest_witnesses = std::collections::BTreeMap::new();
    if let (Some((d, _)), Some(r)) = (&declared, &ready) {
        for check in &r.image.identity.checks {
            let w = aethelgard_twin::rest::data_witnesses(&r.topology, check, &d.stimuli)
                .map_err(twin_stop)?;
            if !w.is_empty() {
                rest_witnesses.insert(check.reference.clone(), w);
            }
        }
    }
    let commands = match (&plan, foreign) {
        (Some(plan), Some(_)) => renode::foreign::commands(
            plan,
            &ready.as_ref().expect("foreign is ready's").flash,
            &foreign_serial,
            ready
                .as_ref()
                .and_then(|r| r.panic)
                .expect("ready holds a foreign firmware's panic"),
            &ready.as_ref().expect("foreign is ready's").faults,
            timeline
                .as_ref()
                .map(|(script, _, tail)| (script.as_path(), tail.as_slice())),
            reset_script.as_deref(),
        )?,
        (Some(plan), None) => plan.commands(),
        (None, _) => renode::commands(&input.copy, &models),
    };
    let args = with_config(&["--disable-gui", "--console", "--plain", "-e", &commands]);
    let run = invocation(args, "status-run");
    // A boot is bounded by `BOOT_BOUNDS` (`RUL-13` as amended, PR #56 B1), a
    // load by `LOAD_BOUNDS`'s hang guard alone (`AET-WO-1919` (2)).
    // A boot's log is read through the filter, so a flood reaches a verdict;
    // a droop's boot is the bridge's, which owns Renode as its child.
    // Every declared device's part, by reference: the foreign judge's, and
    // its log summary's (`AET-WO-4400j` D2).
    let parts: std::collections::BTreeMap<String, String> = ready
        .as_ref()
        .map(|r| {
            r.topology
                .i2c_devices
                .iter()
                .map(|(k, d)| (k.clone(), d.part.clone()))
                .chain(
                    r.topology
                        .spi_devices
                        .iter()
                        .map(|(k, d)| (k.clone(), d.part.clone())),
                )
                .collect()
        })
        .unwrap_or_default();
    let out = match (&plan, &droop) {
        (Some(plan), Some(_)) => analog::boot(&run, &tool.path, plan.log_filter(), bounds)?,
        (Some(plan), None) if foreign.is_some() => {
            // The flood summarised as the judge reads it (`AET-WO-4400j` D2).
            let summary = renode::foreign::ForeignSummary::of(plan, &parts, &rest_witnesses)?;
            run.run_bounded_summarised(
                bounds,
                renode::foreign::log_filter(plan),
                Box::new(summary),
            )?
        }
        (Some(plan), None) => run.run_bounded_filtered(bounds, plan.log_filter())?,
        (None, _) => run.run_bounded(bounds)?,
    };
    // The foreign judge's report (`AET-WO-4400e`): its firmware, its
    // specification, its memory regions and every device's part.
    let foreign_inputs = ready.as_ref().and_then(|r| {
        r.foreign.as_ref().map(|regions| {
            let parts = parts.clone();
            (
                verdict::FirmwareReport {
                    path: r.firmware.original.display().to_string(),
                    sha256: r.firmware.sha256.clone(),
                    image_sha256: r.image_sha256.clone(),
                },
                r.specification_sha256.clone(),
                renode::foreign::regions_report(regions),
                parts,
                renode::foreign::ClockReport::declared(&r.topology)
                    .expect("ready refuses a foreign run with no declared clock"),
                r.panic.expect("ready holds a foreign firmware's panic"),
            )
        })
    });
    let mut foreign_report = None;
    // A guarded boot's records, judged over its whole output whatever ends it
    // (`AET-WO-4417d2`): added to its findings, or named in its stop.
    let guards: Vec<_> = undisturbed_guards
        .into_iter()
        .chain(
            plan.as_ref()
                .map(|p| renode::guards(p, &out))
                .unwrap_or_default(),
        )
        .collect();
    let judged = (|| -> Result<_, run::Stop> {
        Ok(match (&plan, &out.ended) {
            // Killed at a bound: a fail that names it, with nothing read. A killed
            // tool has no exit code, so the verdict records -1.
            (Some(plan), run::Ended::Bounded(bound)) => {
                if let Some((firmware, spec, regions, _, clock, panic)) = foreign_inputs.clone() {
                    foreign_report = Some(renode::foreign::report(
                        plan,
                        firmware,
                        spec,
                        regions,
                        clock,
                        panic,
                        declared.is_some(),
                    ));
                }
                // A plain wall kill is the host's: refused, never a verdict
                // (`AET-WO-1918` (2)), even with a foreign fault in the log, since
                // a faster host would have reached the judge with more findings.
                let named = renode::bounded(&out, *bound, bounds.wall)?;
                // A fault the hook caught before the bound is named too
                // (`AET-WO-2314`): the run ended two ways.
                let mut findings = vec![named];
                if let Some(r) = ready.as_ref().filter(|_| foreign_inputs.is_some()) {
                    findings.extend(renode::foreign::fault_finding(&out.text(), &r.faults));
                }
                (-1, (findings, None, None))
            }
            (Some(plan), _) if foreign_inputs.is_some() => {
                let code = out.code("renode")?;
                let (firmware, spec, regions, parts, clock, panic) =
                    foreign_inputs.clone().expect("the guard holds it");
                let r = ready.as_ref().expect("foreign is ready's");
                let (findings, machine, report) = renode::foreign::judge(
                    code,
                    &out,
                    plan,
                    renode::foreign::report(
                        plan,
                        firmware,
                        spec,
                        regions,
                        clock,
                        panic,
                        declared.is_some(),
                    ),
                    &parts,
                    &r.flash,
                    &r.topology.clock,
                    &foreign_serial,
                    &r.faults,
                    &rest_witnesses,
                    &renode::motors(&r.topology).map_err(twin_stop)?,
                )?;
                foreign_report = Some(report);
                (code, (findings, machine, None))
            }
            (Some(plan), _) => {
                let code = out.code("renode")?;
                let captured = plan.capture.map(read_capture).unwrap_or_default();
                (code, renode::judge_boot(code, &out, plan, &captured)?)
            }
            // A load killed at its guard is the host's: refused, never a verdict.
            (None, run::Ended::Bounded(_)) => return Err(renode::hung("its load", bounds.wall)),
            (None, _) => {
                let code = out.code("renode")?;
                let (findings, machine) = renode::judge(code, &out)?;
                (code, (findings, machine, None))
            }
        })
    })();
    let (code, (mut findings, machine, observed)) =
        renode::with_guards(judged, guards, |(_, (f, _, _))| f)?;
    // A declared input's run (`AET-WO-4400i`): the witness from the port's
    // own transmission, never from the input (`INV-07`), and the archive,
    // only of a run that reached its end. Without one, each IMU left at a
    // witness stimulus that is not at rest is named.
    if let (Some(report), None, Some(r)) = (foreign_report.as_mut(), &declared, &ready) {
        report.not_at_rest =
            aethelgard_twin::rest::not_at_rest(&r.topology, &r.image.identity.checks);
    }
    // A guarded run's release and ledger, and which twin Renode loaded (`AET-WO-4420` BQ3): the verdict's and a
    // foreign archive's alike.
    let tviburi = release.map(|l| verdict::TviburiReport {
        release: l.bound.release,
        ledger: l.bound.ledger,
        guarded: booted
            .as_ref()
            .and_then(|b| b.guarded.as_ref())
            .map(|g| g.guarded.clone().into_iter().collect())
            .unwrap_or_default(),
        entries: booted.as_ref().map(|b| b.twin.clone()).unwrap_or_default(),
    });
    let twin = verdict::Twin::of(tviburi.as_ref());
    if let (Some(report), Some((d, archive)), Some((_, capture, _)), Some(r)) =
        (foreign_report.as_mut(), &declared, &timeline, &ready)
    {
        // Read beneath its directory, never through a link the tool made,
        // and bounded: a capture past the bound is neither judged nor
        // archived, since replay would refuse it.
        let max = aethelgard_chaos::record::MAX_FOREIGN_BYTES as u64;
        let path = capture.join(format!("{}.bin", d.renode));
        let (captured, whole) = match run::tool_file(capture, &path, max) {
            Ok(bytes) => (bytes, true),
            Err(e) => {
                findings.push(verdict::Finding::plain(
                    renode::foreign::CAPTURE_UNREADABLE,
                    format!("{}'s transmission {e}", d.peripheral),
                ));
                (Vec::new(), false)
            }
        };
        let (witness, more) = renode::foreign::witness_report(&captured, &d.parsed)?;
        findings.extend(more);
        // AET-WO-4418 V1 (c): the firmware's own answer may fail a run whose
        // DShot was not reached, never pass it.
        // The topology's motors, as the foreign judge reads them.
        let motors = renode::motors(&r.topology).map_err(twin_stop)?;
        let unconfigured =
            renode::foreign::protocol_unconfigured(&motors, &findings, &witness.reads);
        findings.extend(unconfigured);
        // AET-WO-4418 V2: the heartbeat is the firmware's word; the motors'
        // throttle is the model's, and the two must agree.
        findings.extend(renode::foreign::armed_disagrees(
            &motors,
            report.dshot.as_ref(),
            witness.armed.as_ref(),
        ));
        let run_id = match (archive, &out.ended) {
            (Some(dir), ended) if whole && !matches!(ended, run::Ended::Bounded(_)) => {
                Some(renode::foreign::archive(
                    dir,
                    d,
                    &captured,
                    &r.firmware.sha256,
                    &r.specification_sha256,
                    analog
                        .as_ref()
                        .map_or(&input.sha256, |(_, b)| b.archived(&input.sha256)),
                    // As a campaign's header names them (`AET-WO-2205` §1.1).
                    vec![
                        // The version alone: the header seeds the state-sequence hash,
                        // which the verdict, and so a committed MANIFEST.json, binds
                        // (`AET-WO-1802` §7 stop 2).
                        (
                            aethelgard_chaos::campaign::ENGINE.to_owned(),
                            aethelgard_cli::identity::VERSION.to_owned(),
                        ),
                        (
                            aethelgard_chaos::campaign::RENODE.to_owned(),
                            build.clone().unwrap_or_else(|| version.clone()),
                        ),
                    ],
                    r.virtual_ns,
                    &twin,
                    tool.sha256.as_deref(),
                    tviburi.as_ref(),
                )?)
            }
            _ => None,
        };
        report
            .unobservable
            .push(renode::foreign::IDLE_GAP.to_owned());
        report.input = Some(renode::foreign::InputRun {
            input: renode::foreign::input_report(d),
            rest: renode::foreign::rest_report(&d.stimuli),
            witness,
            gap: renode::foreign::IDLE_GAP,
            run_id,
        });
    }
    // The motor outputs' static check judges the topology, never the run
    // (`4300` D3), so a boot killed at a bound reports it too.
    if let Some(plan) = &plan {
        findings.extend(renode::static_motor_findings(plan.motors));
        findings.extend(renode::static_serial_findings(plan.serial));
    }
    // The analog findings first: they are the evidence the boot's effect follows.
    let bridge = analog.as_ref().and_then(|(pass, _)| pass.sandbox);
    let mut tools: Vec<(&'static str, String)> = analog
        .as_ref()
        .map(|(pass, _)| pass.tools.clone())
        .unwrap_or_default();
    let (analog, findings) = match analog {
        Some((pass, _)) => {
            let mut all = pass.findings;
            all.extend(findings);
            (Some((pass.analog, pass.faults)), all)
        }
        None => (None, findings),
    };
    // The droop's records and findings, after the boot's (`AET-WO-2301`).
    let mut findings = findings;
    let droop_report = match (&droop, &ready, &plan) {
        (Some((rail, solved, resets)), Some(r), Some(plan)) => {
            let probes = match out.ended {
                run::Ended::Bounded(_) => None,
                _ => Some(renode::probes(&out, plan)?),
            };
            let (report, more) = analog::droop_report(
                rail,
                solved,
                resets,
                probes.as_deref(),
                &r.image,
                r.boot_word,
                undisturbed,
            );
            findings.extend(more);
            Some((solved, report))
        }
        _ => None,
    };
    let mut v = verdict::Verdict::new(
        "simulate",
        &input,
        &tool,
        version,
        code,
        out.sandbox,
        findings,
    );
    if let Some(reason) = renode::foreign::not_reached(&v.findings) {
        v.not_verified(reason);
    }
    v.tool.build.clone_from(&build);
    // The bridge's tools are this verdict's too (AET-WO-1601, PR #96).
    if let Some(bridge) = bridge {
        v.sandbox.unmet(bridge.uid_boundary_unmet);
    }
    v.machine = machine;
    if let (Some(r), Some(plan)) = (&ready, &plan) {
        match foreign_report {
            Some(report) => v.foreign_boot = Some(report),
            None => {
                v.boot = Some(boot_report(r, plan, observed.as_ref()));
                v.ran = simulate_parts(
                    plan.clock.is_some(),
                    observed
                        .as_ref()
                        .map(|o| o.boot_word == aethelgard_twin::boot::BOOT_MAGIC),
                );
            }
        }
        v.memory = out
            .peak_rss_kib
            .map(|k| verdict::MemoryReport::of(k, renode::BOOT_BOUNDS.rss_kib));
    }
    // A test's hang guard is on the verdict, a boot's or a load's
    // (`AET-WO-1919` (2)), so no run with one passes for a run without
    // (`simulate --wall-bound-ms`).
    v.tviburi = tviburi;
    v.wall_bound_ms = (bounds.wall != default)
        .then(|| u64::try_from(bounds.wall.as_millis()).unwrap_or(u64::MAX));
    if let Some(r) = &ready {
        // `validate` read the topology's parts already, so the table is there.
        v.lifecycle = r.topology.lifecycle_banner().unwrap_or_default();
    }
    v.twin = Some(twin);
    // What judged the boot, as each tool reported it (`AET-WO-2205` §1.1).
    if let Some(build) = build.filter(|_| ready.is_some()) {
        use aethelgard_chaos::campaign::{ENGINE, RENODE};
        // The version alone, never the commit: the archive header seeds the
        // state-sequence hash (`chaos/src/replay.rs`), which the verdict, and
        // so a committed MANIFEST.json, binds (`AET-WO-1802` §7 stop 2).
        v.tools
            .push((ENGINE, aethelgard_cli::identity::VERSION.to_owned()));
        v.tools.push((RENODE, build));
    }
    if let Some((records, faults)) = analog {
        v.analog = Some(records);
        v.faults = Some(faults);
    }
    if let Some((solved, report)) = droop_report {
        v.droop = Some(report);
        v.sandbox.unmet(solved.sandbox.uid_boundary_unmet);
        tools.extend(solved.tools.iter().cloned());
    }
    // One bridge ran each step: a step that named another version is a
    // stop, never a choice between them.
    tools.sort();
    tools.dedup();
    if let Some(w) = tools.windows(2).find(|w| w[0].0 == w[1].0) {
        return Err(run::Stop::tool_error(
            w[0].0,
            format!(
                "reported two versions in one run: `{}`, `{}`",
                w[0].1, w[1].1
            ),
        ));
    }
    v.tools.extend(tools);
    v.tools.sort();
    Ok(v)
}

/// The platform the boot loads, and what Renode must list once it has.
#[derive(Clone)]
struct Booted {
    path: PathBuf,
    /// Every solved peripheral, and each device the fault decision left in,
    /// each by the kind Renode lists it as: a guarded instance by its guard's
    /// (B6, `spi1 (GuardedSTM32H7_SPI)`).
    instances: Vec<(String, String)>,
    /// A guarded run's overlay copy, release and guarded instances.
    guarded: Option<aethelgard_cli::records::GuardedRun>,
    /// A guarded run's loaded text's sha256, which a foreign archive names
    /// as its `platform` (Q2, ruled 2026-11-30T11:37Z): what ran, never the
    /// stock file's. `None` for a stock run, whose archive names its input.
    guarded_sha256: Option<String>,
    /// A guarded run's twin entries, in load order (`AET-WO-4420` Amendment 1); none for a stock run.
    twin: Vec<verdict::TwinEntry>,
}

impl Booted {
    /// The `platform` a foreign archive names (Q2): the guarded text's hash
    /// on a guarded run, else `input`'s, the file given.
    fn archived<'a>(&'a self, input: &'a String) -> &'a String {
        self.guarded_sha256.as_ref().unwrap_or(input)
    }
}

/// Measures every I2C line, then writes the platform the boot loads: the
/// emission for the specification with the pass's fault decision, which
/// declares no device on a faulted bus. The firmware still reads those
/// devices, so the boot's expected reads keep them (`AET-WO-2202`'s judge
/// then sees the timeout). The bridge works in a directory of its own, so
/// it can touch none of the copies Renode reads.
fn analog_pass(
    r: &Ready,
    scratch: &Scratch,
    guard: Guard<'_>,
) -> Result<(analog::Pass, Booted), run::Stop> {
    let held = analog::Held {
        scenario: &r.scenario,
        lines: &r.held,
    };
    let pass = analog::pass(
        &r.topology,
        &held,
        &scratch.root.join("bridge"),
        &scratch.root.join("status-bridge"),
    )?;
    let faulted = pass.faulted();
    let (text, guarded) = booted_text(r, &faulted, guard)?;
    let guarded_sha256 = guarded
        .as_ref()
        .map(|_| input::hex(<sha2::Sha256 as sha2::Digest>::digest(text.as_bytes())));
    let instances = listed(
        aethelgard_twin::platform::instances(&r.topology, &faulted, &r.absent)
            .map_err(twin_stop)?,
        guarded.as_ref().map(|g| &g.guarded),
    );
    let booted = scratch.tool.join("platform-booted.repl");
    fs::write(&booted, text).map_err(|e| {
        run::Stop::tool_error(
            "aethelgard",
            format!("cannot write the booted platform: {e}"),
        )
    })?;
    let twin = match (&guarded, guard) {
        (Some(g), Some((_, release))) => tviburi::stock_files(&renode_tool()?.root)
            .and_then(|stock| tviburi::entries(release, &g.loaded, &stock))
            .map_err(|message| run::Stop {
                code: EXIT_TOOL_UNAVAILABLE,
                kind: "TviburiUnbound",
                id: Some(aethelgard_twin::tviburi::DIR.to_owned()),
                message,
            })?,
        _ => Vec::new(),
    };
    let guarded = match (guarded, guard) {
        (Some(g), Some((_, release))) => Some(aethelgard_cli::records::GuardedRun {
            overlay: overlay_copy(&scratch.tool, &release.overlay)?,
            release: release.bound.release.clone(),
            guarded: g.guarded,
        }),
        _ => None,
    };
    Ok((
        pass,
        Booted {
            path: booted,
            instances,
            guarded,
            guarded_sha256,
            twin,
        },
    ))
}

/// Each instance by the kind Renode lists it as: a guarded one by its
/// guard's (B6). A type not of the form `Tviburi.<guard>` is the records'
/// own `tviburi_guard_mismatch`, and the listing then lacks it as well.
fn listed(
    instances: Vec<aethelgard_twin::platform::Instance>,
    guarded: Option<&std::collections::BTreeMap<String, String>>,
) -> Vec<(String, String)> {
    instances
        .into_iter()
        .map(|i| match guarded.and_then(|g| g.get(&i.name)) {
            Some(ty) => {
                let kind = aethelgard_cli::records::guard_name(ty).unwrap_or(ty);
                (i.name, kind.to_owned())
            }
            None => (i.name, i.model),
        })
        .collect()
}

/// The text the boot loads (`AET-WO-2200` §1.4): the emission for the
/// specification with the fault decision, and on a guarded run that text
/// rewritten by the release's class map, with no line of ours left on a name
/// it cancels. The writer and [`booted_is_emitted`] both build it here.
fn booted_text(
    r: &Ready,
    faulted: &std::collections::BTreeSet<String>,
    guard: Guard<'_>,
) -> Result<(String, Option<aethelgard_twin::guard::Guarded>), run::Stop> {
    let text =
        aethelgard_twin::platform::emit_opened(&r.topology, faulted, &r.absent, &r.motors_open)
            .map_err(twin_stop)?;
    let Some((opted, release)) = guard else {
        return Ok((text, None));
    };
    let map = aethelgard_twin::guard::ClassMap {
        manifest: &release.manifest,
        restates: &release.restates,
    };
    let g = aethelgard_twin::guard::guard(&text, &r.topology, &map, &opted.board, &opted.skip)
        .map_err(twin_stop)?;
    none_left(&g)?;
    Ok((g.text.clone(), Some(g)))
}

/// `TviburiLeftOnCancelled` (B1, B7): a line of ours that names an entry the
/// class map cancels binds to it with no error (Tviburi `RUL-09` (b)), so
/// the run is refused, naming the first.
fn none_left(g: &aethelgard_twin::guard::Guarded) -> Result<(), run::Stop> {
    match aethelgard_twin::guard::left_on_cancelled(&g.text, &g.own).as_slice() {
        [] => Ok(()),
        left => Err(run::Stop {
            code: EXIT_INVALID_SPEC,
            kind: "TviburiLeftOnCancelled",
            id: None,
            message: format!(
                "{} line(s) of ours name an entry the class map cancels, the first `{}`",
                left.len(),
                left[0]
            ),
        }),
    }
}

/// The bound overlay (`A2`), written into the scratch beside our models and
/// read back: the copy Renode includes must be the bytes [`tviburi::find`]
/// bound to the `MANIFEST`, as the work order's acceptance asks before the
/// `include`.
fn overlay_copy(dir: &Path, bound: &[u8]) -> Result<PathBuf, run::Stop> {
    let path = dir.join("Tviburi.cs");
    let written = |e: io::Error| {
        run::Stop::tool_error(
            "aethelgard",
            format!("cannot write Tviburi's overlay into the scratch: {e}"),
        )
    };
    fs::write(&path, bound).map_err(written)?;
    same_overlay(&fs::read(&path).map_err(written)?, bound)?;
    Ok(path)
}

/// `TviburiUnbound`: the overlay's copy hashes to other than the bound bytes.
fn same_overlay(copy: &[u8], bound: &[u8]) -> Result<(), run::Stop> {
    let sha = |b: &[u8]| input::hex(<sha2::Sha256 as sha2::Digest>::digest(b));
    let (copy, bound) = (sha(copy), sha(bound));
    if copy == bound {
        return Ok(());
    }
    Err(run::Stop {
        code: EXIT_TOOL_UNAVAILABLE,
        kind: "TviburiUnbound",
        id: Some(aethelgard_twin::tviburi::DIR.to_owned()),
        message: format!(
            "the overlay's copy hashes to sha256 `{copy}`, not the bound overlay's `{bound}`"
        ),
    })
}

/// The models of our own `platform` declares (`AET-WO-4220` D6), each written
/// from `aethelgard_renode_models` into `dir/models/`, read back and hashed:
/// - `ModelUnpinned`: the header names a model or sha256 the twin does not
///   pin, or a device is declared as one the header does not name;
/// - `ModelPinMismatch`: the copy's bytes do not hash to the pin.
///
/// Returns the copies' paths, in the header's order.
fn own_models(platform: &Path, dir: &Path) -> Result<Vec<PathBuf>, run::Stop> {
    // Lossy: a header line and a device line are ASCII either way, and a
    // platform Renode would read is not refused here for another byte.
    let bytes = fs::read(platform)
        .map_err(|e| run::Stop::unreadable(format!("cannot read the platform: {e}")))?;
    let named = aethelgard_twin::platform::own_models(&String::from_utf8_lossy(&bytes))
        .map_err(|e| run::Stop::refused(e.kind(), e.to_string()))?;
    if named.is_empty() {
        return Ok(Vec::new());
    }
    let to = dir.join("models");
    let written = |e: io::Error| {
        run::Stop::tool_error(
            "aethelgard",
            format!("cannot write a model of our own into the scratch: {e}"),
        )
    };
    fs::create_dir(&to).map_err(written)?;
    let mut out = Vec::new();
    for m in named {
        // `own_models` named only pinned models, each with a source.
        let (file, pin, text) = (m.file, m.sha256, m.source);
        if text.is_empty() {
            return Err(run::Stop::refused(
                "ModelUnpinned",
                format!("`{}` has no source in this build", m.renode),
            ));
        }
        let path = to.join(file);
        fs::write(&path, text).map_err(written)?;
        let back = fs::read(&path).map_err(written)?;
        // Ruling D6: the copy hashed again as written, since a scratch a tool
        // can reach is not trusted ([`copy_is_pinned`]).
        copy_is_pinned(file, &back, pin)?;
        out.push(path);
    }
    Ok(out)
}

/// `ModelPinMismatch` when a model's copy, read back, does not hash to its
/// pin. The bytes written and the pin come from one build, so only a planted
/// pin reaches it (`AET-WO-4418` T9, ruled Q8).
fn copy_is_pinned(file: &str, back: &[u8], pin: &str) -> Result<(), run::Stop> {
    let sha = input::hex(<sha2::Sha256 as sha2::Digest>::digest(back));
    if sha == pin {
        return Ok(());
    }
    Err(run::Stop::refused(
        "ModelPinMismatch",
        format!(
            "the copy of `{}/{file}` hashes to sha256 `{sha}`, not its pin `{pin}`",
            aethelgard_twin::model::OWN_DIR
        ),
    ))
}

/// `PlatformNotEmitted` for the file the boot loads: it must be the
/// emission for the specification plus the fault decision as recorded in
/// the verdict's `faults`, on a guarded run rewritten by the class map
/// ([`booted_text`]), read again just before Renode starts.
fn booted_is_emitted(
    booted: &Path,
    r: &Ready,
    pass: &analog::Pass,
    guard: Guard<'_>,
) -> Result<(), run::Stop> {
    let topology = &r.topology;
    let want = booted_text(r, &pass.faulted(), guard)?.0;
    // `platform-booted.repl` in the tool's directory (`analog_pass`), after
    // `renode --version` ran there: read beneath it (`AET-WO-4419`).
    let have = run::tool_file(
        booted.parent().unwrap_or(Path::new("/")),
        booted,
        input::MAX_INPUT_BYTES,
    )
    .map_err(|e| run::Stop::unreadable(format!("the booted platform {e}")))?;
    if have != want.as_bytes() {
        return Err(run::Stop::refused(
            "PlatformNotEmitted",
            format!(
                "the platform the boot would load is not the emission for specification {} with the recorded fault decision",
                topology.specification_sha256
            ),
        ));
    }
    Ok(())
}

fn boot_report(
    r: &Ready,
    plan: &renode::BootPlan<'_>,
    observed: Option<&renode::Observed>,
) -> verdict::Boot {
    use verdict::word;
    verdict::Boot {
        firmware: verdict::FirmwareReport {
            path: r.firmware.original.display().to_string(),
            sha256: r.firmware.sha256.clone(),
            image_sha256: r.image_sha256.clone(),
        },
        specification_sha256: r.specification_sha256.clone(),
        seed: aethelgard_twin::boot::SEED,
        virtual_time_ns: r.virtual_ns,
        window: aethelgard_twin::boot::WINDOW,
        mips: observed.map(|o| o.mips),
        instructions: verdict::Expected {
            expected: plan.instructions(),
            observed: observed.map(|o| o.instructions),
        },
        pc: observed.map(|o| word(o.pc)),
        boot_word: verdict::Word {
            address: word(r.boot_word),
            expected: word(aethelgard_twin::boot::BOOT_MAGIC),
            observed: observed.map(|o| word(o.boot_word)),
        },
        brown_out: verdict::BrownOutReport {
            level: r.image.brown_out.level,
            address: word(r.image.brown_out.word_at),
            mask: word(r.image.brown_out.mask),
            expected: word(r.image.brown_out.expected()),
            observed: observed.map(|o| word(o.brown_out)),
            flash_access: observed.and_then(|o| o.flash_access.clone()),
        },
        registers: r
            .image
            .registers
            .iter()
            .enumerate()
            .map(|(i, reg)| verdict::RegisterReport {
                name: reg.name.clone(),
                address: word(reg.address),
                mask: word(reg.mask),
                expected: word(
                    observed
                        .and_then(|o| o.register_expected.get(i).copied())
                        .unwrap_or(reg.value),
                ),
                observed: observed.map(|o| word(o.registers[i])),
            })
            .collect(),
        // `AET-WO-4418` T2: a non-foreign boot's `MOE` is judged from the
        // access log (`drive_access`), so it is no longer unobservable.
        unobservable: {
            let judged = r.image.drives.judged();
            r.image
                .unobservable
                .iter()
                .filter(|u| !judged.contains(u))
                .cloned()
                .collect()
        },
        i2c: r
            .image
            .identity
            .checks
            .iter()
            .enumerate()
            .filter_map(|(i, c)| match c.wire {
                aethelgard_twin::boot::Wire::I2c { address } => Some(verdict::I2cReport {
                    reference: c.reference.clone(),
                    address: format!("{address:#04x}"),
                    step: c.label,
                    register: bytes(&c.write),
                    width: c.width,
                    expected: format!("{:#x}", c.expected),
                    mask: format!("{:#x}", c.mask),
                    observed: observed.map(|o| format!("{:#x}", o.records[i].1)),
                    status: observed.map(|o| renode::status_name(&c.wire, o.records[i].0)),
                }),
                aethelgard_twin::boot::Wire::Spi { .. } => None,
            })
            .collect(),
        i2c_witness: r
            .image
            .identity
            .checks
            .iter()
            .enumerate()
            .filter(|(_, c)| matches!(c.wire, aethelgard_twin::boot::Wire::I2c { .. }))
            .map(|(i, c)| {
                verdict::WitnessReport::of(
                    c,
                    observed.and_then(|o| o.witnesses[i].clone()),
                    observed
                        .map(|o| o.absent[i].iter().map(|a| format!("{a:#04x}")).collect())
                        .unwrap_or_default(),
                )
            })
            .collect(),
        spi: r
            .image
            .identity
            .checks
            .iter()
            .enumerate()
            .filter_map(|(i, c)| match &c.wire {
                aethelgard_twin::boot::Wire::Spi { select, address } => Some(verdict::SpiReport {
                    reference: c.reference.clone(),
                    peripheral: c.peripheral.clone(),
                    select: select.clone(),
                    address: format!("{address:#04x}"),
                    step: c.label,
                    command: bytes(&c.write),
                    width: c.width,
                    expected: format!("{:#x}", c.expected),
                    mask: format!("{:#x}", c.mask),
                    observed: observed.map(|o| format!("{:#x}", o.records[i].1)),
                    status: observed.map(|o| renode::status_name(&c.wire, o.records[i].0)),
                }),
                aethelgard_twin::boot::Wire::I2c { .. } => None,
            })
            .collect(),
        not_witnessable: not_witnessable_report(plan, observed),
        spi_witness: r
            .image
            .identity
            .checks
            .iter()
            .enumerate()
            .filter(|(_, c)| matches!(c.wire, aethelgard_twin::boot::Wire::Spi { .. }))
            .map(|(i, c)| verdict::SpiWitnessReport {
                peripheral: c.peripheral.clone(),
                reference: c.reference.clone(),
                step: c.label,
                device: c.device.clone(),
                expected: c.witness.clone().unwrap_or_default(),
                observed: observed.and_then(|o| o.witnesses[i].clone()),
                unrouted: observed.map(|o| o.unrouted[i].clone()).unwrap_or_default(),
            })
            .collect(),
        icsr: observed.map(|o| word(o.icsr)),
        motor: plan
            .motors
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let mut report = verdict::MotorReport::new(m, observed.map(|o| &o.motors[i]));
                report.level = m.idle_high.map(|high| {
                    let w = observed
                        .and_then(|o| o.levels.iter().find(|w| w.label == m.observer.label));
                    verdict::LevelReport {
                        idle: verdict::level_name(high),
                        settle_ns: w.and_then(|w| w.settle_ns),
                        rises_after: w.map(|w| w.rises_after),
                        falls_after: w.map(|w| w.falls_after),
                        end_level: w.and_then(|w| w.end_level).map(verdict::level_name),
                        status: w.map(|w| w.status),
                    }
                });
                report
            })
            .collect(),
        gpio: gpio_reports(&r.pins, observed),
        adc: r
            .pins
            .analog
            .iter()
            .enumerate()
            .map(|(k, a)| {
                let w = observed.and_then(|o| o.adc.get(k));
                verdict::AdcReport {
                    net: a.net.clone(),
                    pin: a.pin.clone(),
                    peripheral: a.peripheral.clone(),
                    channel: a.channel,
                    bits: a.bits,
                    microvolts: a.microvolts,
                    held: a.held,
                    expected: a.code,
                    status: w.map(|w| w.status),
                    reads: w.map(|w| w.reads),
                    observed: w.and_then(|w| w.code),
                    residual: verdict::ADC_RESIDUAL,
                }
            })
            .collect(),
        serial: plan
            .serial
            .iter()
            .enumerate()
            .map(|(i, s)| verdict::SerialReport::new(s, observed.map(|o| &o.serial[i])))
            .collect(),
        boot_word_ns: observed.and_then(|o| o.boot_word_ns),
        stops: observed
            .map(|o| {
                o.timers
                    .iter()
                    .filter_map(|t| Some((t, t.anchor?, t.stop.as_ref()?)))
                    .map(|(t, (_, _, anchor_ns), s)| {
                        let prefix = format!("TIM{}.", t.timer);
                        verdict::StopReport {
                            timer: format!("TIM{}", t.timer),
                            anchor_ns,
                            at_ns: s.at_ns,
                            read_back: r
                                .image
                                .registers
                                .iter()
                                .filter(|reg| reg.name.starts_with(&prefix))
                                .zip(s.words.iter().map(Some).chain(std::iter::repeat(None)))
                                .map(|(reg, got)| verdict::RegisterReport {
                                    name: reg.name.clone(),
                                    address: word(reg.address),
                                    mask: word(reg.mask),
                                    expected: word(reg.value),
                                    observed: got.map(|&g| word(g)),
                                })
                                .collect(),
                            cr1_after: s.cleared.map(word),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default(),
        residuals: plan
            .motors
            .iter()
            .any(|m| m.observer.protocol.bit_rate().is_some())
            .then_some(verdict::DSHOT_STOP_RESIDUAL)
            .into_iter()
            .chain(
                r.pwr
                    .is_some()
                    .then_some(aethelgard_twin::serial::PWR_RESIDUAL),
            )
            .chain(
                r.clock
                    .is_some()
                    .then_some(aethelgard_twin::hse::HSE_RESIDUAL),
            )
            .collect(),
        executable: plan.executable.to_vec(),
    }
}

/// A pin device's GPIO signals, outputs then inputs, as the plan and the
/// witnesses give them (`AET-WO-1211c`).
fn gpio_reports(
    pins: &aethelgard_twin::pins::Pins,
    observed: Option<&renode::Observed>,
) -> Vec<verdict::GpioReport> {
    let outputs = pins.outputs.iter().map(|o| {
        (
            o.net.as_str(),
            o.pin.as_str(),
            "output",
            o.high,
            None,
            false,
        )
    });
    let inputs = pins.inputs.iter().map(|i| {
        (
            i.net.as_str(),
            i.pin.as_str(),
            "input",
            i.high,
            Some(verdict::level_name(i.active_high)),
            i.held,
        )
    });
    outputs
        .chain(inputs)
        .enumerate()
        .map(|(k, (net, pin, direction, high, active, held))| {
            let w = observed.and_then(|o| o.gpio.get(k));
            verdict::GpioReport {
                net: net.to_owned(),
                pin: pin.to_owned(),
                direction,
                level: verdict::level_name(high),
                active,
                held,
                status: w.map(|w| w.status),
                bsrr: w.and_then(|w| w.bsrr).map(verdict::word),
                ordered: w.and_then(|w| w.ordered),
                read: w.and_then(|w| w.level).map(|l| verdict::level_name(l == 1)),
                residual: verdict::GPIO_RESIDUAL,
            }
        })
        .collect()
}

/// The boot's unmodelled identity reads (`AET-WO-4241`), or `None` when the
/// board has none.
fn not_witnessable_report(
    plan: &renode::BootPlan<'_>,
    observed: Option<&renode::Observed>,
) -> Option<verdict::NotWitnessableReport> {
    let reads: Vec<verdict::NotWitnessableRead> = plan
        .image
        .identity
        .unmodelled
        .iter()
        .enumerate()
        .filter_map(|(j, u)| {
            let n = u.identity.as_ref()?;
            let seen = observed.and_then(|o| o.unmodelled.get(j));
            let on = match &u.wire {
                aethelgard_twin::boot::Wire::I2c { address } => {
                    format!("{} {address:#04x}", u.peripheral)
                }
                aethelgard_twin::boot::Wire::Spi { select, .. } => {
                    format!("{} {select}", u.peripheral)
                }
            };
            Some(verdict::NotWitnessableRead {
                reference: u.reference.clone(),
                part: u.part.clone(),
                on,
                register: bytes(&n.write),
                width: n.width,
                table_value: format!("{:#x}", n.expected),
                status: seen.map(|s| renode::status_name(&u.wire, s.record.0)),
                observed: seen.map(|s| format!("{:#x}", s.record.1)),
                cost_ns: seen.and_then(renode::Unwitnessed::cost_ns),
            })
        })
        .collect();
    if reads.is_empty() {
        return None;
    }
    let total_ns = reads.iter().map(|r| r.cost_ns).sum::<Option<u64>>();
    Some(verdict::NotWitnessableReport {
        count: reads.len(),
        reads,
        total_ns,
        twin_limit: verdict::NOT_WITNESSABLE_LIMIT,
    })
}

/// Bytes as the verdict writes them: `0xef 0xc8`.
fn bytes(write: &[u8]) -> String {
    let each: Vec<String> = write.iter().map(|b| format!("{b:#04x}")).collect();
    each.join(" ")
}

fn validate(file: Option<&Path>) -> ExitCode {
    match read_spec(file).and_then(|(spec, sha256)| {
        checks(&spec, &sha256)?;
        Ok((spec, sha256))
    }) {
        Ok((spec, _)) => emit(
            &ValidReport {
                ok: true,
                project_name: &spec.project_name,
                voltage_domains: spec.voltage_domains.len(),
                net_constraints: spec.net_constraints.len(),
                lifecycle: spec.lifecycle_banner().unwrap_or_default(),
                hse_load: hse_load(&spec),
            },
            0,
        ),
        Err((refusal, code)) => refused(&refusal, code),
    }
}

/// `AET-WO-4425`: the checks `validate` runs after the parse, in its order,
/// each refusal with its exit code. The one function both `validate` and
/// `verify` call, so the two refuse alike (`INV-06`, `4424` F11).
pub(crate) fn checks(spec: &Specification, sha256: &str) -> Result<(), (Refusal, u8)> {
    let invalid = |r| (r, EXIT_INVALID_SPEC);
    drawable(spec).map_err(invalid)?;
    acknowledgements_current(spec, sha256, mcu_pin_table)?;
    conditions_current(spec).map_err(invalid)?;
    drawing_holds(spec, sha256).map_err(invalid)
}

/// `UnknownPart` for `part`, in `pin_table`'s own words, `id` the part.
fn unknown_part(part: &str) -> Refusal {
    let err = aethelgard_svd_hal::PinTableError::UnknownPart {
        part: part.to_owned(),
    };
    Refusal::new(err.kind(), Some(part), err.to_string())
}

/// `AET-WO-4428` (3): the one mapping of `pin_table`'s refusals, for every
/// path that loads the MCU's table; each caller keeps its own surface. An
/// unknown part is the specification's (exit `2`, `id` the part, D3-i); any
/// other kind is the vendored table failing its own check, which only a
/// corrupted build causes (exit `70`).
pub(crate) fn mcu_pin_table(part: &str) -> Result<aethelgard_ir::PinTable, (Refusal, u8)> {
    aethelgard_svd_hal::pin_table(part).map_err(|err| pin_table_refusal(part, &err))
}

/// [`mcu_pin_table`]'s refusal for `err`, apart so a test can hand it the
/// kinds only a corrupted build produces.
fn pin_table_refusal(part: &str, err: &aethelgard_svd_hal::PinTableError) -> (Refusal, u8) {
    match err {
        aethelgard_svd_hal::PinTableError::UnknownPart { .. } => {
            (unknown_part(part), EXIT_INVALID_SPEC)
        }
        _ => (
            Refusal::new(
                err.kind(),
                None,
                format!("the pin table is unusable: {err}"),
            ),
            EXIT_INTERNAL,
        ),
    }
}

/// Prints `refusal` and returns `code`, by [`refused_to`]'s rule.
pub(crate) fn refused(refusal: &Refusal, code: u8) -> ExitCode {
    refused_as(refusal, &refusal.error.message, code)
}

/// [`refused`] for a refusal of another shape (`verify`'s), with its message.
pub(crate) fn refused_as(report: &impl Serialize, message: &str, code: u8) -> ExitCode {
    ExitCode::from(on_streams(|out, err| {
        refused_to(out, err, report, message, code)
    }))
}

/// `AET-WO-4429` (ii), ruled 2026-12-26T21:12Z: the one rule for what a
/// refusal prints. Its JSON line on stdout, at every exit; at exit `70` its
/// message on stderr too, as `aethelgard: <message>`, as every exit-70 path
/// with no refusal to print gives its reason (the CLI README's exit-code
/// table). Every refusal the CLI prints comes here (`stopped`, `refused`,
/// `verify`'s and `campaign`'s `refuse`).
fn refused_to(
    out: &mut dyn Write,
    err: &mut dyn Write,
    report: &impl Serialize,
    message: &str,
    code: u8,
) -> u8 {
    if code == EXIT_INTERNAL {
        diagnose_to(err, message);
    }
    emit_to(out, err, report, code)
}

/// `AET-WO-4428` D4: a ledger that cannot be built is an internal defect,
/// exit `70` with the error's own kind, whether or not acknowledgements
/// exist; never `UnwitnessedAcknowledgementStale`. `verify`'s own ledger
/// step refuses by it too (`AET-WO-4429`).
pub(crate) fn ledger_unbuilt(e: &aethelgard_cli::ledger::LedgerError) -> (Refusal, u8) {
    (Refusal::new(e.kind(), e.id(), e.message()), EXIT_INTERNAL)
}

/// A refusal and its exit code, as a tool subcommand's `Stop`.
pub(crate) fn stop_of((refusal, code): (Refusal, u8)) -> run::Stop {
    run::Stop {
        code,
        kind: refusal.error.kind,
        id: refusal.error.id,
        message: refusal.error.message,
    }
}

/// `AET-WO-1210` (`AET-WO-1209` §1.3, rule 3): on a drawn board, every
/// device's part is one the emitter has an arm for, read from the emitter's
/// own set (`aethelgard_eda::schematic::KNOWN_PARTS`, held to the arms by
/// `AET-WO-1316`'s tests), so `emit`'s `UnknownPart` is refused before any
/// board. A specification that declares `board.drawn: false` is not held.
fn drawable(spec: &Specification) -> Result<(), Refusal> {
    let arms: Vec<&str> = aethelgard_eda::schematic::KNOWN_PARTS.split(", ").collect();
    spec.drawable_parts(&arms)
        .map_err(|e| Refusal::new(e.kind(), e.id(), e.to_string()).at(e.path()))
}

/// `AET-WO-1210` §1.4: a specification that declares `board.drawn: false`
/// draws no board, so `command` (`emit`, `extract` or `verify`) refuses it by
/// name before it solves, draws or reads anything. `generate` writes its
/// firmware and twin artifacts and no `kicad/` (F1).
pub(crate) fn draws_a_board(spec: &Specification, command: &str) -> Result<(), Refusal> {
    if spec.board.drawn {
        return Ok(());
    }
    Err(Refusal::new(
        "DrawsNoBoard",
        Some(&spec.project_name),
        format!(
            "`{}` declares `board.drawn: false`, a twin stand-in no board is drawn from, so `{command}` refuses it",
            spec.project_name
        ),
    )
    .at(Some("board.drawn")))
}

/// The checks that judge the drawn design, [`outline_holds`] then
/// [`loads_drawn`], read one drawing: solved and drawn once, and only when
/// either has something to judge (`AET-WO-1316`). Drawing the parts needs
/// the solve: a specification that does not solve, or that the emitter
/// refuses, is left to `solve` and `emit` to refuse by their names, as
/// `validate` always has.
fn drawing_holds(spec: &Specification, sha256: &str) -> Result<(), Refusal> {
    let loads = spec.power.iter().flat_map(|p| &p.loads);
    let limits = spec.board.drawn && spec.power.iter().any(|p| !p.drop_limits.is_empty());
    if spec.board.max_outline_um.is_none()
        && !limits
        && loads.clone().all(|l| l.reference.is_none())
    {
        return Ok(());
    }
    let Some((table, topology)) = quiet_solve(spec, sha256) else {
        return Ok(());
    };
    let Ok(drawing) = aethelgard_eda::schematic::Drawing::of(spec, &topology, &table) else {
        return Ok(());
    };
    outline_holds(&drawing)?;
    loads_drawn(spec, &drawing)?;
    limits_loaded(spec, &drawing)
}

/// `AET-WO-4425` (roadmap §7.1 L1446, Q5 ruled 2026-12-25T08:05Z): a
/// `power.drop_limits` entry on a domain its load has no pin on (or no `GND`
/// pin) judges nothing, and `extract`'s supply gate refuses it by name
/// (`aethelgard_eda::supply`, `SupplyTerminalMissing`), after the board is
/// emitted and read. The load and its pins are the drawing's, as the emitter
/// draws them, so `validate` names it first, with the gate's kind and
/// message, on a drawn board (only a drawn board reaches the gate); the gate
/// stays as the late guard. The load and the message are the gate's own
/// (`aethelgard_eda::supply::load_of` and `no_pin_message`, `AET-WO-4428`): a
/// radio module on its own rail, apart from the MCU's, is the load there; on
/// any other domain, the MCU. The MCU is found in the drawing, not the board.
fn limits_loaded(
    spec: &Specification,
    drawing: &aethelgard_eda::schematic::Drawing,
) -> Result<(), Refusal> {
    let Some(power) = spec.power.as_ref().filter(|_| spec.board.drawn) else {
        return Ok(());
    };
    let drawn = drawing.drawn_nets();
    // the gate refuses a design with no MCU by its own name
    let Some(mcu) = drawn.keys().find(|r| {
        drawing
            .pins(r)
            .is_some_and(|p| p.symbol.starts_with("MCU_"))
    }) else {
        return Ok(());
    };
    for (i, limit) in power.drop_limits.iter().enumerate() {
        let d = &limit.domain;
        let load = aethelgard_eda::supply::load_of(spec, d, mcu);
        for side in [d.as_str(), "GND"] {
            if !drawn.get(&load).is_some_and(|nets| nets.contains(side)) {
                return Err(Refusal::new(
                    aethelgard_cli::check_kinds::SUPPLY_TERMINAL_MISSING,
                    Some(d),
                    aethelgard_eda::supply::no_pin_message(&load, side, d),
                )
                .at(Some(&format!("power.drop_limits[{i}].domain"))));
            }
        }
    }
    Ok(())
}

/// `AET-WO-1313` §2.1: a declared `board.max_outline_um` that cannot hold
/// the parts at all (one keep-out box, or their sum, against the bound less
/// its margins) is refused by name before any placement, by the emitter's
/// own judgement (`aethelgard_eda::schematic::Drawing::bound_holds`).
fn outline_holds(drawing: &aethelgard_eda::schematic::Drawing) -> Result<(), Refusal> {
    use aethelgard_eda::schematic::EmitError;
    match drawing.bound_holds() {
        Err(e @ EmitError::OutlineTooSmall { .. }) => {
            Err(Refusal::new(e.kind(), e.id(), e.to_string()).at(Some("board.max_outline_um")))
        }
        _ => Ok(()),
    }
}

/// The pin table and solve the drawing checks judge, or `None` when either
/// is refused: `solve` and `emit` then refuse by their own names.
fn quiet_solve(
    spec: &Specification,
    sha256: &str,
) -> Option<(aethelgard_ir::PinTable, aethelgard_ir::SolvedTopology)> {
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).ok()?;
    let topology = aethelgard_ir::solve(spec, &table, sha256).ok()?;
    Some((table, topology))
}

/// `AET-WO-1209` D3, as ruled: each `power.loads` reference names a part the
/// emitter draws for this specification (`aethelgard_eda::schematic::Drawing::drawn_nets`),
/// such as a removed crossing's CS pull-up no longer; step 20a holds only the
/// form. `AET-WO-1209b`: and the part, as drawn, has a pin on the entry's
/// rail, such as a renumbered strap now on `GND` no longer. This holds every
/// form a reference takes (declared, the MCU, the reset switch, an
/// emitter-numbered `R<n>`/`C<n>`), since each names a drawn part. A wrong
/// part that is also on the rail stays unseen (a renumbered `R7`, still on
/// `VDD_3V3`: a roadmap §7.1 row).
fn loads_drawn(
    spec: &Specification,
    drawing: &aethelgard_eda::schematic::Drawing,
) -> Result<(), Refusal> {
    let Some(power) = &spec.power else {
        return Ok(());
    };
    let drawn = drawing.drawn_nets();
    // `AET-WO-4424`: a tied rail monitor draws its rail's current through its
    // tie, on its own sense net, so that net is on the rail for its row
    let tied = |r: &str, net: &str, rail: &str| {
        power.rail_monitors.iter().any(|m| {
            m.reference == r
                && m.tie.is_some()
                && m.rail == rail
                && net == aethelgard_ir::supervisor::sense_net(&m.reference)
        })
    };
    for (i, l) in power.loads.iter().enumerate() {
        let Some(r) = &l.reference else {
            continue;
        };
        let path = format!("power.loads[{i}].reference");
        let refuse = |kind, message| Err(Refusal::new(kind, Some(r), message).at(Some(&path)));
        match drawn.get(r) {
            None => {
                return refuse(
                    aethelgard_cli::check_kinds::LOAD_NAMES_UNDRAWN_PART,
                    format!(
                        "{path} on `{}` names `{r}`, which the emitter does not draw for this specification",
                        l.domain
                    ),
                );
            }
            Some(nets)
                if !nets.contains(&l.domain) && !nets.iter().any(|n| tied(r, n, &l.domain)) =>
            {
                let on: Vec<String> = nets.iter().map(|n| format!("`{n}`")).collect();
                return refuse(
                    aethelgard_cli::check_kinds::LOAD_PART_OFF_RAIL,
                    format!(
                        "{path} on `{d}` names `{r}`, which the emitter draws with no pin on `{d}`: its pins are on {}",
                        on.join(", "),
                        d = l.domain,
                    ),
                );
            }
            Some(_) => {}
        }
    }
    Ok(())
}

/// `AET-WO-4230` R1: every `acknowledge_unwitnessed` entry names only
/// fields the witness ledger has for its register and class, the ledger
/// computed as `verify` computes it (pin table, solve, the generator's field
/// list, the classification). With entries but no ledger (the part has no
/// pin table, the specification does not solve, or the generator refuses
/// it), the first entry stands for nothing and is refused.
/// `AET-WO-4418` I4: each acknowledged condition's `condition_sha256` is its
/// text's, as `verify` holds it.
fn conditions_current(spec: &Specification) -> Result<(), Refusal> {
    if spec.acknowledge_conditions.is_empty() {
        return Ok(());
    }
    let Ok(conditions) = aethelgard_cli::readiness::conditions(spec) else {
        return Ok(());
    };
    match aethelgard_cli::readiness::drifted(spec, &conditions) {
        Some((id, message)) => Err(Refusal::new(
            aethelgard_cli::readiness::DRIFTED,
            Some(&id),
            message,
        )),
        None => Ok(()),
    }
}

/// `table` loads the part's pin table: [`mcu_pin_table`], or a test's.
fn acknowledgements_current(
    spec: &Specification,
    sha256: &str,
    table: impl Fn(&str) -> Result<aethelgard_ir::PinTable, (Refusal, u8)>,
) -> Result<(), (Refusal, u8)> {
    use aethelgard_cli::ledger;
    let Some(first) = spec.acknowledge_unwitnessed.first() else {
        return Ok(());
    };
    // A `bypass` board is a true declaration this engine does not build
    // (`AET-WO-4240v` D-1): `validate` and `solve` accept it, and `generate`,
    // `emit`, `simulate` and `verify` refuse it as `CoreSupplyNotGenerated`
    // before any ledger is read. So no package, and no ledger, can rest on its
    // acknowledgements, and they are left unjudged here (adversarial pass A1).
    // The same holds for a declared HSE whose tree is not H1
    // (`HseNotGenerated`, `AET-WO-4240b`); an H1 board's are judged.
    if spec.mcu.core_supply.mode == aethelgard_ir::vos::CoreSupplyMode::Bypass {
        return Ok(());
    }
    // Why no ledger exists, by the step that failed, never by that step's
    // text: a solve refusal quotes the specification's own strings, which
    // must not reach this message (`AET-WO-1610` (5), adversarial review 1).
    // A table failing its own check, or a ledger that cannot be built, is an
    // internal defect, never a stale acknowledgement (`AET-WO-4428` D4).
    let why = match table(&spec.mcu.part) {
        Err(internal @ (_, EXIT_INTERNAL)) => return Err(internal),
        Err(_) => "the part has no pin table",
        Ok(table) => match aethelgard_ir::solve(spec, &table, sha256) {
            Err(_) => "`solve` refuses it; `aethelgard solve` names why",
            Ok(topology) => {
                if aethelgard_cli::generate::generable(&topology).is_err() {
                    return Ok(());
                }
                let l = ledger::build(&topology, &table).map_err(|e| ledger_unbuilt(&e))?;
                return match ledger::stale(&l, spec) {
                    None => Ok(()),
                    Some(s) => Err((
                        Refusal::new(ledger::Stale::KIND, Some(&s.register), s.message())
                            .at(Some(&s.path())),
                        EXIT_INVALID_SPEC,
                    )),
                };
            }
        },
    };
    Err((
        Refusal::new(
            ledger::Stale::KIND,
            Some(&first.register),
            // No ledger to quote, and the register is in `id`: the text holds
            // nothing the specification supplies (`AET-WO-1610` (5)).
            format!(
                "`acknowledge_unwitnessed[0]` acknowledges a register, but no witness ledger exists for this specification ({why}): an acknowledgement stands only for the ledger's rows (AET-WO-4230 R1)"
            ),
        )
        .at(Some("acknowledge_unwitnessed[0].fields")),
        EXIT_INVALID_SPEC,
    ))
}

/// `aethelgard solve --file`: read and validate as `validate` does, load the
/// part's pin table, solve, and print the `SolvedTopology` on one line (exit
/// 0). A specification the solver cannot realize is exit 2, with `claimants`.
/// `solve` prints the `SolvedTopology` alone on stdout, which
/// `generate hwdef --topology` and `check pinout --topology` read strictly;
/// its lifecycle banner goes to stderr, one line each (`AET-WO-1607` (6),
/// D1 ruled (b)).
fn solve(file: &Path) -> ExitCode {
    match solved(file) {
        Ok((spec, topology, _)) => {
            for line in spec.lifecycle_banner().unwrap_or_default() {
                eprintln!("{line}");
            }
            emit(&topology, 0)
        }
        Err(code) => code,
    }
}

/// Reads one `Specification` from a file, or stdin when `file` is `None`,
/// under the input cap, and validates it. Returns it with the sha256 of the bytes as read, or the
/// refusal and its exit code (2 or 3).
fn read_spec(file: Option<&Path>) -> Result<(Specification, String), (Refusal, u8)> {
    let input = read_input(file).map_err(|r| (r, EXIT_UNREADABLE))?;
    parse_spec(&input)
}

/// `AET-WO-1610` (4), D6 as ruled: serde's syntax error `err` on `input`,
/// when `input` is one JSON document and serde stopped at the `}` of an empty
/// object: an enum left `{}`, unit or data alike. The path is the JSON path
/// of that object, found by [`json_path_at`] at serde's own position; the
/// variants are the ones serde names when the object is re-read as
/// `{"": null}` (`unknown variant ``, expected …`), so no list is copied
/// here. `None` for any other syntax error.
fn variant_missing(
    input: &[u8],
    err: &serde_json::Error,
) -> Option<aethelgard_ir::IrValidationError> {
    well_formed(input).then_some(())?;
    // serde's line and column are 1-based, the column in bytes.
    let line_start = if err.line() == 1 {
        0
    } else {
        input
            .iter()
            .enumerate()
            .filter(|(_, b)| **b == b'\n')
            .nth(err.line() - 2)?
            .0
            + 1
    };
    let at = line_start + err.column().checked_sub(1)?;
    if input.get(at) != Some(&b'}') {
        return None;
    }
    let path = json_path_at(input, at)?;
    let named = [&input[..at], b"\"\": null", &input[at..]].concat();
    let expected = match serde_json::from_slice::<Specification>(&named) {
        Err(e) => e
            .to_string()
            .strip_prefix("unknown variant ``, ")
            .and_then(|m| m.rsplit_once(" at line "))
            .map(|(expected, _)| expected.to_owned()),
        Ok(_) => None,
    };
    Some(aethelgard_ir::IrValidationError::VariantMissing { path, expected })
}

/// Whether `input` is one JSON document: read whole as a `Value`, so its
/// strings are UTF-8 and its numbers in range, as RFC 8259 asks (serde's
/// `IgnoredAny` checks neither: adversarial review 2).
fn well_formed(input: &[u8]) -> bool {
    serde_json::from_slice::<serde_json::Value>(input).is_ok()
}

/// The JSON path (`a.b[2].c`) of the empty object whose `}` is at byte `at`
/// of the well-formed document `text`, or `None` when the innermost
/// container open at `at` is not an object with no key read yet.
fn json_path_at(text: &[u8], at: usize) -> Option<String> {
    enum Frame {
        Object(Option<String>),
        Array(usize),
    }
    let mut stack: Vec<Frame> = Vec::new();
    let mut key_next = false;
    let mut i = 0;
    while i < at {
        match text[i] {
            b'"' => {
                let mut j = i + 1;
                while text.get(j)? != &b'"' {
                    j += if text[j] == b'\\' { 2 } else { 1 };
                }
                if key_next && let Some(Frame::Object(key)) = stack.last_mut() {
                    *key = Some(serde_json::from_slice(&text[i..=j]).ok()?);
                    key_next = false;
                }
                i = j;
            }
            b'{' => {
                stack.push(Frame::Object(None));
                key_next = true;
            }
            b'[' => {
                stack.push(Frame::Array(0));
                key_next = false;
            }
            b'}' | b']' => {
                stack.pop();
                key_next = false;
            }
            b',' => match stack.last_mut() {
                Some(Frame::Array(n)) => *n += 1,
                Some(Frame::Object(_)) => key_next = true,
                None => {}
            },
            _ => {}
        }
        i += 1;
    }
    let Some(Frame::Object(None)) = stack.pop() else {
        return None;
    };
    // A key of letters, digits and `_` reads bare; any other is quoted as
    // JSON in brackets (`straps["P.M[1]"]`), so the path is never ambiguous.
    let plain =
        |k: &str| !k.is_empty() && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    let mut path = String::new();
    for frame in &stack {
        match frame {
            Frame::Object(Some(key)) if plain(key) => {
                if !path.is_empty() {
                    path.push('.');
                }
                path.push_str(key);
            }
            Frame::Object(Some(key)) => {
                path.push('[');
                path.push_str(&serde_json::to_string(key).ok()?);
                path.push(']');
            }
            Frame::Array(n) => path.push_str(&format!("[{n}]")),
            Frame::Object(None) => return None,
        }
    }
    (!path.is_empty()).then_some(path)
}

/// Parses and validates one `Specification` from bytes already read under the
/// cap, as `read_spec` does.
fn parse_spec(input: &[u8]) -> Result<(Specification, String), (Refusal, u8)> {
    // A specification of another version is refused by name before its shape
    // is judged: a version-1 file has no `board`, and nothing supplies one
    // (`AET-WO-4100`, `RUL-14`).
    #[derive(serde::Deserialize)]
    struct Version {
        schema_version: u32,
    }
    if let Ok(Version { schema_version }) = serde_json::from_slice::<Version>(input)
        && schema_version != aethelgard_ir::SPECIFICATION_SCHEMA_VERSION
    {
        // Every change it lacks, listed (`AET-WO-1215`); nothing is filled.
        let err = aethelgard_ir::versions::unsupported(schema_version);
        return Err((
            Refusal::new(err.kind(), err.id(), err.to_string()).lacking(schema_version),
            EXIT_INVALID_SPEC,
        ));
    }
    // Well-formed JSON of the wrong shape is an invalid specification;
    // anything that is not one JSON document is unreadable input. serde calls
    // an enum's object left `{}` a syntax error, though the file is one JSON
    // document: it is refused by its own kind and path (`AET-WO-1610` (4)).
    let spec: Specification = serde_json::from_slice(input).map_err(|err| {
        if let Some(e) = (err.classify() == Category::Syntax)
            .then(|| variant_missing(input, &err))
            .flatten()
        {
            (
                Refusal::new(e.kind(), e.id(), e.to_string()).at(e.path()),
                EXIT_INVALID_SPEC,
            )
        } else if err.classify() == Category::Data || well_formed(input) {
            (
                Refusal::new("SchemaViolation", None, err.to_string()),
                EXIT_INVALID_SPEC,
            )
        } else {
            (
                Refusal::new("InvalidJson", None, err.to_string()),
                EXIT_UNREADABLE,
            )
        }
    })?;
    spec.validate().map_err(|err| {
        let refusal = Refusal::new(err.kind(), err.id(), err.to_string()).at(err.path());
        let claimants = err.claimants();
        if claimants.is_empty() {
            (refusal, EXIT_INVALID_SPEC)
        } else {
            (refusal.claimed(claimants), EXIT_INVALID_SPEC)
        }
    })?;
    Ok((
        spec,
        input::hex(<sha2::Sha256 as sha2::Digest>::digest(input)),
    ))
}

/// Reads, validates, loads the pin table and solves. Every refusal is
/// printed here; the caller gets its exit code.
fn solved(
    file: &Path,
) -> Result<
    (
        Specification,
        aethelgard_ir::SolvedTopology,
        aethelgard_ir::PinTable,
    ),
    ExitCode,
> {
    let (spec, sha256) =
        read_spec(Some(file)).map_err(|(refusal, code)| refused(&refusal, code))?;
    let (topology, table) = solve_spec(&spec, &sha256)?;
    Ok((spec, topology, table))
}

/// Loads the pin table and solves a validated specification whose bytes
/// hash to `sha256`. Every refusal is printed here; the caller gets its
/// exit code.
fn solve_spec(
    spec: &Specification,
    sha256: &str,
) -> Result<(aethelgard_ir::SolvedTopology, aethelgard_ir::PinTable), ExitCode> {
    solve_spec_admitting(spec, sha256, &std::collections::BTreeSet::new())
}

/// [`solve_spec`] of a campaign scenario's specification: a pull-up rise
/// ceiling broken on a line in `injected`, which the scenario changed, is
/// admitted (`AET-WO-4418` I1).
fn solve_spec_admitting(
    spec: &Specification,
    sha256: &str,
    injected: &std::collections::BTreeSet<String>,
) -> Result<(aethelgard_ir::SolvedTopology, aethelgard_ir::PinTable), ExitCode> {
    let table = match mcu_pin_table(&spec.mcu.part) {
        Ok(table) => table,
        Err((refusal, code)) => return Err(refused(&refusal, code)),
    };
    match aethelgard_ir::solve_admitting(spec, &table, sha256, injected) {
        Ok(topology) => Ok((topology, table)),
        Err(err) => Err(emit(
            &Refusal::new(err.kind(), err.id(), err.to_string()).claimed(err.claimants()),
            EXIT_INVALID_SPEC,
        )),
    }
}

/// `aethelgard emit --file --out`: solve as `solve` does, emit the schematic,
/// bill of materials and placed board (`aethelgard_eda::schematic::emit`),
/// and write them into `out` as `<project_name>.kicad_sch`,
/// `<project_name>.bom.csv` and `<project_name>.kicad_pcb`.
fn emit_design(file: &Path, out: &Path) -> ExitCode {
    #[derive(Serialize)]
    struct Written {
        path: String,
        sha256: String,
    }
    #[derive(Serialize)]
    struct EmitReport {
        ok: bool,
        project_name: String,
        specification_sha256: String,
        /// The lifecycle banner (`AET-WO-1607` (6)); absent when it is empty.
        /// The verdict only: the KiCad files carry none.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        lifecycle: Vec<String>,
        schematic: Written,
        bill_of_materials: Written,
        board: Written,
        /// The capacitance ladder's choice, on a board that declares the
        /// fabricator's tolerances (`AET-WO-1314`).
        #[serde(skip_serializing_if = "Option::is_none")]
        capacitance_ladder: Option<serde_json::Value>,
        /// What the via ring rule changed that the specification did not
        /// declare.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        notes: Vec<String>,
    }

    let (spec, sha256) = match read_spec(Some(file)) {
        Ok(s) => s,
        Err((refusal, code)) => return refused(&refusal, code),
    };
    if let Err(r) = draws_a_board(&spec, "emit") {
        return emit(&r, EXIT_INVALID_SPEC);
    }
    let (topology, table) = match solve_spec(&spec, &sha256) {
        Ok(solved) => solved,
        Err(code) => return code,
    };
    if let Err(err) = aethelgard_cli::generate::generable(&topology) {
        return emit(
            &Refusal::new(err.kind(), None, err.to_string()),
            EXIT_INVALID_SPEC,
        );
    }
    let emission = match aethelgard_eda::schematic::emit(&spec, &topology, &table) {
        Ok(e) => e,
        Err(err @ aethelgard_eda::schematic::EmitError::Library(_)) => {
            return refused(&library_unusable(&err), EXIT_INTERNAL);
        }
        Err(err) => {
            return emit(
                &Refusal::new(err.kind(), err.id(), err.to_string()),
                EXIT_INVALID_SPEC,
            );
        }
    };
    let unwritable = |message: String| {
        emit(
            &Refusal::new("UnwritableOutput", None, message),
            EXIT_UNREADABLE,
        )
    };
    if let Err(e) = DirBuilder::new().recursive(true).mode(0o755).create(out) {
        return unwritable(format!("cannot create {}: {e}", out.display()));
    }
    let mut written = Vec::new();
    for (suffix, text) in [
        ("kicad_sch", &emission.schematic),
        ("bom.csv", &emission.bom),
        ("kicad_pcb", &emission.board),
    ] {
        let path = out.join(format!("{}.{suffix}", spec.project_name));
        // A symlink is never followed and a FIFO never waited on: only a new
        // or existing regular file is written.
        let opened = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o644)
            .custom_flags(
                (rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK).bits() as i32,
            )
            .open(&path)
            .and_then(|f| {
                if f.metadata()?.is_file() {
                    Ok(f)
                } else {
                    Err(io::Error::other("not a regular file"))
                }
            });
        let result = opened.and_then(|mut f| f.write_all(text.as_bytes()));
        if let Err(e) = result {
            return unwritable(format!("cannot write {}: {e}", path.display()));
        }
        written.push(Written {
            path: path.display().to_string(),
            sha256: input::hex(<sha2::Sha256 as sha2::Digest>::digest(text.as_bytes())),
        });
    }
    let board = written.pop().unwrap_or(Written {
        path: String::new(),
        sha256: String::new(),
    });
    let bill_of_materials = written.pop().unwrap_or(Written {
        path: String::new(),
        sha256: String::new(),
    });
    let schematic = written.pop().unwrap_or(Written {
        path: String::new(),
        sha256: String::new(),
    });
    emit(
        &EmitReport {
            ok: true,
            project_name: spec.project_name.clone(),
            specification_sha256: topology.specification_sha256.clone(),
            lifecycle: spec.lifecycle_banner().unwrap_or_default(),
            schematic,
            bill_of_materials,
            board,
            capacitance_ladder: emission.ladder.as_ref().map(|l| {
                let rung = aethelgard_eda::route::RUNGS[l.rung];
                let mut v = serde_json::json!({
                    "rung": l.rung,
                    "bounded_via_cost": rung.bounded_via_cost,
                    "bounded_first": rung.bounded_first,
                    "judged_by": "extract, run separately on the emitted board (RUL-20)",
                });
                if let Some((net, c, max)) = &l.smallest {
                    v["smallest_margin"] = serde_json::json!({
                        "net": net,
                        "c_bound_femtofarads": c,
                        "declared_femtofarads": max,
                    });
                }
                if !l.unrouted.is_empty() {
                    v["unrouted_rungs"] = serde_json::json!(l.unrouted);
                }
                if let Some((kind, message)) = &l.unjudged {
                    v["unjudged"] = serde_json::json!({"kind": kind, "message": message});
                }
                // `AET-WO-4411` (b): on a board with a buck, the pour
                // ladder's step and each buck's joined copper there
                if let Some((step, areas)) = &l.pour {
                    v["pour_step"] = serde_json::json!(step);
                    v["pour_square_permille"] = serde_json::json!(
                        step.checked_sub(1).map(|k| aethelgard_eda::route::POUR_STEPS[k])
                    );
                    v["buck_copper"] = areas
                        .iter()
                        .map(|(b, l, a, n)| {
                            serde_json::json!({"buck": b, "layer": l, "square_millimetres": a, "need": n})
                        })
                        .collect();
                }
                v
            }),
            notes: emission.notes.clone(),
        },
        0,
    )
}

/// `AET-WO-4429` D1 (review, ruled 2026-12-27T00:40Z): `emit`'s vendored
/// library failing its own check is refused by its kind, as `prove --spec`
/// refuses it, not only named on stderr.
fn library_unusable(err: &aethelgard_eda::schematic::EmitError) -> Refusal {
    Refusal::new(
        err.kind(),
        None,
        format!("the vendored library is unusable: {err}"),
    )
}

/// `AET-WO-4429` D1: `generate`'s vendored input failing its own check, by
/// its kind and `id`, as [`library_unusable`].
fn generator_input_unusable(err: &aethelgard_cli::generate::GenerateError) -> Refusal {
    Refusal::new(
        err.kind(),
        err.id(),
        format!("a vendored generator input is unusable: {err}"),
    )
}

/// Everything `generate` writes for a solved specification, and the sha256
/// of the topology. Every refusal is printed here; the caller gets its exit
/// code.
fn generated(
    spec: &Specification,
    topology: &aethelgard_ir::SolvedTopology,
    table: &aethelgard_ir::PinTable,
) -> Result<(std::collections::BTreeMap<String, String>, String), ExitCode> {
    let files = match aethelgard_cli::generate::tree(spec, topology, table) {
        Ok(files) => files,
        Err(err) if err.internal() => {
            return Err(refused(&generator_input_unusable(&err), EXIT_INTERNAL));
        }
        Err(err) => {
            return Err(emit(
                &Refusal::new(err.kind(), err.id(), err.to_string()),
                EXIT_INVALID_SPEC,
            ));
        }
    };
    match serde_json::to_vec(topology) {
        Ok(bytes) => Ok((files, tree::sha256(&bytes))),
        Err(err) => {
            diagnose(&format!("cannot serialize the topology: {err}"));
            Err(ExitCode::from(EXIT_INTERNAL))
        }
    }
}

/// `aethelgard generate --spec --out`: solve as `solve` does, then write
/// every file `aethelgard_cli::generate::tree` gives under `out`, which must
/// be empty or absent (`AET-WO-3301` §1.1). Nothing else is written and no
/// process is started.
fn generate_tree(file: &Path, out: &Path) -> ExitCode {
    #[derive(Serialize)]
    struct GenerateReport {
        ok: bool,
        project_name: String,
        specification_sha256: String,
        topology_sha256: String,
        /// Every file written, by its path under `--out`, with its sha256.
        files: std::collections::BTreeMap<String, String>,
        /// The lifecycle banner (`AET-WO-4210` D1); absent when it is empty.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        lifecycle: Vec<String>,
        /// Why no `kicad/` is written, for a twin stand-in (`AET-WO-1210`
        /// F1); absent for a drawn board.
        #[serde(skip_serializing_if = "Option::is_none")]
        kicad: Option<&'static str>,
    }

    let (spec, topology, table) = match solved(file) {
        Ok(solved) => solved,
        Err(code) => return code,
    };
    let (files, topology_sha256) = match generated(&spec, &topology, &table) {
        Ok(generated) => generated,
        Err(code) => return code,
    };
    if let Err(stop) = tree::write(out, &files) {
        return stopped(stop);
    }
    emit(
        &GenerateReport {
            ok: true,
            project_name: spec.project_name.clone(),
            specification_sha256: topology.specification_sha256.clone(),
            topology_sha256,
            files: files
                .iter()
                .map(|(path, text)| (path.clone(), tree::sha256(text.as_bytes())))
                .collect(),
            lifecycle: topology.lifecycle_banner().unwrap_or_default(),
            kicad: (!spec.board.drawn).then_some(
                "not written: `board.drawn: false` declares a twin stand-in no board is drawn from",
            ),
        },
        0,
    )
}

/// Reads at most one byte past the limit, so oversized input is detected
/// without being held in memory.
fn read_input(file: Option<&Path>) -> Result<Vec<u8>, Refusal> {
    let mut input = Vec::new();
    let read = match file {
        Some(path) => {
            File::open(path).and_then(|f| f.take(MAX_INPUT_BYTES + 1).read_to_end(&mut input))
        }
        None => io::stdin()
            .lock()
            .take(MAX_INPUT_BYTES + 1)
            .read_to_end(&mut input),
    };
    let source = file.map_or_else(|| "stdin".to_owned(), |p| p.display().to_string());
    match read {
        Err(err) => Err(Refusal::new(
            "UnreadableInput",
            None,
            format!("cannot read {source}: {err}"),
        )),
        Ok(_) if input.len() as u64 > MAX_INPUT_BYTES => Err(Refusal::new(
            "InputTooLarge",
            None,
            format!("{source} exceeds {MAX_INPUT_BYTES} bytes"),
        )),
        Ok(_) => Ok(input),
    }
}

/// A declared `fab_tolerances` block that lacks `path`, which the ring rule
/// needs: refused by every reader of a board as `emit` refuses it
/// (`AET-WO-1315` §1.6), never read with the engine's via.
fn undeclared(path: &'static str) -> run::Stop {
    let e = aethelgard_eda::schematic::EmitError::FabToleranceUndeclared(path);
    run::Stop {
        code: EXIT_INVALID_SPEC,
        kind: e.kind(),
        id: e.id().map(str::to_owned),
        message: e.to_string(),
    }
}

/// Writes exactly one JSON line to stdout. A report that cannot be written
/// exits 70, never the code the report would have carried.
fn emit(report: &impl Serialize, code: u8) -> ExitCode {
    ExitCode::from(on_streams(|out, err| emit_to(out, err, report, code)))
}

/// [`emit`] on `out`, with its diagnostic on `err`.
fn emit_to(out: &mut dyn Write, err: &mut dyn Write, report: &impl Serialize, code: u8) -> u8 {
    let written = serde_json::to_writer(&mut *out, report)
        .map_err(io::Error::from)
        .and_then(|()| out.write_all(b"\n"))
        .and_then(|()| out.flush());
    match written {
        Ok(()) => code,
        Err(e) => {
            diagnose_to(err, &format!("cannot write report to stdout: {e}"));
            EXIT_INTERNAL
        }
    }
}

/// Diagnostics go to stderr; a closed stderr is not worth a panic.
fn diagnose(message: &str) {
    on_streams(|_, err| diagnose_to(err, message));
}

fn diagnose_to(err: &mut dyn Write, message: &str) {
    let _ = writeln!(err, "aethelgard: {message}");
}

#[cfg(test)]
thread_local! {
    /// What this thread prints, while a test's [`captured`] runs.
    static CAPTURED: std::cell::RefCell<Option<(Vec<u8>, Vec<u8>)>> =
        const { std::cell::RefCell::new(None) };
}

/// Runs `f` on stdout and stderr: every printer above goes through here, so
/// a test can read what the real `refused`, `stopped`, `emit` and
/// `diagnose` print (`AET-WO-4429` review B1).
fn on_streams<T>(f: impl FnOnce(&mut dyn Write, &mut dyn Write) -> T) -> T {
    #[cfg(test)]
    {
        if let Some((mut out, mut err)) = CAPTURED.with_borrow_mut(Option::take) {
            let r = f(&mut out, &mut err);
            CAPTURED.with_borrow_mut(|c| *c = Some((out, err)));
            return r;
        }
    }
    f(&mut io::stdout().lock(), &mut io::stderr())
}

/// Runs `f` with this thread's stdout and stderr captured: (stdout,
/// stderr, the exit code as `ExitCode`'s `Debug`).
#[cfg(test)]
pub(crate) fn captured(f: impl FnOnce() -> ExitCode) -> (String, String, String) {
    CAPTURED.with_borrow_mut(|c| *c = Some((Vec::new(), Vec::new())));
    let code = f();
    let (out, err) = CAPTURED.with_borrow_mut(Option::take).unwrap();
    (
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
        format!("{code:?}"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `AET-WO-4428` (3), D3-i: every path's unknown MCU part is refused with
    /// the part as `id`, exit 2, in `pin_table`'s words. `check drc --spec`
    /// gave `id: null` through its own mapping; with `power` declared the
    /// library refuses such a part first (`PowerPartUnknown`: the only `mcu`
    /// row has a table), so the one mapping is what holds it.
    #[test]
    fn an_unknown_part_is_the_specifications_with_the_part_as_id() {
        let Err((r, code)) = mcu_pin_table("NOTAPART") else {
            panic!("NOTAPART has no table")
        };
        assert_eq!(code, EXIT_INVALID_SPEC);
        assert_eq!(r.error.kind, "UnknownPart");
        assert_eq!(r.error.id.as_deref(), Some("NOTAPART"));
        assert_eq!(
            r.error.message,
            "no pin table for part `NOTAPART`; only `STM32H753ZITx` is known"
        );
        let u = unknown_part("NOTAPART");
        assert_eq!(
            (u.error.kind, u.error.id, u.error.message),
            (r.error.kind, r.error.id, r.error.message),
            "unknown_part's refusal is the table's"
        );
        assert!(mcu_pin_table("STM32H753ZITx").is_ok());
    }

    /// What the real [`refused`] prints for `r` at `code`: (stdout, stderr,
    /// exit), through [`captured`] (review B1: never `refused_to` alone).
    fn printed(r: &Refusal, code: u8) -> (String, String, String) {
        captured(|| refused(r, code))
    }

    fn exit(code: u8) -> String {
        format!("{:?}", ExitCode::from(code))
    }

    /// `AET-WO-4429` (ii): a refused exit 70 prints its JSON refusal on
    /// stdout and its message on stderr; at any other exit, stdout alone.
    #[test]
    fn a_refused_70_prints_its_refusal_and_its_reason() {
        let r = Refusal::new("LedgerFieldsUnavailable", Some("x"), "m".into());
        let line = format!("{}\n", serde_json::to_string(&r).unwrap());
        assert_eq!(
            printed(&r, EXIT_INTERNAL),
            (
                line.clone(),
                "aethelgard: m\n".to_owned(),
                exit(EXIT_INTERNAL)
            )
        );
        for code in [EXIT_INVALID_SPEC, EXIT_UNREADABLE, EXIT_FAIL] {
            assert_eq!(printed(&r, code), (line.clone(), String::new(), exit(code)));
        }
    }

    /// `AET-WO-4429` step 0, group B, and D1: every refusal the CLI makes at
    /// exit 70 that a test can build, printed by the printer its path uses
    /// (`stopped` for a `Stop`, `refused` for a refusal), keeps the
    /// contract. None is reachable without a corrupted build; the rest
    /// (`board_tree`'s, the parts and speeds tables', `verify`'s package
    /// and ledger steps) reach the same printers by construction, which
    /// `every_refusal_at_a_varying_code_takes_the_rule` backs.
    #[test]
    fn every_exit_70_refusal_keeps_the_contract() {
        use aethelgard_svd_hal::PinTableError as P;
        use aethelgard_svd_hal::cmsis::RegisterError as R;
        let malformed = || R::MalformedSource { detail: "d".into() };
        let stops = [
            // `check pinout`'s `UnsupportedPart` is gone: `AET-WO-5105` folds
            // it into `PartNotModelled`, exit 2 (architect, 06:35Z).
            twin_stop(aethelgard_twin::TwinError::Register(malformed())),
        ];
        let refusals = [
            pin_table_refusal("STM32H753ZITx", &P::MalformedSource { detail: "d".into() }),
            pin_table_refusal(
                "STM32H753ZITx",
                &P::SourceHashMismatch {
                    file: "f",
                    expected: "e",
                    actual: "a".into(),
                },
            ),
            ledger_unbuilt(&aethelgard_cli::ledger::LedgerError::Fields("f".into())),
            (
                library_unusable(&aethelgard_eda::schematic::EmitError::Library(
                    aethelgard_eda::library::LibraryError::MissingFile { path: "p" },
                )),
                EXIT_INTERNAL,
            ),
            (
                generator_input_unusable(&aethelgard_cli::generate::GenerateError::Twin(
                    aethelgard_twin::TwinError::Register(malformed()),
                )),
                EXIT_INTERNAL,
            ),
        ];
        let mut seen = Vec::new();
        for s in stops {
            assert_eq!(s.code, EXIT_INTERNAL, "{}", s.kind);
            let (kind, message) = (s.kind, s.message.clone());
            seen.push((kind, message, captured(|| stopped(s))));
        }
        for (r, code) in &refusals {
            assert_eq!(*code, EXIT_INTERNAL, "{}", r.error.kind);
            seen.push((r.error.kind, r.error.message.clone(), printed(r, *code)));
        }
        for (kind, message, (out, err, code)) in seen {
            assert_eq!(code, exit(EXIT_INTERNAL), "{kind}");
            assert_eq!(out.lines().count(), 1, "{kind}: {out:?}");
            let v: serde_json::Value = serde_json::from_str(&out).unwrap();
            assert_eq!(
                (&v["ok"], &v["error"]["kind"]),
                (&false.into(), &kind.into())
            );
            assert_eq!(v["error"]["message"], message);
            assert_eq!(err, format!("aethelgard: {message}\n"), "{kind}");
        }
    }

    /// `AET-WO-4429` D1: the two sites that now refuse keep their stderr
    /// words, and say their kind on stdout.
    #[test]
    fn d1_refuses_in_its_old_words() {
        let lib = library_unusable(&aethelgard_eda::schematic::EmitError::Library(
            aethelgard_eda::library::LibraryError::MissingFile { path: "p" },
        ));
        let gen_ = generator_input_unusable(&aethelgard_cli::generate::GenerateError::Twin(
            aethelgard_twin::TwinError::Register(
                aethelgard_svd_hal::cmsis::RegisterError::MalformedSource { detail: "d".into() },
            ),
        ));
        assert_eq!(
            [
                (lib.error.kind, lib.error.message.as_str()),
                (gen_.error.kind, gen_.error.message.as_str())
            ],
            [
                (
                    "LibraryCorrupt",
                    "the vendored library is unusable: pinned `p` is absent from aethelgard-kicad-lib: a corrupted build"
                ),
                (
                    "MalformedSource",
                    "a vendored generator input is unusable: malformed register source: d"
                )
            ]
        );
    }

    /// `AET-WO-4429`: a backstop, not the contract's test (that is the two
    /// above, through the real printers). Every `emit(` of a refusal names a
    /// fixed exit that is not `70`; a refusal at a code that varies goes
    /// through `refused` or `stopped`, and nothing is emitted at `70`
    /// directly. Its limits: a refusal is recognised only by a first
    /// argument spelled `&Refusal…`, `&r` or `&refusal`, and a bare
    /// `ExitCode::from(70)` after `diagnose` (a diagnose-only site) is not
    /// judged.
    #[test]
    fn every_refusal_at_a_varying_code_takes_the_rule() {
        let fixed = [
            "0",
            "EXIT_USAGE",
            "EXIT_UNREADABLE",
            "EXIT_INVALID_SPEC",
            "EXIT_FAIL",
        ];
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let (mut seen, mut dirs, mut files) = (0, vec![src], Vec::new());
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    files.push(path);
                }
            }
        }
        for path in files {
            let text = std::fs::read_to_string(&path).unwrap();
            let body = text.split("#[cfg(test)]").next().unwrap();
            for (at, _) in body.match_indices("emit(") {
                let before = &body[..at];
                if before.ends_with("fn ")
                    || before.ends_with("::schematic::")
                    || before.ends_with("::platform::")
                    || before.ends_with("_")
                {
                    continue;
                }
                let (mut depth, mut end) = (1, at + 5);
                for (i, c) in body[at + 5..].char_indices() {
                    match c {
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        _ => {}
                    }
                    if depth == 0 {
                        end = at + 5 + i;
                        break;
                    }
                }
                let args = body[at + 5..end].trim().trim_end_matches(',');
                let last = args.rsplit(',').next().unwrap().trim();
                let first = args.split(',').next().unwrap().trim();
                let where_ = format!("{}: emit({args})", path.display());
                assert!(last != "70" && last != "EXIT_INTERNAL", "{where_}");
                if first.starts_with("&Refusal") || first == "&r" || first == "&refusal" {
                    assert!(fixed.contains(&last), "{where_}");
                }
                seen += 1;
            }
        }
        assert!(seen > 20, "{seen}");
    }

    /// `AET-WO-4429` (#550 F6): `acknowledgements_current` refuses a table
    /// failing its own check as that, exit 70, never as a stale
    /// acknowledgement; an unknown part keeps the stale refusal.
    #[test]
    fn acknowledgements_on_a_corrupted_table_are_refused_as_internal() {
        let bytes = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../examples/sentinel-03.json"),
        )
        .unwrap();
        let (spec, sha256) =
            parse_spec(&bytes).unwrap_or_else(|(r, _)| panic!("{}", r.error.message));
        assert!(!spec.acknowledge_unwitnessed.is_empty());
        assert!(acknowledgements_current(&spec, &sha256, mcu_pin_table).is_ok());
        let corrupted = |part: &str| {
            Err(pin_table_refusal(
                part,
                &aethelgard_svd_hal::PinTableError::MalformedSource { detail: "d".into() },
            ))
        };
        let Err((r, code)) = acknowledgements_current(&spec, &sha256, corrupted) else {
            panic!("a corrupted table judged nothing")
        };
        assert_eq!((r.error.kind, code), ("MalformedSource", EXIT_INTERNAL));
        let unknown = |part: &str| Err((unknown_part(part), EXIT_INVALID_SPEC));
        let Err((r, code)) = acknowledgements_current(&spec, &sha256, unknown) else {
            panic!("no table judged nothing")
        };
        assert_eq!(
            (r.error.kind, code),
            (aethelgard_cli::ledger::Stale::KIND, EXIT_INVALID_SPEC)
        );
    }

    /// `AET-WO-4428` D4: a ledger that cannot be built is exit 70 with the
    /// error's own kind, id and message, never a stale acknowledgement.
    #[test]
    fn a_ledger_that_cannot_be_built_is_internal_in_its_own_kind() {
        use aethelgard_cli::ledger::LedgerError;
        for e in [
            LedgerError::Fields("f".into()),
            LedgerError::Duplicate {
                id: "GPIOA.MODER".into(),
            },
        ] {
            let (r, code) = ledger_unbuilt(&e);
            assert_eq!(code, EXIT_INTERNAL);
            assert_eq!(r.error.kind, e.kind());
            assert_ne!(r.error.kind, aethelgard_cli::ledger::Stale::KIND);
            assert_eq!(r.error.id.as_deref(), e.id());
            assert_eq!(r.error.message, e.message());
        }
    }

    /// `AET-WO-4428`: `stop_of` carries every field of the refusal and its
    /// code into the `Stop` the tool subcommands print (the `read_spec`
    /// callers and three table loads; no CLI test reads their `id`).
    #[test]
    fn a_stop_carries_its_refusals_code_kind_id_and_message() {
        let s = stop_of((unknown_part("NOTAPART"), EXIT_INVALID_SPEC));
        assert_eq!(s.code, EXIT_INVALID_SPEC);
        assert_eq!(s.kind, "UnknownPart");
        assert_eq!(s.id.as_deref(), Some("NOTAPART"));
        assert_eq!(
            s.message,
            "no pin table for part `NOTAPART`; only `STM32H753ZITx` is known"
        );
    }

    /// `AET-WO-4428` (3): a table failing its own check is a corrupted build,
    /// exit 70, never the specification's 2, on every path the mapping serves.
    #[test]
    fn a_table_failing_its_own_check_is_internal() {
        use aethelgard_svd_hal::PinTableError as E;
        for err in [
            E::SourceHashMismatch {
                file: "f",
                expected: "e",
                actual: "a".into(),
            },
            E::MalformedSource { detail: "d".into() },
        ] {
            let (r, code) = pin_table_refusal("STM32H753ZITx", &err);
            assert_eq!(code, EXIT_INTERNAL, "{err}");
            assert_eq!(r.error.kind, err.kind());
            assert_eq!(r.error.id, None);
            assert_eq!(r.error.message, format!("the pin table is unusable: {err}"));
        }
    }

    /// `AET-WO-4418` T9 (ruled Q8): a model's copy that does not hash to its
    /// pin is refused `ModelPinMismatch`; its pin passes.
    /// `AET-WO-4419` N3: a capture directory past the cap is named, and
    /// none of it is read; at the cap, every entry is read.
    #[test]
    fn a_capture_directory_past_its_count_cap_is_named_and_not_read() {
        let dir = std::env::temp_dir().join(format!("aet-4419-n3-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for k in 0..renode::CAPTURE_MAX_FILES {
            fs::write(dir.join(format!("u{k}.bin")), b"x").unwrap();
        }
        let at = read_capture(&dir);
        assert_eq!(at.files.len(), renode::CAPTURE_MAX_FILES);
        assert!(at.problems.is_empty(), "{:?}", at.problems);
        fs::write(dir.join("one-more.bin"), b"x").unwrap();
        let past = read_capture(&dir);
        assert!(past.files.is_empty());
        assert_eq!(
            past.problems,
            [format!(
                "holds more than {} entries, so none is read",
                renode::CAPTURE_MAX_FILES
            )]
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_model_copy_off_its_pin_is_refused() {
        let bytes = b"model text";
        let pin = input::hex(<sha2::Sha256 as sha2::Digest>::digest(bytes));
        assert!(copy_is_pinned("m.cs", bytes, &pin).is_ok());
        let e = copy_is_pinned("m.cs", b"model text, edited", &pin).unwrap_err();
        assert_eq!(e.kind, "ModelPinMismatch");
        assert!(
            e.message.contains(&format!("not its pin `{pin}`")),
            "{}",
            e.message
        );
    }

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// A test fixture, edited (`AET-WO-1609`; `extract`'s tests share it).
    pub(crate) fn fixture(name: &str, edit: impl FnOnce(&mut serde_json::Value)) -> Specification {
        let path = root()
            .join("crates/aethelgard-cli/tests/fixtures")
            .join(name);
        let mut v: serde_json::Value =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        edit(&mut v);
        serde_json::from_value(v).unwrap()
    }

    /// `AET-WO-1609` D3: `check drc`'s two parts, both ways. Without
    /// `--spec` neither can run; with it, the pairs follow `diff_pairs` and
    /// the loop rules follow `power`, and a row is never omitted.
    #[test]
    fn drc_parts_are_judged_or_off_by_their_key() {
        use verdict::Ran;
        let j = |pairs, loops| DrcJudged {
            pairs,
            loops,
            ..DrcJudged::default()
        };
        assert_eq!(
            drc_parts(None, &j(None, None)),
            [
                Ran::off("drc.pairs", "--spec"),
                Ran::off("drc.power", "--spec"),
                Ran::off("drc.orientation", "--spec"),
                Ran::off("drc.outline", "--spec"),
            ]
        );
        let paired = fixture("pair-standin.json", |_| ());
        assert_eq!(
            drc_parts(Some(&paired), &j(Some(1), None))[..2],
            [Ran::judged("drc.pairs", 1), Ran::off("drc.power", "power")]
        );
        let unpaired = fixture("pair-standin.json", |v| {
            v["diff_pairs"] = serde_json::json!([])
        });
        assert_eq!(
            drc_parts(Some(&unpaired), &j(None, None))[0],
            Ran::off("drc.pairs", "diff_pairs")
        );
        let powered = fixture("../../../../examples/sentinel-03.json", |_| ());
        assert_eq!(
            drc_parts(Some(&powered), &j(None, Some(0)))[1],
            Ran::judged("drc.power", 0),
            "a power tree with no loop rule judges 0, and says so"
        );
        assert_eq!(
            drc_parts(Some(&powered), &j(None, Some(3)))[1],
            Ran::judged("drc.power", 3)
        );
    }

    /// `AET-WO-1610` (4): the path of the `{}` at a byte, through arrays past
    /// their first element, escaped and odd keys (quoted, so never
    /// ambiguous), and nothing for a `}` that does not close an empty object.
    #[test]
    fn the_path_of_an_empty_object_is_read_at_its_byte() {
        let at = |text: &str| {
            let i = text.find("{}").expect("an empty object") + 1;
            json_path_at(text.as_bytes(), i)
        };
        assert_eq!(
            at(r#"{"a": [1, {"b": 2}, {"c": {}}]}"#).as_deref(),
            Some("a[2].c")
        );
        assert_eq!(
            at(r#"{"s": {"P.M[1]": {}}}"#).as_deref(),
            Some(r#"s["P.M[1]"]"#)
        );
        assert_eq!(
            at("{\"k\\\"q\": [[0], {\"x\":\r\n {}}]}").as_deref(),
            Some(r#"["k\"q"][1].x"#)
        );
        assert_eq!(at(r#"{"a": "}", "b": {}}"#).as_deref(), Some("b"));
        // A `}` closing an object that holds a key is not an empty one.
        let text = r#"{"a": {"b": 1}}"#;
        assert_eq!(json_path_at(text.as_bytes(), text.find('}').unwrap()), None);
    }

    /// `AET-WO-1610` (3), D1-D3 as ruled: the IMU seats and the outline are
    /// parts of `check drc`, each judged when the specification sets its key
    /// and `off` by that key when it does not, never omitted.
    #[test]
    fn the_seat_and_outline_parts_are_judged_or_off_by_their_key() {
        use verdict::Ran;
        let judged = |seats, outline| DrcJudged {
            seats: Some(seats),
            outline,
            ..DrcJudged::default()
        };
        // Sentinel-02-own declares U5's orientation and no bound.
        let own = fixture("sentinel-02-own.json", |_| ());
        assert_eq!(
            drc_parts(Some(&own), &judged(1, None))[2..],
            [
                Ran::judged("drc.orientation", 1),
                Ran::off("drc.outline", "board.max_outline_um")
            ]
        );
        // Sentinel-03 declares a bound; with U5's orientation taken out (it
        // declares one since `AET-WO-4300k` D9, and moved to `examples/`), no
        // orientation.
        let mut v: serde_json::Value = serde_json::from_slice(
            &std::fs::read(root().join("examples/sentinel-03.json")).unwrap(),
        )
        .unwrap();
        for d in v["spi_devices"].as_array_mut().unwrap() {
            d.as_object_mut().unwrap().remove("orientation");
        }
        let bounded: Specification = serde_json::from_value(v).unwrap();
        assert_eq!(
            drc_parts(Some(&bounded), &judged(0, Some(1)))[2..],
            [
                Ran::off("drc.orientation", "spi_devices[].orientation"),
                Ran::judged("drc.outline", 1),
                // Its radio module (`AET-WO-4411` D6): a part only where one
                // is declared.
                Ran::judged("drc.radio", 0)
            ]
        );
    }

    /// `AET-WO-1609` D3: the HSE clock rule's row, all three ways.
    #[test]
    fn the_hse_clock_row_is_off_judged_or_not_reached() {
        use verdict::Ran;
        for booted in [Some(true), Some(false), None] {
            assert_eq!(
                simulate_parts(false, booted),
                [Ran::off("simulate.hse_clock", "mcu.hse")]
            );
        }
        assert_eq!(
            simulate_parts(true, Some(true)),
            [Ran::judged("simulate.hse_clock", 1)]
        );
        let why = |booted| match &simulate_parts(true, booted)[0].state {
            verdict::RanState::NotReached(w) => w.clone(),
            other => panic!("{other:?}"),
        };
        assert!(why(Some(false)).contains("boot word"));
        assert!(why(None).contains("bound"));
    }

    /// The HSE row reads `mcu.hse`; the twin sets its rule exactly when the
    /// solved topology has an HSE, which only `mcu.hse` gives.
    #[test]
    fn the_clock_rule_is_set_exactly_when_mcu_hse_is_declared() {
        for (name, hse) in [
            ("hse-crystal-16.json", true),
            ("hse-external-8.json", true),
            ("sentinel-01-bench.json", false),
        ] {
            let spec = fixture(name, |_| ());
            let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).unwrap();
            let topology = aethelgard_ir::solve(&spec, &table, &"0".repeat(64)).unwrap();
            let rule = aethelgard_twin::hse::clock_rule(&topology).unwrap();
            assert_eq!(rule.is_some(), hse, "{name}");
            assert_eq!(spec.mcu.hse.is_some(), hse, "{name}");
        }
    }

    /// The pairs' row reads `diff_pairs`, and `check_kicad` runs the pair
    /// judge on `Stack::of`'s pairs: the two must be the same predicate.
    #[test]
    fn the_stacks_pairs_are_the_specifications_diff_pairs() {
        for (name, empty) in [("pair-standin.json", false), ("pair-standin.json", true)] {
            let spec = fixture(name, |v| {
                if empty {
                    v["diff_pairs"] = serde_json::json!([]);
                }
            });
            let stack = aethelgard_eda::stack::Stack::of(&spec).unwrap();
            assert_eq!(stack.pairs.is_empty(), spec.diff_pairs.is_empty());
        }
    }

    /// `AET-WO-2305` §1.2: every release's probe lies inside the boot and
    /// before the next reset's assertion, or the droop is refused by name
    /// once the bound is known.
    #[test]
    fn a_probe_past_the_boot_or_into_the_next_reset_is_refused_by_name() {
        use aethelgard_chaos::power::Reset;
        let r = |asserted_ns, released_ns| Reset {
            asserted_ns,
            released_ns,
            cause: vec!["VBOR3".to_owned()],
        };
        let one = [r(1_018_330, Some(1_231_690))];
        assert!(recovery_fits(&one, 125_700, 100_000_000).is_ok());
        // Exactly at the end fits; one ns past does not.
        let at_end = 100_000_000 - 1_231_690 - 10;
        assert!(recovery_fits(&one, at_end, 100_000_000).is_ok());
        let e = recovery_fits(&one, at_end + 1, 100_000_000).unwrap_err();
        assert_eq!(e.kind, "RecoveryBoundPastRun");
        assert!(e.message.ends_with("the boot's end"), "{}", e.message);
        // A second reset asserted before the first release's probe.
        let two = [r(1_018_330, Some(1_231_690)), r(1_300_000, Some(1_500_000))];
        let e = recovery_fits(&two, 125_700, 100_000_000).unwrap_err();
        assert!(
            e.message.ends_with("where the next reset is asserted"),
            "{}",
            e.message
        );
        // A release that never comes, and an instant past u64, both named.
        assert!(recovery_fits(&[r(1, None)], u64::MAX, 100_000_000).is_ok());
        assert!(recovery_fits(&one, u64::MAX, 100_000_000).is_err());
    }

    /// `AET-WO-4240v` §1.6: a generated boot is given the PWR rule of its
    /// declared supply; a foreign boot never is.
    #[test]
    fn only_a_generated_boot_is_given_the_pwr_rule() {
        let spec = root().join("examples/sentinel-01-minimal.json");
        let (_, topology, _) = solved(&spec).unwrap();
        let rule = pwr_of(false, &topology).unwrap().unwrap();
        assert_eq!(rule.supply, "ldo");
        assert!(pwr_of(true, &topology).unwrap().is_none());
    }

    /// `AET-WO-3301` §1.4 in tier 1: the committed board is the generated
    /// crate for the reference; a copy whose harness is hand-written, whose
    /// code is rewired under an unchanged harness, or with a file added is
    /// `supplied`; and without `--spec` every crate is `supplied`.
    #[test]
    fn provenance_is_generated_only_for_the_generated_crate() {
        let spec = root().join("examples/sentinel-01-minimal.json");
        let (board, _) = generated_board(&spec).unwrap();
        let committed = root().join("boards/sentinel-01");
        assert_eq!(provenance(&committed, Some(&board)).unwrap(), "generated");
        assert_eq!(provenance(&committed, None).unwrap(), "supplied");

        let copy = std::env::temp_dir().join(format!("aet-3301-provenance-{}", std::process::id()));
        for (file, from, to) in [
            (
                "src/proofs.rs",
                "kani::cover!(",
                "kani::assume(false); kani::cover!(",
            ),
            ("src/board.rs", "pub fn ", "pub(crate) fn "),
            ("src/extra.rs", "", ""),
        ] {
            let _ = fs::remove_dir_all(&copy);
            tree::write(&copy, &board).unwrap();
            assert_eq!(provenance(&copy, Some(&board)).unwrap(), "generated");
            let path = copy.join(file);
            let text = fs::read_to_string(&path).unwrap_or_default();
            let edited = if from.is_empty() {
                "// added\n".to_owned()
            } else {
                text.replacen(from, to, 1)
            };
            assert_ne!(text, edited, "{file}");
            fs::write(&path, edited).unwrap();
            assert_eq!(
                provenance(&copy, Some(&board)).unwrap(),
                "supplied",
                "{file}"
            );
        }
        fs::remove_dir_all(&copy).unwrap();
    }

    /// `AET-WO-4417d2b`: a guarded run's own refusals, each by name. A line
    /// of ours on a cancelled name is `TviburiLeftOnCancelled`, naming the
    /// first; the overlay's copy is the bound bytes, or `TviburiUnbound`.
    #[test]
    fn a_guarded_run_refuses_a_name_left_on_a_cancelled_entry_and_a_changed_overlay() {
        let g = |own: &str| aethelgard_twin::guard::Guarded {
            text: "rcc: @none\ntviburiRcc: Tviburi.GuardedSTM32H7_RCC @ sysbus 0x58024400\n"
                .to_owned(),
            guarded: Default::default(),
            own: own.to_owned(),
            loaded: Vec::new(),
        };
        assert!(none_left(&g("tviburiRcc:\n    hseFrequency: 8000000\n")).is_ok());
        let left = none_left(&g("// rcc: a comment\nrcc:\n    x: 1\nspi1: @ rcc\n"))
            .err()
            .unwrap();
        assert_eq!(
            (left.kind, left.code),
            ("TviburiLeftOnCancelled", EXIT_INVALID_SPEC)
        );
        assert!(
            left.message.starts_with("2 line(s)") && left.message.ends_with("the first `rcc:`")
        );

        assert!(same_overlay(b"overlay", b"overlay").is_ok());
        let changed = same_overlay(b"overlaY", b"overlay").err().unwrap();
        assert_eq!(
            (changed.kind, changed.code, changed.id.as_deref()),
            ("TviburiUnbound", EXIT_TOOL_UNAVAILABLE, Some("tviburi"))
        );
        let scratch = Scratch::new().unwrap();
        let copy = overlay_copy(&scratch.tool, b"overlay").unwrap();
        assert_eq!(
            (copy.file_name(), fs::read(&copy).unwrap()),
            (Some("Tviburi.cs".as_ref()), b"overlay".to_vec())
        );
    }

    /// `AET-WO-4417d2b`: B6, Q2 and A1. A guarded instance is listed by its
    /// guard's short type; a guarded run's archive names the text that ran;
    /// the verdict names the release and ledger, and a stock verdict has no
    /// such key.
    #[test]
    fn a_guarded_run_lists_its_guards_archives_what_ran_and_names_its_release() {
        let instance = |name: &str, model: &str| aethelgard_twin::platform::Instance {
            peripheral: name.to_uppercase(),
            name: name.to_owned(),
            model: model.to_owned(),
            added: false,
        };
        let stock = || {
            vec![
                instance("spi1", "STM32H7_SPI"),
                instance("gpioPortA", "STM32_GPIOPort"),
            ]
        };
        let typed = [("spi1".to_owned(), "Tviburi.GuardedSTM32H7_SPI".to_owned())].into();
        let kinds = |l: Vec<(String, String)>| l.into_iter().map(|(_, k)| k).collect::<Vec<_>>();
        assert_eq!(
            kinds(listed(stock(), None)),
            ["STM32H7_SPI", "STM32_GPIOPort"]
        );
        assert_eq!(
            kinds(listed(stock(), Some(&typed))),
            ["GuardedSTM32H7_SPI", "STM32_GPIOPort"]
        );

        let booted = |guarded_sha256: Option<&str>| Booted {
            path: PathBuf::new(),
            instances: Vec::new(),
            guarded: None,
            guarded_sha256: guarded_sha256.map(str::to_owned),
            twin: Vec::new(),
        };
        let input = "stock".to_owned();
        assert_eq!(booted(None).archived(&input), "stock");
        assert_eq!(booted(Some("guarded")).archived(&input), "guarded");

        let mut v = verdict::Verdict::new(
            "simulate",
            &input::Input {
                original: PathBuf::from("/p.repl"),
                copy: PathBuf::from("/w/p.repl"),
                sha256: input.clone(),
            },
            &run::Tool {
                name: "renode",
                path: PathBuf::from("/renode"),

                sha256: None,
            },
            "1".to_owned(),
            0,
            run::SandboxReport {
                landlock_abi: 0,
                tcp_confined: false,
                scoped: false,
                sockets_denied: true,
                uid_boundary: false,
                uid_boundary_unmet: None,
            },
            Vec::new(),
        );
        assert!(serde_json::to_value(&v).unwrap().get("tviburi").is_none());
        // AET-WO-4418 V1: a passing verdict that did not see its DShot is
        // `not_verified`, exit 7, with its reason; a failed one stays `fail`.
        let word = |findings| {
            let mut w = verdict::Verdict::new(
                "simulate",
                &input::Input {
                    original: PathBuf::from("/p.repl"),
                    copy: PathBuf::from("/w/p.repl"),
                    sha256: input.clone(),
                },
                &run::Tool {
                    name: "renode",
                    path: PathBuf::from("/renode"),
                    sha256: None,
                },
                "1".to_owned(),
                0,
                v.sandbox,
                findings,
            );
            let before = exit_of(&w);
            w.not_verified(renode::foreign::DSHOT_NOT_REACHED);
            let j = serde_json::to_value(&w).unwrap();
            (
                before,
                j["verdict"].clone(),
                j.get("reason").cloned(),
                exit_of(&w),
            )
        };
        assert_eq!(
            word(Vec::new()),
            (
                0,
                "not_verified".into(),
                Some("DshotNotReached".into()),
                EXIT_NOT_VERIFIED
            )
        );
        assert_eq!(
            word(vec![verdict::Finding::plain("x", String::new())]),
            (EXIT_FAIL, "fail".into(), None, EXIT_FAIL)
        );
        v.tviburi = Some(verdict::TviburiReport {
            release: "sha256:r".to_owned(),
            ledger: "sha256:l".to_owned(),
            guarded: Vec::new(),
            entries: Vec::new(),
        });
        assert_eq!(
            serde_json::to_value(&v).unwrap()["tviburi"],
            serde_json::json!({"release": "sha256:r", "ledger": "sha256:l"})
        );
    }
}
