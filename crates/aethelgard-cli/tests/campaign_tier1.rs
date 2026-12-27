//! `AET-WO-2300`, tier 1: `aethelgard campaign` and `aethelgard replay` with
//! none of the real tools installed. Renode and the analog bridge are shell
//! stubs, as in `boot_tier1.rs` (whose harness this file copies, the pattern
//! of this crate's test files). The campaign always boots for 100 ms, so the
//! stub Renode's accepted command line has `RunFor "0.1000000005"` and a
//! passing transcript counts 10,000,000 instructions.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use aethelgard_chaos::cbor;
use aethelgard_chaos::record::Record;
use aethelgard_chaos::{Event, Manifest, TraceWriter, synthetic};
mod common;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

struct Dir(PathBuf);

impl Dir {
    fn new(label: &str) -> Dir {
        static N: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "aet-2300-t1-{}-{}-{label}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Dir(fs::canonicalize(path).unwrap())
    }

    fn write(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, bytes).unwrap();
        path
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn root() -> PathBuf {
    fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

/// The stub Renode's boot word: instruction 2575 of its transcript
/// ([`injection`]), 25,750 ns.
const STUB_BOOT_WORD_NS: i64 = 25_750;
/// [`stub_droop`]'s file, in every [`Work`] directory.
const STUB_DROOP: &str = "droop-bor3.json";

/// `scenarios/sentinel-01/droop-bor3.json` planted for the stub's boot
/// (`AET-WO-2310`): its droop placed from the boot word the stub writes, so
/// it lands where the twin's lands from the twin's, at 1 ms from reset, the
/// instant the stub's transcripts are cut at; its base the [`Work`]'s copy.
fn stub_droop() -> Vec<u8> {
    let mut v: Value = serde_json::from_slice(
        &fs::read(root().join("scenarios/sentinel-01/droop-bor3.json")).unwrap(),
    )
    .unwrap();
    v["base"] = "spec.json".into();
    v["overrides"][0]["droop"]["from_boot_word_ns"] = (1_000_000 - STUB_BOOT_WORD_NS).into();
    serde_json::to_vec_pretty(&v).unwrap()
}

fn spec_bytes() -> Vec<u8> {
    fs::read(root().join("examples/sentinel-01-minimal.json")).unwrap()
}

/// An ELF32 LE `EM_ARM` `ET_EXEC` with one `PT_LOAD` of `code` at `paddr`.
fn elf_at(paddr: u32, code: &[u8], machine: u16) -> Vec<u8> {
    let mut b = vec![0u8; 52];
    b[..7].copy_from_slice(b"\x7fELF\x01\x01\x01");
    b[16..18].copy_from_slice(&2u16.to_le_bytes());
    b[18..20].copy_from_slice(&machine.to_le_bytes());
    b[20..24].copy_from_slice(&1u32.to_le_bytes());
    b[28..32].copy_from_slice(&52u32.to_le_bytes());
    b[40..42].copy_from_slice(&52u16.to_le_bytes());
    b[42..44].copy_from_slice(&32u16.to_le_bytes());
    b[44..46].copy_from_slice(&1u16.to_le_bytes());
    let len = code.len() as u32;
    for v in [1u32, 84, paddr, paddr, len, len, 5, 4] {
        b.extend_from_slice(&v.to_le_bytes());
    }
    b.extend_from_slice(code);
    b
}

/// 64 bytes with one `yield; b.n` self-loop at `0x08000010`, where the
/// transcripts leave the core (`AET-WO-2204` D3).
fn elf() -> Vec<u8> {
    let mut code = [0u8; 64];
    code[0x10..0x14].copy_from_slice(&[0x10, 0xBF, 0xFD, 0xE7]);
    elf_at(0x0800_0000, &code, 40)
}

/// The BME280's line of the platform listing.
const U2_LINE: &str = "  \u{251c}\u{2500}\u{2500} u2 (BME280)\n";

/// The listing of the emitted platform's CPU and every solved peripheral.
const CPU_LISTING: &str = "Available peripherals:\n  (machine-0)\n  \u{251c}\u{2500}\u{2500} cpu (CortexM)\n  \u{2502}       Slot: 0\n  \u{251c}\u{2500}\u{2500} gpioPortA (STM32_GPIOPort)\n  \u{251c}\u{2500}\u{2500} gpioPortB (STM32_GPIOPort)\n  \u{251c}\u{2500}\u{2500} i2c1 (STM32F7_I2C)\n  \u{251c}\u{2500}\u{2500} spi1 (STM32H7_SPI)\n  \u{2502}   \u{2514}\u{2500}\u{2500} spi1mux (SPIMultiplexer)\n  \u{2502}       \u{2514}\u{2500}\u{2500} u4 (GenericSpiFlash)\n  \u{251c}\u{2500}\u{2500} u2 (BME280)\n  \u{251c}\u{2500}\u{2500} usart1 (STM32F7_USART)\n";

/// The reference topology's registers as a correct boot leaves them, in
/// address order: the console's USART1 (`AET-WO-4300b`), the ports' mode
/// and AF registers, then every RCC enable register; then SysTick's control
/// word, unarmed, and the five NVIC set-enable words, 0: no interrupt armed
/// (`AET-WO-2204` A2, ruled D6 on PR #131).
const GOOD_REGISTERS: [&str; 24] = [
    "0x0000000D",
    "0x00000000",
    "0x00000000",
    "0x0000022C",
    "0x0028A801",
    "0x55500000",
    "0x00000770",
    "0x0000A000",
    "0x44000000",
    "0x00000000",
    "0x00000000",
    "0x00000000",
    "0x00000003",
    "0x00000000",
    "0x00200000",
    "0x00000000",
    "0x00001010",
    "0x00010000",
    // `CLKSOURCE` reads 1 in Renode whatever is written (`NVIC.cs` L1040).
    "0x00000004",
    "0x00000000",
    "0x00000000",
    "0x00000000",
    "0x00000000",
    "0x00000000",
];

/// The lines the CLI's own hooks log in a boot that started at `start_ns`
/// (`AET-WO-2302` D4, the shapes measured in build probe P5): the boot word
/// at instruction 2575, then each frame byte a quantum and a character
/// (100 us at 115 200 8N1) apart from it, the first with the console's RX
/// pin, PA10, in AF mode on AF7.
fn injection(start_ns: u64) -> String {
    let line = |count: u64, body: String| {
        let ns = start_ns + 10 * count;
        format!("[00:00:00.{:09}] [WARNING] sysbus: AETHELGARD-{body}\n", ns)
    };
    let mut s = line(2575, "BOOTWORD 2100b007 0 2575".to_owned());
    for j in 0..8u64 {
        let c = 2575 + 10_000 + 10_000 * j;
        let mux = if j == 0 { " 28a801 770" } else { "" };
        s.push_str(&line(c, format!("INJECT 0 {j} 2575 {c}{mux}")));
    }
    s
}

/// The boot word's hook in a stub's accepted command line: the CLI's own
/// Python, between its double quotes (`AET-WO-2302`).
const HOOK: &str = r#"sysbus AddWatchpointHook 0x20000000 DoubleWord Write \""*"\""#;

/// The console's bring-up as Renode 1.17.0's access log shows it
/// (`AET-WO-4300b` fix 1, measured): PA10's and PA9's AF7, their modes, then
/// USART1's `BRR`, `CR2`, `CR1`, `CR1 | UE` (in FIFO mode), then the
/// pattern's first byte.
const CONSOLE_ACCESS: &str = "[00:00:00.000000000] [INFO] gpioPortA: [cpu: 0x80009BC] WriteUInt32 to 0x24 (AlternateFunctionHigh), value 0x770\n\
[00:00:00.000000000] [INFO] gpioPortA: [cpu: 0x80009BC] WriteUInt32 to 0x0 (Mode), value 0x28A801\n\
[00:00:00.000000000] [INFO] usart1: [cpu: 0x80009BC] WriteUInt32 to 0xC (BaudRate), value 0x22C\n\
[00:00:00.000000000] [INFO] usart1: [cpu: 0x80009BC] WriteUInt32 to 0x4 (ControlRegister2), value 0x0\n\
[00:00:00.000000000] [INFO] usart1: [cpu: 0x80009BC] WriteUInt32 to 0x0 (ControlRegister1), value 0x2000000C\n\
[00:00:00.000000000] [INFO] usart1: [cpu: 0x80009BC] WriteUInt32 to 0x0 (ControlRegister1), value 0x2000000D\n\
[00:00:00.000000000] [INFO] usart1: [cpu: 0x80009BC] WriteUInt32 to 0x28 (TransmitData), value 0x43\n";

/// What USART1's file backend holds after a boot of `firmware` that sent
/// the console's pattern and echoed its frame (`AET-WO-4300b`; measured).
fn capture_of(firmware: &[u8]) -> Vec<u8> {
    use sha2::Digest;
    let sha: [u8; 32] = sha2::Sha256::digest(firmware).into();
    let mut c = aethelgard_twin::serial::pattern("CONSOLE");
    c.extend(aethelgard_twin::serial::frame(&sha, "CONSOLE"));
    c
}

/// The stub's lines that write the capture where the command line's
/// `CreateFileBackend` names USART1's file, as Renode's backend would.
fn capture_lines(bytes: &Path) -> String {
    format!(
        "cap=$(printf '%s' \"$7\" | /bin/sed -n 's/.*CreateFileBackend @\\([^ ]*\\) true.*/\\1/p')\n/bin/cat '{}' > \"$cap\" || exit 95\n",
        bytes.display()
    )
}

/// What Renode 1.17.0's BME280 logs for U2's identity read (`AET-WO-2204`
/// S1, measured).
const GOOD_WITNESS: &str = "[00:00:00.037620000] [NOISY] i2c1.u2: Write D0\n[00:00:00.037650000] [NOISY] i2c1.u2: Read 60\n";

/// The record a firmware that read U2's ID register (0xD0) as 0x60 leaves.
const GOOD_RECORD: [&str; 2] = ["0x22020000", "0x00000060"];

/// U4's record, the flash's JEDEC ID, after U2's (`AET-WO-4200`).
const GOOD_SPI_RECORD: [&str; 2] = ["0x22020000", "0x00EF4017"];

/// What Renode 1.17.0's `GenericSpiFlash` logs for U4's JEDEC ID read behind
/// SPI1's multiplexer (`AET-WO-4200` S2, measured).
const GOOD_SPI_WITNESS: &str = "[00:00:00.040010000] [NOISY] spi1.spi1mux.u4: Transmitting data 0x9F, current state: RecognizeOperation\n\
[00:00:00.040020000] [NOISY] spi1.spi1mux.u4: Decoded operation: Operation: ReadID, write enabled False\n\
[00:00:00.040030000] [NOISY] spi1.spi1mux.u4: Transmitting data 0x0, current state: HandleCommand\n\
[00:00:00.040040000] [NOISY] spi1.spi1mux.u4: Handled command: Operation: ReadID, returning 0xEF\n\
[00:00:00.040050000] [NOISY] spi1.spi1mux.u4: Transmitting data 0x0, current state: HandleCommand\n\
[00:00:00.040060000] [NOISY] spi1.spi1mux.u4: Handled command: Operation: ReadID, returning 0x40\n\
[00:00:00.040070000] [NOISY] spi1.spi1mux.u4: Transmitting data 0x0, current state: HandleCommand\n\
[00:00:00.040080000] [NOISY] spi1.spi1mux.u4: Handled command: Operation: ReadID, returning 0x17\n";

/// U2's record when the wait for TXIS expired: the bus never answered.
const TXIS_TIMEOUT: [&str; 2] = ["0x22020001", "0x00000060"];

/// 100 ms of a 100 MIPS core, in the transcript's hex.
const INSTRUCTIONS: &str = "0x0000000000989680";

/// The flash controller's access log of a boot (`AET-WO-4230` D10, measured
/// C1 m2): Renode's answer to the judge's command, then the bring-up's one
/// word read of `OPTSR_CUR`.
const FLASH_ACCESS: &str = "[00:00:00.000000000] [INFO] flashController: Logging is already enabled\n\
[00:00:00.000000000] [INFO] flashController: [cpu: 0x8000102] ReadUInt32 from 0x1C (OptionStatusCurrent), returned 0x406AAFC\n";

/// The PWR's access log of a generated boot (`AET-WO-4240v` §1.6; the
/// shape measured in Renode 1.17.0, FEEDBACK): `PWR_CR3` read at `0x46` and
/// written once (`0x42`), then `PWR_D3CR` written `0x8000`, VOS Scale 2.
const PWR_ACCESS: &str = "[00:00:00.000000000] [INFO] pwr: [cpu: 0x800000A] ReadUInt32 from 0xC (unknown), returned 0x46\n\
[00:00:00.000000000] [INFO] pwr: [cpu: 0x8000014] WriteUInt32 to 0xC (unknown), value 0x42\n\
[00:00:00.000000000] [INFO] pwr: [cpu: 0x800002A] WriteUInt32 to 0x18 (unknown), value 0x8000\n";

/// The I2C port's output type as the generated bring-up writes it
/// (`AET-WO-4418` T2): `GPIOB.OTYPER` whole, PB6 and PB7 (I2C1) open-drain.
const DRIVE_ACCESS: &str = "[00:00:00.000000000] [INFO] gpioPortB: [cpu: 0x8000030] WriteUInt32 to 0x4 (OutputType), value 0xC0\n";

/// A transcript: the echoed command line, the run's `log`, the reads between
/// the markers, then `listing`.
fn transcript(log: &str, reads: &[&str], listing: &str) -> String {
    let mut s = String::from(
        "(monitor) emulation SetSeed 2100;  echo \"AETHELGARD-BOOT-BEGIN\";  echo \"AETHELGARD-BOOT-END\"\n",
    );
    s.push_str(FLASH_ACCESS);
    s.push_str(PWR_ACCESS);
    s.push_str(DRIVE_ACCESS);
    s.push_str(CONSOLE_ACCESS);
    s.push_str(&injection(0));
    s.push_str(log);
    s.push_str("AETHELGARD-BOOT-BEGIN\n");
    for r in reads {
        s.push_str(r);
        s.push('\n');
    }
    s.push_str("AETHELGARD-BOOT-END\n");
    s.push_str(listing);
    s
}

/// The boot's reads, ending in U2's record and I2C1's controller state.
fn boot_reads(record: [&str; 2]) -> Vec<String> {
    let mut v = vec![
        "0x2100B007".to_owned(),
        INSTRUCTIONS.to_owned(),
        "0x00000064".to_owned(),
        // On the synthetic ELF's self-loop.
        "0x8000010".to_owned(),
        // ICSR: thread mode.
        "0x00000800".to_owned(),
        // The ELF's one self-loop, as the machine still holds it.
        "0xBF10".to_owned(),
        "0xE7FD".to_owned(),
        // The brown-out word: the reference's level 3, as the platform
        // presents it (`AET-WO-4230` D10, measured C1 m2).
        "0x0406AAFC".to_owned(),
    ];
    v.extend(GOOD_REGISTERS.iter().map(|r| (*r).to_owned()));
    v.extend(record.iter().map(|r| (*r).to_owned()));
    v.extend(GOOD_SPI_RECORD.iter().map(|r| (*r).to_owned()));
    // U3's, the unmodelled TMP117's identity, read after every modelled
    // step: no model answers, so the TXIS wait expired (`AET-WO-4241`).
    v.extend(["0x22020001", "0x00000000"].map(str::to_owned));
    v
}

fn text(log: &str, record: [&str; 2], listing: &str) -> String {
    let r = boot_reads(record);
    transcript(
        &format!("{log}{GOOD_SPI_WITNESS}"),
        &r.iter().map(String::as_str).collect::<Vec<_>>(),
        listing,
    )
}

/// A boot that passes: the BME280 is on the platform, answers, and logs it.
fn good() -> String {
    text(GOOD_WITNESS, GOOD_RECORD, CPU_LISTING)
}

/// A boot on a platform whose faulted bus declares no BME280: the read of
/// U2 times out at TXIS, and no model logs anything.
fn faulted() -> String {
    text("", TXIS_TIMEOUT, &CPU_LISTING.replace(U2_LINE, ""))
}

/// A `renode` stub that answers `--version`, refuses (exit 99) a command
/// line without the boot's fixed parts (the seed and a 100 ms RunFor
/// among them), and prints `stdout`.
fn toolbox(stdout: &str) -> Dir {
    toolbox_built(stdout, BUILD)
}

/// The build line the stubs' `--version` prints: the pinned image's, which a
/// boot requires (`AET-WO-2205` §1.1, `AET-WO-4400g` §1.5).
const BUILD: &str = aethelgard_twin::platform::RENODE_BUILD;

/// As [`toolbox`], with Renode reporting `build` as its build.
fn toolbox_built(stdout: &str, build: &str) -> Dir {
    toolbox_built_then(stdout, build, "")
}

/// As [`toolbox_built`], running `then` after its output.
fn toolbox_built_then(stdout: &str, build: &str, then: &str) -> Dir {
    let tb = Dir::new("tb");
    let out = tb.write("renode.out", stdout.as_bytes());
    let capture = capture_lines(&tb.write("capture.bin", &capture_of(&elf())));
    let body = format!(
        r#"#!/bin/sh
[ "$1" = --config ] || exit 97
/bin/grep -qx 'use-synchronous-logging = true' "$2" || exit 97
/bin/grep -qx 'log-timestamps-type = Virtual' "$2" || exit 97
if [ "$3" = --version ]; then printf 'Renode v1.17.0\n{build_line}'; exit 0; fi
printf '%s' "$7" | /bin/grep -Eq 'logLevel [0-3]|logLevel -1 [^s]' && exit 96
case "$7" in
  "emulation SetSeed 2100; emulation SetGlobalQuantum \"0.000100000\"; mach create; machine LoadPlatformDescription @"*"; sysbus LoadELF @"*"firmware.elf; sysbus LogPeripheralAccess sysbus.flashController true; sysbus WriteDoubleWord 0x580244d4 0x0; sysbus WriteDoubleWord 0x580244d8 0x0; sysbus WriteDoubleWord 0x580244dc 0x0; sysbus WriteDoubleWord 0x580244e0 0x0; sysbus WriteDoubleWord 0x580244e4 0x0; sysbus WriteDoubleWord 0x580244e8 0x0; sysbus WriteDoubleWord 0x580244ec 0x0; sysbus WriteDoubleWord 0x580244f0 0x0; sysbus WriteDoubleWord 0x580244f4 0x10000; sysbus WriteDoubleWord 0x20000000 0x0; sysbus WriteDoubleWord 0x20000004 0xffffffff; sysbus WriteDoubleWord 0x20000008 0xffffffff; sysbus WriteDoubleWord 0x2000000c 0xffffffff; sysbus WriteDoubleWord 0x20000010 0xffffffff; sysbus WriteDoubleWord 0x20000014 0xffffffff; sysbus WriteDoubleWord 0x20000018 0xffffffff; sysbus WriteDoubleWord 0x2000001c 0xffffffff; cpu VectorTableOffset 0x08000000; "*"sysbus.usart1 CreateFileBackend @"*"/capture/usart1.bin true; {HOOK}; emulation RunFor \"0.1000000005\"; echo \"AETHELGARD-BOOT-BEGIN\"; sysbus ReadDoubleWord 0x20000000; cpu ExecutedInstructions; cpu PerformanceInMips; cpu PC; sysbus ReadDoubleWord 0xe000ed04; sysbus ReadWord 0x08000010; sysbus ReadWord 0x08000012; sysbus ReadDoubleWord 0x20000004; sysbus ReadDoubleWord 0x40011000;"*"; echo \"AETHELGARD-BOOT-END\"; peripherals; quit") ;;
  *) exit 99;;
esac
{capture}/bin/cat '{out}'
{then}
"#,
        out = out.display(),
        // An empty `build` prints no build line at all.
        build_line = if build.is_empty() {
            String::new()
        } else {
            format!("  build: {build}\\n")
        },
    );
    let stub = tb.0.join("renode");
    common::stub::write_executable(&stub, body.as_bytes());
    tb
}

/// A bridge stub that measures the 2.2 kOhm lines well inside their 300 ns
/// ceiling and the 47 kOhm lines far past it, deciding by the pull-up the
/// request's netlist carries.
const BRIDGE_BY_PULL_UP: &str = r#"#!/bin/sh
if /bin/grep -q 'line 47000' "$1"; then rise=3982.3; else rise=186.4; fi
printf '%s\n' '{"method":"interpolated","net":"I2C_SCL","ngspice":"44.2","rise_30_70_ns":'$rise'}' '{"method":"interpolated","net":"I2C_SDA","ngspice":"44.2","rise_30_70_ns":'$rise'}'
"#;

/// A bridge stub that fails (exit 9) if it is asked about SDA, and answers
/// for SCL alone otherwise.
const BRIDGE_SCL_ONLY: &str = r#"#!/bin/sh
if /bin/grep -q I2C_SDA "$1"; then echo 'asked about I2C_SDA' >&2; exit 9; fi
printf '%s\n' '{"method":"interpolated","net":"I2C_SCL","ngspice":"44.2","rise_30_70_ns":186.4}'
"#;

/// The CLI, hard-linked into a directory of its own beside a stub
/// `aethelgard-bridge` with body `bridge`, or with no bridge at all: the
/// CLI runs the bridge from its own directory (`AET-WO-2200` §1.4).
fn cli(bridge: Option<&'static str>) -> PathBuf {
    static MADE: Mutex<Vec<(Option<&'static str>, PathBuf)>> = Mutex::new(Vec::new());
    let mut made = MADE.lock().unwrap();
    if let Some((_, path)) = made.iter().find(|(b, _)| *b == bridge) {
        return path.clone();
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "aet-2300-cli-{}-{}",
        std::process::id(),
        made.len()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let me = dir.join("aethelgard");
    if fs::hard_link(env!("CARGO_BIN_EXE_aethelgard"), &me).is_err() {
        common::stub::write_executable(&me, fs::read(env!("CARGO_BIN_EXE_aethelgard")).unwrap());
    }
    if let Some(body) = bridge {
        let stub = dir.join("aethelgard-bridge");
        common::stub::write_executable(&stub, common::identified_stub(body));
    }
    made.push((bridge, me.clone()));
    me
}

fn run_cli(cli: &Path, path: &Path, cwd: &Path, args: &[&OsStr]) -> Output {
    Command::new(cli)
        .args(args)
        .current_dir(cwd)
        .env_clear()
        .env("HOME", std::env::var_os("HOME").unwrap_or_default())
        .env("PATH", path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .unwrap()
}

fn os(s: &str) -> &OsStr {
    OsStr::new(s)
}

/// `aethelgard campaign --scenarios <scenarios>... --firmware <fw> --archive <archive>`.
fn campaign(
    cli: &Path,
    tools: &Path,
    cwd: &Path,
    scenarios: &[&str],
    firmware: &Path,
    archive: &Path,
) -> Output {
    let mut args = vec![os("campaign"), os("--scenarios")];
    args.extend(scenarios.iter().map(|s| os(s)));
    args.extend([
        os("--firmware"),
        firmware.as_os_str(),
        os("--archive"),
        archive.as_os_str(),
    ]);
    run_cli(cli, tools, cwd, &args)
}

fn replay(tools: &Path, run: &Path) -> Output {
    run_cli(
        &cli(None),
        tools,
        &root(),
        &[os("replay"), os("--archive"), run.as_os_str()],
    )
}

/// Stdout as JSON lines.
fn lines(out: &Output) -> Vec<Value> {
    let stdout = std::str::from_utf8(&out.stdout).unwrap();
    stdout
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
        .collect()
}

/// The one line of a refusal.
fn refusal(out: &Output) -> Value {
    let v = lines(out);
    assert_eq!(v.len(), 1, "{v:?} {:?}", out.stderr);
    v.into_iter().next().unwrap()
}

fn expect_refusal(out: &Output, code: i32, kind: &str) -> Value {
    let v = refusal(out);
    assert_eq!(out.status.code(), Some(code), "{v}");
    assert_eq!(v["error"]["kind"], kind, "{v}");
    v
}

/// A scenario file's text.
fn scenario(name: &str, expect: &str, findings: &[&str], overrides: Value) -> String {
    json!({
        "schema_version": 1,
        "name": name,
        "base": "spec.json",
        "expect": expect,
        "expect_findings": findings,
        "overrides": overrides,
    })
    .to_string()
}

/// A working directory holding the reference specification as `spec.json`
/// and the synthetic firmware; the campaign runs with it as its cwd.
struct Work {
    dir: Dir,
    firmware: PathBuf,
    archive: PathBuf,
}

impl Work {
    fn new() -> Work {
        let dir = Dir::new("work");
        dir.write("spec.json", &spec_bytes());
        dir.write(STUB_DROOP, &stub_droop());
        let firmware = dir.write("fw.elf", &elf());
        let archive = dir.0.join("archive");
        Work {
            dir,
            firmware,
            archive,
        }
    }

    fn cwd(&self) -> &Path {
        &self.dir.0
    }

    fn campaign(&self, cli: &Path, tools: &Path, scenarios: &[&str]) -> Output {
        campaign(
            cli,
            tools,
            self.cwd(),
            scenarios,
            &self.firmware,
            &self.archive,
        )
    }

    /// The run directories in the archive.
    fn runs(&self) -> Vec<PathBuf> {
        match fs::read_dir(&self.archive) {
            Ok(entries) => entries.map(|e| e.unwrap().path()).collect(),
            Err(_) => Vec::new(),
        }
    }
}

const PULL_UP_47K: &str = r#"[{"bus":"SENSORS","pull_up_ohms":47000}]"#;
const PULL_UP_2K2: &str = r#"[{"bus":"SENSORS","pull_up_ohms":2200}]"#;

fn json_of(s: &str) -> Value {
    serde_json::from_str(s).unwrap()
}

fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    v.sort();
    v
}

fn strings(v: &Value, key: &str) -> Vec<String> {
    v[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| k.as_str().unwrap().to_owned())
        .collect()
}

// 1. The reference scenarios.

/// `AET-WO-2205` §1.1: the header names the tools that judged the run, each
/// as the tool reported it, never a constant, and `replay` reports it
/// without requiring it equal to anything on the replaying host.
/// `AET-WO-4400g` §1.5: only the pinned build may judge, so the stub prints
/// it; any other build, a stock 1.17.0 among them, or none, is refused by
/// name before the boot.
#[test]
fn the_header_names_the_renode_build_the_stub_printed_and_replay_reports_it() {
    let tb = toolbox_built(&good(), BUILD);
    let work = Work::new();
    let archive = Dir::new("archive");
    let out = campaign(
        &cli(Some(BRIDGE_BY_PULL_UP)),
        &tb.0,
        &root(),
        &["scenarios/sentinel-01/pullup-2k2.json"],
        &work.firmware,
        &archive.0.join("a"),
    );
    let all = lines(&out);
    assert_eq!(out.status.code(), Some(0), "{all:?} {:?}", out.stderr);
    let run = PathBuf::from(all[0]["run"].as_str().unwrap());
    let header = aethelgard_chaos::replay_dir(&run).unwrap().header;
    let identity: Value = serde_json::from_str(&common::bridge_identity()).unwrap();
    // `AET-WO-4420` BQ4: the stub Renode is a stand-in, and the header names it. The library is admitted from the
    // installed set (`run::TOOLS_MANIFEST`), not from the stub: in the tools image that set binds, so only Renode
    // stands in; on a host without it the library stands in too (CI run 52015554146, tools-shard 13).
    let stood_in = if Path::new("/TOOLS-MANIFEST").exists() {
        "renode"
    } else {
        "ngspice-library,renode"
    };
    let want = [
        // The version alone: the header seeds the state-sequence hash, which
        // a committed MANIFEST.json binds (`AET-WO-1802` §7 stop 2).
        ("aethelgard", aethelgard_cli::identity::VERSION),
        (
            "aethelgard-bridge",
            identity["source_sha256"].as_str().unwrap(),
        ),
        ("ngspice", "44.2"),
        ("renode", BUILD),
        // `AET-WO-2310`: the stub's host has no rustc on PATH.
        ("rust-toolchain", "absent"),
        ("stand-ins", stood_in),
        // `AET-WO-4420` BQ3: the twin that booted.
        ("twin", "stock"),
    ];
    // `AET-WO-4420` BQ2: each stock Renode file, named for the build that loaded it.
    let files = aethelgard_twin::platform::RENODE_FILES.map(|(p, _)| format!("renode-file:{p}"));
    let mut want: Vec<(&str, &str)> = want.to_vec();
    want.extend(files.iter().map(|f| (f.as_str(), BUILD)));
    want.sort();
    // The library's hash is of the file the bridge named (`AET-WO-2310`); Renode's, a stand-in's, of the stub
    // itself; each stock file's, its pin (`AET-WO-4420` BQ2).
    let sha = |bytes: Vec<u8>| -> [u8; 32] {
        use sha2::{Digest, Sha256};
        Sha256::digest(bytes).into()
    };
    let library = sha(fs::read(common::bridge_library()).unwrap());
    let unhex = |h: &str| -> [u8; 32] {
        std::array::from_fn(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap())
    };
    let mut hashes = vec![
        ("ngspice".to_owned(), library),
        (
            "renode".to_owned(),
            sha(fs::read(tb.0.join("renode")).unwrap()),
        ),
    ];
    hashes.extend(
        aethelgard_twin::platform::RENODE_FILES
            .iter()
            .map(|(p, pin)| (format!("renode-file:{p}"), unhex(pin))),
    );
    hashes.sort();
    assert_eq!(header.tool_sha256, hashes);
    let got: Vec<(&str, &str)> = header
        .tools
        .iter()
        .map(|(n, v)| (n.as_str(), v.as_str()))
        .collect();
    assert_eq!(got, want);
    let r = lines(&replay(&tb.0, &run));
    assert_eq!(r[0]["ok"], true, "{r:?}");
    let reported: Vec<(String, String)> = r[0]["tools"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(n, v)| (n.clone(), v.as_str().unwrap().to_owned()))
        .collect();
    assert_eq!(reported, header.tools);
    let hex = |h: &[u8; 32]| h.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let reported: serde_json::Map<String, Value> = hashes
        .iter()
        .map(|(n, h)| (n.clone(), Value::from(hex(h))))
        .collect();
    assert_eq!(r[0]["tool_sha256"], Value::Object(reported), "{r:?}");
}

#[test]
fn the_2k2_reference_scenario_passes_archives_and_replays_identically() {
    let tb = toolbox(&good());
    let work = Work::new();
    let archive = Dir::new("archive");
    let out = campaign(
        &cli(Some(BRIDGE_BY_PULL_UP)),
        &tb.0,
        &root(),
        &["scenarios/sentinel-01/pullup-2k2.json"],
        &work.firmware,
        &archive.0.join("a"),
    );
    let all = lines(&out);
    assert_eq!(out.status.code(), Some(0), "{all:?} {:?}", out.stderr);
    assert_eq!(all.len(), 2, "{all:?}");
    let (line, summary) = (&all[0], &all[1]);
    assert_eq!(line["scenario"], "pullup-2k2");
    assert_eq!(line["file"], "scenarios/sentinel-01/pullup-2k2.json");
    assert_eq!(line["verdict"], "pass");
    assert_eq!(line["expect"], "pass");
    assert_eq!(line["matched"], true);
    assert_eq!(line["findings"], json!([]));
    assert_eq!(line["expect_findings"], json!([]));
    // The boot's boundary names why it is false, and as a user it always is
    // (AET-WO-1601, PR #96).
    assert_eq!(
        line["uid_boundary"] == true,
        line["uid_boundary_unmet"].is_null(),
        "{line}"
    );
    if !rustix::process::geteuid().is_root() {
        assert_eq!(line["uid_boundary_unmet"], "tool_uid", "{line}");
    }
    assert_eq!(summary["ok"], true);
    assert_eq!(summary["verdict"], "pass");
    assert_eq!(summary["check"], "campaign");
    assert_eq!(summary["scenarios"], 1);
    assert_eq!(summary["matched"], 1);
    assert_eq!(summary["virtual_time_ns"], 100_000_000);
    assert_eq!(summary["trace_bytes"], line["trace_bytes"]);

    let run = PathBuf::from(line["run"].as_str().unwrap());
    assert!(run.is_dir(), "{}", run.display());
    assert_eq!(names(&run), ["manifest.cbor", "trace.cbor"]);
    assert_eq!(
        run.file_name().unwrap().to_str().unwrap(),
        line["run_id"].as_str().unwrap()
    );
    assert_eq!(
        fs::metadata(run.join("trace.cbor")).unwrap().len(),
        line["trace_bytes"].as_u64().unwrap()
    );

    let first = replay(&tb.0, &run);
    let r = lines(&first);
    assert_eq!(first.status.code(), Some(0), "{r:?}");
    assert_eq!(r.len(), 1, "{r:?}");
    assert_eq!(r[0]["ok"], true);
    assert_eq!(r[0]["check"], "replay");
    assert_eq!(r[0]["scenario"], "pullup-2k2");
    assert_eq!(r[0]["verdict"], "pass");
    assert_eq!(r[0]["matched"], true);
    assert_eq!(r[0]["run_id"], line["run_id"]);
    assert_eq!(r[0]["state_sequence_hash"], line["state_sequence_hash"]);
    assert_eq!(r[0]["event_count"], line["event_count"]);
    assert_eq!(r[0]["trace_bytes"], line["trace_bytes"]);
    let artifacts: Vec<&String> = r[0]["artifacts"].as_object().unwrap().keys().collect();
    assert_eq!(
        artifacts,
        ["base", "firmware", "scenario", "specification", "topology"]
    );

    let second = replay(&tb.0, &run);
    assert_eq!(second.status.code(), Some(0));
    assert_eq!(first.stdout, second.stdout);
}

#[test]
fn the_47k_reference_scenario_fails_as_declared_and_replays_to_the_same_hash() {
    let tb = toolbox(&faulted());
    let work = Work::new();
    let archive = Dir::new("archive");
    let out = campaign(
        &cli(Some(BRIDGE_BY_PULL_UP)),
        &tb.0,
        &root(),
        &["scenarios/sentinel-01/pullup-47k.json"],
        &work.firmware,
        &archive.0.join("a"),
    );
    let all = lines(&out);
    assert_eq!(out.status.code(), Some(0), "{all:?} {:?}", out.stderr);
    assert_eq!(all.len(), 2, "{all:?}");
    let line = &all[0];
    assert_eq!(line["scenario"], "pullup-47k");
    assert_eq!(line["verdict"], "fail");
    assert_eq!(line["expect"], "fail");
    assert_eq!(line["matched"], true);
    assert_eq!(
        strings(line, "findings"),
        ["analog_rise_exceeds_ceiling", "i2c_timeout"]
    );
    assert_eq!(all[1]["ok"], true);

    let run = PathBuf::from(line["run"].as_str().unwrap());
    let r = lines(&replay(&tb.0, &run));
    assert_eq!(r[0]["verdict"], "fail");
    assert_eq!(r[0]["matched"], true);
    assert_eq!(r[0]["state_sequence_hash"], line["state_sequence_hash"]);
}

#[test]
fn the_same_campaign_into_a_fresh_archive_gives_the_same_hash() {
    let tb = toolbox(&good());
    let work = Work::new();
    let mut hashes = Vec::new();
    for _ in 0..2 {
        let archive = Dir::new("archive");
        let out = campaign(
            &cli(Some(BRIDGE_BY_PULL_UP)),
            &tb.0,
            &root(),
            &["scenarios/sentinel-01/pullup-2k2.json"],
            &work.firmware,
            &archive.0.join("a"),
        );
        let all = lines(&out);
        assert_eq!(out.status.code(), Some(0), "{all:?}");
        hashes.push((
            all[0]["run_id"].clone(),
            all[0]["state_sequence_hash"].clone(),
            all[0]["trace_bytes"].clone(),
        ));
    }
    assert_eq!(hashes[0], hashes[1]);
}

// 2. `expect` is checked, and for a failure checked exactly (§5.4).

fn spec_run(
    expect: &str,
    findings: &[&str],
    overrides: &str,
    transcript: &str,
) -> (Output, Vec<Value>, Work) {
    let tb = toolbox(transcript);
    let work = Work::new();
    work.dir.write(
        "s.json",
        scenario("case", expect, findings, json_of(overrides)).as_bytes(),
    );
    let out = work.campaign(&cli(Some(BRIDGE_BY_PULL_UP)), &tb.0, &["s.json"]);
    let all = lines(&out);
    (out, all, work)
}

#[test]
fn a_failing_run_that_matches_its_expectation_exits_0() {
    let (out, all, _w) = spec_run(
        "fail",
        &["analog_rise_exceeds_ceiling", "i2c_timeout"],
        PULL_UP_47K,
        &faulted(),
    );
    assert_eq!(out.status.code(), Some(0), "{all:?}");
    assert_eq!(all[0]["matched"], true);
    assert_eq!(all[1]["ok"], true);
}

#[test]
fn a_failing_run_under_an_expect_pass_scenario_exits_1_unmatched() {
    let (out, all, w) = spec_run("pass", &[], PULL_UP_47K, &faulted());
    assert_eq!(out.status.code(), Some(1), "{all:?}");
    assert_eq!(all.len(), 2, "{all:?}");
    assert_eq!(all[0]["verdict"], "fail");
    assert_eq!(all[0]["expect"], "pass");
    assert_eq!(all[0]["matched"], false);
    assert_eq!(all[1]["ok"], false);
    assert_eq!(all[1]["verdict"], "fail");
    assert_eq!(all[1]["scenarios"], 1);
    assert_eq!(all[1]["matched"], 0);
    // The run is archived all the same: the evidence of a mismatch is kept.
    assert_eq!(w.runs().len(), 1);
}

#[test]
fn a_failure_for_a_subset_of_the_expected_findings_is_a_campaign_failure() {
    // The run fails on analog and on i2c_timeout; the scenario names only one.
    let (out, all, _w) = spec_run(
        "fail",
        &["analog_rise_exceeds_ceiling"],
        PULL_UP_47K,
        &faulted(),
    );
    assert_eq!(out.status.code(), Some(1), "{all:?}");
    assert_eq!(all[0]["verdict"], "fail");
    assert_eq!(all[0]["matched"], false);
    assert_eq!(all[1]["ok"], false);
}

#[test]
fn a_failure_for_a_superset_or_a_wrong_finding_kind_is_a_campaign_failure() {
    for expected in [
        &[
            "analog_rise_exceeds_ceiling",
            "i2c_timeout",
            "register_mismatch",
        ][..],
        &["register_mismatch"][..],
        &["i2c_timeout"][..],
    ] {
        let (out, all, _w) = spec_run("fail", expected, PULL_UP_47K, &faulted());
        assert_eq!(out.status.code(), Some(1), "{expected:?}: {all:?}");
        assert_eq!(all[0]["matched"], false, "{expected:?}");
        assert_eq!(all[1]["ok"], false, "{expected:?}");
    }
}

#[test]
fn a_passing_run_under_an_expect_fail_scenario_exits_1() {
    let (out, all, _w) = spec_run("fail", &["i2c_timeout"], PULL_UP_2K2, &good());
    assert_eq!(out.status.code(), Some(1), "{all:?}");
    assert_eq!(all[0]["verdict"], "pass");
    assert_eq!(all[0]["expect"], "fail");
    assert_eq!(all[0]["matched"], false);
}

// 3. `line_held_low`.

#[test]
fn a_held_low_sda_line_is_never_sent_to_the_bridge_and_faults_the_bus() {
    let tb = toolbox(&faulted());
    let work = Work::new();
    work.dir.write(
        "s.json",
        scenario(
            "sda-low",
            "fail",
            &["i2c_line_held_low", "i2c_timeout"],
            json!([{ "bus": "SENSORS", "line_held_low": "sda" }]),
        )
        .as_bytes(),
    );
    // Asked about SDA, the bridge stub exits 9 and the campaign would stop.
    let out = work.campaign(&cli(Some(BRIDGE_SCL_ONLY)), &tb.0, &["s.json"]);
    let all = lines(&out);
    assert_eq!(out.status.code(), Some(0), "{all:?} {:?}", out.stderr);
    assert_eq!(all[0]["verdict"], "fail");
    assert_eq!(all[0]["matched"], true);
    assert_eq!(
        strings(&all[0], "findings"),
        ["i2c_line_held_low", "i2c_timeout"]
    );
    let run = PathBuf::from(all[0]["run"].as_str().unwrap());
    let r = lines(&replay(&tb.0, &run));
    assert_eq!(r[0]["ok"], true);
    assert_eq!(r[0]["matched"], true);
    assert_eq!(r[0]["verdict"], "fail");
    assert_eq!(r[0]["state_sequence_hash"], all[0]["state_sequence_hash"]);
}

#[test]
fn holding_both_lines_low_needs_no_bridge_at_all() {
    let tb = toolbox(&faulted());
    let work = Work::new();
    work.dir.write(
        "s.json",
        scenario(
            "both-low",
            "fail",
            &["i2c_line_held_low", "i2c_timeout"],
            json!([
                { "bus": "SENSORS", "line_held_low": "sda" },
                { "bus": "SENSORS", "line_held_low": "scl" },
            ]),
        )
        .as_bytes(),
    );
    let out = work.campaign(&cli(None), &tb.0, &["s.json"]);
    let all = lines(&out);
    assert_eq!(out.status.code(), Some(0), "{all:?} {:?}", out.stderr);
    assert_eq!(all[0]["matched"], true);
    assert_eq!(
        strings(&all[0], "findings"),
        ["i2c_line_held_low", "i2c_timeout"]
    );
    let run = PathBuf::from(all[0]["run"].as_str().unwrap());
    let r = lines(&replay(&tb.0, &run));
    assert_eq!(r[0]["matched"], true);
}

// 4. Refusals before anything runs.

/// A campaign over scenario files written into a fresh working directory,
/// expecting a refusal and no run archived.
fn refused_before_running(
    files: &[(&str, String)],
    scenarios: &[&str],
    code: i32,
    kind: &str,
) -> Value {
    let tb = toolbox(&good());
    let work = Work::new();
    for (name, body) in files {
        work.dir.write(name, body.as_bytes());
    }
    let out = work.campaign(&cli(Some(BRIDGE_BY_PULL_UP)), &tb.0, scenarios);
    let v = expect_refusal(&out, code, kind);
    assert!(work.runs().is_empty(), "{:?}", work.runs());
    v
}

fn scenario_with_base(base: &str) -> String {
    let mut v = json_of(&scenario("case", "pass", &[], json_of(PULL_UP_2K2)));
    v["base"] = json!(base);
    v.to_string()
}

#[test]
fn an_absolute_base_is_refused_before_a_run() {
    refused_before_running(
        &[("s.json", scenario_with_base("/etc/passwd"))],
        &["s.json"],
        3,
        "BaseOutsideRoot",
    );
}

#[test]
fn a_base_escaping_the_current_directory_by_dotdot_is_refused() {
    let tb = toolbox(&good());
    let outer = Dir::new("outer");
    outer.write("spec.json", &spec_bytes());
    let inner = outer.0.join("work");
    fs::create_dir(&inner).unwrap();
    fs::write(inner.join("s.json"), scenario_with_base("../spec.json")).unwrap();
    let fw = outer.write("fw.elf", &elf());
    let archive = inner.join("archive");
    let out = campaign(
        &cli(Some(BRIDGE_BY_PULL_UP)),
        &tb.0,
        &inner,
        &["s.json"],
        &fw,
        &archive,
    );
    expect_refusal(&out, 3, "BaseOutsideRoot");
    assert!(!archive.exists() || names(&archive).is_empty());
}

#[test]
fn a_base_through_a_symlink_pointing_outside_is_refused() {
    let tb = toolbox(&good());
    let work = Work::new();
    let outside = Dir::new("outside");
    let target = outside.write("spec.json", &spec_bytes());
    std::os::unix::fs::symlink(&target, work.cwd().join("link.json")).unwrap();
    work.dir
        .write("s.json", scenario_with_base("link.json").as_bytes());
    let out = work.campaign(&cli(Some(BRIDGE_BY_PULL_UP)), &tb.0, &["s.json"]);
    expect_refusal(&out, 3, "BaseOutsideRoot");
    assert!(work.runs().is_empty());
}

#[test]
fn a_generated_platform_file_is_not_a_base() {
    let repl = fs::read_to_string(root().join("boards/sentinel-01/sentinel-01.repl")).unwrap();
    refused_before_running(
        &[("p.repl", repl), ("s.json", scenario_with_base("p.repl"))],
        &["s.json"],
        3,
        "InvalidJson",
    );
}

#[test]
fn a_solved_topology_is_not_a_base() {
    let work = Work::new();
    let tb = toolbox(&good());
    let solved = run_cli(
        &cli(None),
        &tb.0,
        work.cwd(),
        &[os("solve"), os("--file"), os("spec.json")],
    );
    assert_eq!(solved.status.code(), Some(0), "{solved:?}");
    work.dir.write("topology.json", &solved.stdout);
    work.dir
        .write("s.json", scenario_with_base("topology.json").as_bytes());
    let out = work.campaign(&cli(Some(BRIDGE_BY_PULL_UP)), &tb.0, &["s.json"]);
    // A solved topology is at version 6 and a specification at version 8
    // (`AET-WO-4210`: `accept_lifecycle`, after `AET-WO-4300d`'s 7), so the
    // reader refuses it at the version, before its shape: refused before
    // running either way.
    expect_refusal(&out, 2, "UnsupportedSchemaVersion");
    assert!(work.runs().is_empty());
}

#[test]
fn an_unknown_scenario_key_is_refused() {
    let mut v = json_of(&scenario("case", "pass", &[], json_of(PULL_UP_2K2)));
    v["surprise"] = json!(1);
    refused_before_running(
        &[("s.json", v.to_string())],
        &["s.json"],
        2,
        "SchemaViolation",
    );
}

/// `AET-WO-1102`: a scenario's name is an identifier. Each of these reached
/// the verdict, the archive and `MANIFEST.json` before; now none runs.
#[test]
fn a_scenario_name_that_is_no_identifier_is_refused_before_a_run() {
    for name in ["a\"b", "a/b", "a$b", "a{b}", "2026-11-13", "x12:34:56y"] {
        let s = scenario(name, "pass", &[], json_of(PULL_UP_2K2));
        let v = refused_before_running(&[("s.json", s)], &["s.json"], 2, "SchemaViolation");
        let message = v["error"]["message"].as_str().unwrap();
        assert!(
            message.contains("is not an identifier"),
            "{name}: {message}"
        );
    }
}

#[test]
fn an_unknown_override_key_is_refused() {
    let s = scenario(
        "case",
        "pass",
        &[],
        json!([{ "bus": "SENSORS", "pull_up_ohms": 2200, "surprise": 1 }]),
    );
    refused_before_running(&[("s.json", s)], &["s.json"], 2, "SchemaViolation");
}

#[test]
fn an_unknown_bus_is_refused() {
    let s = scenario(
        "case",
        "pass",
        &[],
        json!([{ "bus": "NOPE", "pull_up_ohms": 2200 }]),
    );
    refused_before_running(&[("s.json", s)], &["s.json"], 2, "UnknownBus");
}

/// `AET-WO-2302` D5: an open RX line on a port the specification does not
/// declare is refused before any run (`INV-06`), and a version-2 file may
/// not open one at all.
#[test]
fn an_open_rx_line_on_an_unknown_port_is_refused() {
    let mut s = json_of(&scenario(
        "case",
        "fail",
        &["serial_echo_missing"],
        json!([{ "serial_rx_open": "NOPE" }]),
    ));
    s["schema_version"] = json!(3);
    let v = refused_before_running(
        &[("s.json", s.to_string())],
        &["s.json"],
        2,
        "UnknownSerialPort",
    );
    assert_eq!(v["error"]["id"], "NOPE", "{v}");
    s["schema_version"] = json!(2);
    refused_before_running(
        &[("s.json", s.to_string())],
        &["s.json"],
        2,
        "SchemaViolation",
    );
}

#[test]
fn a_zero_pull_up_is_refused_as_an_invalid_specification() {
    let s = scenario(
        "case",
        "pass",
        &[],
        json!([{ "bus": "SENSORS", "pull_up_ohms": 0 }]),
    );
    let tb = toolbox(&good());
    let work = Work::new();
    work.dir.write("s.json", s.as_bytes());
    let out = work.campaign(&cli(Some(BRIDGE_BY_PULL_UP)), &tb.0, &["s.json"]);
    let v = refusal(&out);
    assert_eq!(out.status.code(), Some(2), "{v}");
    // The specification's own rule names it, not the campaign's.
    let kind = v["error"]["kind"].as_str().unwrap();
    assert_ne!(kind, "SchemaViolation", "{v}");
    assert!(work.runs().is_empty());
    eprintln!("zero pull-up refused as {kind}");
}

#[test]
fn the_same_scenario_file_twice_is_a_duplicate() {
    refused_before_running(
        &[(
            "s.json",
            scenario("case", "pass", &[], json_of(PULL_UP_2K2)),
        )],
        &["s.json", "s.json"],
        2,
        "DuplicateScenario",
    );
}

#[test]
fn a_second_campaign_into_the_same_archive_is_refused_and_the_run_is_untouched() {
    let tb = toolbox(&good());
    let work = Work::new();
    work.dir.write(
        "s.json",
        scenario("case", "pass", &[], json_of(PULL_UP_2K2)).as_bytes(),
    );
    let c = cli(Some(BRIDGE_BY_PULL_UP));
    let first = work.campaign(&c, &tb.0, &["s.json"]);
    assert_eq!(first.status.code(), Some(0), "{:?}", lines(&first));
    let runs = work.runs();
    assert_eq!(runs.len(), 1);
    let read = |run: &Path| -> Vec<Vec<u8>> {
        ["trace.cbor", "manifest.cbor"]
            .iter()
            .map(|f| fs::read(run.join(f)).unwrap())
            .collect()
    };
    let before = read(&runs[0]);

    let second = work.campaign(&c, &tb.0, &["s.json"]);
    expect_refusal(&second, 3, "RunExists");
    assert_eq!(work.runs(), runs);
    assert_eq!(names(&runs[0]), ["manifest.cbor", "trace.cbor"]);
    assert_eq!(before, read(&runs[0]));
}

#[test]
fn a_bad_second_scenario_stops_the_campaign_before_the_first_runs() {
    let bad = scenario(
        "bad",
        "pass",
        &[],
        json!([{ "bus": "NOPE", "pull_up_ohms": 2200 }]),
    );
    let tb = toolbox(&good());
    let work = Work::new();
    work.dir.write(
        "good.json",
        scenario("good", "pass", &[], json_of(PULL_UP_2K2)).as_bytes(),
    );
    work.dir.write("bad.json", bad.as_bytes());
    let out = work.campaign(
        &cli(Some(BRIDGE_BY_PULL_UP)),
        &tb.0,
        &["good.json", "bad.json"],
    );
    // One line only: the refusal, no scenario line for `good`.
    expect_refusal(&out, 2, "UnknownBus");
    assert!(work.runs().is_empty());
    assert!(!work.archive.exists() || names(&work.archive).is_empty());
}

// 5. `replay` refusals.

/// A committed passing run: its tools, working directory and run directory.
fn a_run() -> (Dir, Work, PathBuf) {
    let tb = toolbox(&good());
    let work = Work::new();
    work.dir.write(
        "s.json",
        scenario("case", "pass", &[], json_of(PULL_UP_2K2)).as_bytes(),
    );
    let out = work.campaign(&cli(Some(BRIDGE_BY_PULL_UP)), &tb.0, &["s.json"]);
    assert_eq!(out.status.code(), Some(0), "{:?}", lines(&out));
    let run = work.runs().pop().unwrap();
    (tb, work, run)
}

#[test]
fn replaying_a_missing_directory_is_refused() {
    let tb = toolbox(&good());
    let dir = Dir::new("empty");
    let out = replay(&tb.0, &dir.0.join("absent"));
    let v = refusal(&out);
    assert_eq!(out.status.code(), Some(3), "{v}");
    assert_eq!(v["error"]["kind"], "Io", "{v}");
}

/// The offset of the first run of `needle` in `hay`.
fn find(hay: &[u8], needle: &[u8]) -> usize {
    hay.windows(needle.len())
        .position(|w| w == needle)
        .expect("the needle is in the trace")
}

/// The expected instruction count's integer payload: 10,000,000 is 0x989680.
const INSTRUCTION_COUNT_CBOR: [u8; 5] = [0x1a, 0x00, 0x98, 0x96, 0x80];

#[test]
fn a_one_byte_change_with_the_manifest_resealed_diverges_on_replay() {
    let (tb, _work, run) = a_run();
    let path = run.join("trace.cbor");
    let mut trace = fs::read(&path).unwrap();
    let at = find(&trace, &INSTRUCTION_COUNT_CBOR) + 4;
    trace[at] ^= 1;
    fs::write(&path, &trace).unwrap();

    let manifest_path = run.join("manifest.cbor");
    let old = cbor::decode_exact(&fs::read(&manifest_path).unwrap()).unwrap();
    let old = Manifest::from_value(&old).unwrap();
    let sealed = Manifest {
        trace_bytes: trace.len() as u64,
        trace_sha256: Sha256::digest(&trace).into(),
        event_count: old.event_count,
        state_hash: old.state_hash,
    };
    fs::write(&manifest_path, cbor::to_bytes(&sealed.to_value())).unwrap();
    let out = replay(&tb.0, &run);
    expect_refusal(&out, 3, "ReplayDiverged");
}

#[test]
fn a_synthetic_run_is_not_a_campaign_run() {
    let tb = toolbox(&good());
    let dir = Dir::new("synthetic");
    let header = synthetic::header(7);
    let id: String = header.run_id.iter().map(|b| format!("{b:02x}")).collect();
    // Named by its run id, so only what it holds is judged.
    let run = dir.0.join(&id);
    let mut w = TraceWriter::create(&run, &header).unwrap();
    let events: Vec<Event> = synthetic::events(7).take(20).collect();
    for e in &events {
        w.append(e).unwrap();
    }
    w.commit().unwrap();
    let out = replay(&tb.0, &run);
    expect_refusal(&out, 3, "NotACampaignRun");
    // The same run under another name is not that run (adversarial F3).
    let renamed = dir.0.join("run");
    fs::rename(&run, &renamed).unwrap();
    expect_refusal(&replay(&tb.0, &renamed), 3, "RunIdMismatch");
}

// 6. Gaps found by the adversarial pass and the mutation run.

/// As `run_cli`, but a child that has not exited in 20 s is killed and the
/// test fails: a FIFO that is opened for reading must never hang the tool.
fn run_guarded(cli: &Path, path: &Path, cwd: &Path, args: &[&OsStr]) -> Output {
    let mut child = Command::new(cli)
        .args(args)
        .current_dir(cwd)
        .env_clear()
        .env("HOME", std::env::var_os("HOME").unwrap_or_default())
        .env("PATH", path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let start = std::time::Instant::now();
    loop {
        if child.try_wait().unwrap().is_some() {
            return child.wait_with_output().unwrap();
        }
        if start.elapsed() > std::time::Duration::from_secs(20) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the tool did not return in 20 s: a FIFO hung it");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

fn mkfifo(path: &Path) {
    let status = Command::new("mkfifo").arg(path).status().unwrap();
    assert!(status.success(), "mkfifo {}", path.display());
}

fn hex_of(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn an_absolute_base_inside_the_current_directory_is_still_refused() {
    let tb = toolbox(&good());
    let work = Work::new();
    let inside = work.cwd().join("spec.json");
    assert!(inside.is_file());
    work.dir.write(
        "s.json",
        scenario_with_base(inside.to_str().unwrap()).as_bytes(),
    );
    let out = work.campaign(&cli(Some(BRIDGE_BY_PULL_UP)), &tb.0, &["s.json"]);
    expect_refusal(&out, 3, "BaseOutsideRoot");
    assert!(work.runs().is_empty());
}

#[test]
fn a_base_that_is_a_directory_is_refused() {
    let tb = toolbox(&good());
    let work = Work::new();
    fs::create_dir(work.cwd().join("subdir")).unwrap();
    for (i, base) in ["subdir", "."].into_iter().enumerate() {
        let name = format!("s{i}.json");
        work.dir.write(&name, scenario_with_base(base).as_bytes());
        let out = work.campaign(&cli(Some(BRIDGE_BY_PULL_UP)), &tb.0, &[&name]);
        expect_refusal(&out, 3, "BaseOutsideRoot");
    }
    assert!(work.runs().is_empty());
}

#[test]
fn a_base_that_is_a_fifo_is_refused_without_hanging() {
    let tb = toolbox(&good());
    let work = Work::new();
    mkfifo(&work.cwd().join("base.fifo"));
    work.dir
        .write("s.json", scenario_with_base("base.fifo").as_bytes());
    let c = cli(Some(BRIDGE_BY_PULL_UP));
    let mut args = vec![os("campaign"), os("--scenarios"), os("s.json")];
    args.extend([
        os("--firmware"),
        work.firmware.as_os_str(),
        os("--archive"),
        work.archive.as_os_str(),
    ]);
    let out = run_guarded(&c, &tb.0, work.cwd(), &args);
    expect_refusal(&out, 3, "BaseOutsideRoot");
    assert!(work.runs().is_empty());
}

#[test]
fn a_campaign_with_one_matching_and_one_unmatched_scenario_exits_1() {
    let tb = toolbox(&good());
    let work = Work::new();
    work.dir.write(
        "ok.json",
        scenario("ok", "pass", &[], json_of(PULL_UP_2K2)).as_bytes(),
    );
    // Passes at 2k2, so its expectation of a failure is not met.
    work.dir.write(
        "bad.json",
        scenario("bad", "fail", &["i2c_timeout"], json_of(PULL_UP_2K2)).as_bytes(),
    );
    let out = work.campaign(
        &cli(Some(BRIDGE_BY_PULL_UP)),
        &tb.0,
        &["ok.json", "bad.json"],
    );
    let all = lines(&out);
    assert_eq!(out.status.code(), Some(1), "{all:?} {:?}", out.stderr);
    assert_eq!(all.len(), 3, "{all:?}");
    assert_eq!(all[0]["scenario"], "ok");
    assert_eq!(all[0]["matched"], true);
    assert_eq!(all[1]["scenario"], "bad");
    assert_eq!(all[1]["matched"], false);
    assert_eq!(all[2]["check"], "campaign");
    assert_eq!(all[2]["scenarios"], 2);
    assert_eq!(all[2]["matched"], 1);
    assert_eq!(all[2]["ok"], false);
    assert_eq!(work.runs().len(), 2);
}

#[test]
fn a_run_directory_that_is_a_symlink_to_a_real_run_is_refused() {
    let (tb, work, run) = a_run();
    let link = work.cwd().join("linked-run");
    std::os::unix::fs::symlink(&run, &link).unwrap();
    // The real run replays; the link to it does not.
    assert_eq!(replay(&tb.0, &run).status.code(), Some(0));
    expect_refusal(&replay(&tb.0, &link), 3, "UnexpectedEntry");
}

#[test]
fn a_trace_that_is_a_symlink_to_an_identical_copy_is_refused() {
    let (tb, _work, run) = a_run();
    let outside = Dir::new("outside");
    let copy = outside.write("trace.cbor", &fs::read(run.join("trace.cbor")).unwrap());
    fs::remove_file(run.join("trace.cbor")).unwrap();
    std::os::unix::fs::symlink(&copy, run.join("trace.cbor")).unwrap();
    expect_refusal(&replay(&tb.0, &run), 3, "UnexpectedEntry");
}

#[test]
fn a_manifest_that_is_a_fifo_is_refused_without_hanging() {
    let (tb, _work, run) = a_run();
    fs::remove_file(run.join("manifest.cbor")).unwrap();
    mkfifo(&run.join("manifest.cbor"));
    let out = run_guarded(
        &cli(None),
        &tb.0,
        &root(),
        &[os("replay"), os("--archive"), run.as_os_str()],
    );
    expect_refusal(&out, 3, "UnexpectedEntry");
}

/// Rewrite the run `run` into a fresh directory named by the original run id,
/// its header and its records edited first, with every record and so the state
/// hash recomputed.
fn reseal(
    run: &Path,
    edit_header: impl FnOnce(&mut aethelgard_chaos::Header),
    edit_records: impl FnOnce(&mut Vec<Record>),
) -> (Dir, PathBuf) {
    let old = aethelgard_chaos::replay_dir(run).unwrap();
    let mut header = old.header.clone();
    edit_header(&mut header);
    let mut records = old.state.records;
    edit_records(&mut records);
    let dir = Dir::new("resealed");
    let new = dir.0.join(hex_of(&old.header.run_id));
    let mut w = TraceWriter::create(&new, &header).unwrap();
    for record in records {
        let timestamp = if record.before_boot() { 0 } else { 100_000_000 };
        w.append(&Event::Record { timestamp, record }).unwrap();
    }
    w.commit().unwrap();
    (dir, new)
}

#[test]
fn a_run_resealed_with_the_same_header_replays_so_the_next_test_is_not_vacuous() {
    let (tb, _work, run) = a_run();
    let (_dir, new) = reseal(&run, |_| {}, |_| {});
    let original = lines(&replay(&tb.0, &run));
    let again = replay(&tb.0, &new);
    let again = lines(&again);
    assert_eq!(again[0]["ok"], true, "{again:?}");
    assert_eq!(
        again[0]["state_sequence_hash"],
        original[0]["state_sequence_hash"]
    );
}

#[test]
fn a_run_with_a_consistently_resealed_but_changed_header_is_not_a_campaign_run() {
    let (tb, _work, run) = a_run();
    let (_dir, new) = reseal(
        &run,
        |h| {
            let firmware = h.artifacts.iter_mut().find(|(n, _)| n == "firmware");
            firmware.unwrap().1[0] ^= 1;
        },
        |_| {},
    );
    // Trace hash, byte count and state hash all agree; only the run id does not.
    expect_refusal(&replay(&tb.0, &new), 3, "NotACampaignRun");
}

// 7. `attribute` (`AET-WO-3100` §1.3).

fn attribute(tools: &Path, run: &Path) -> Output {
    run_cli(
        &cli(None),
        tools,
        &root(),
        &[os("attribute"), os("--archive"), run.as_os_str()],
    )
}

#[test]
fn attribute_names_a_passing_run_none_twice_in_identical_bytes() {
    let (tb, _work, run) = a_run();
    let first = attribute(&tb.0, &run);
    let a = refusal(&first);
    assert_eq!(first.status.code(), Some(0), "{a}");
    assert_eq!(
        (&a["ok"], &a["check"], &a["domain"], &a["rule"]),
        (
            &json!(true),
            &json!("attribute"),
            &json!("none"),
            &json!("N1")
        )
    );
    for key in ["evidence", "symptoms", "masked", "unexplained"] {
        assert_eq!(a[key], json!([]), "{key}");
    }
    let r = refusal(&replay(&tb.0, &run));
    assert_eq!(a["run_id"], r["run_id"]);
    assert_eq!(a["state_sequence_hash"], r["state_sequence_hash"]);
    assert_eq!(attribute(&tb.0, &run).stdout, first.stdout);
}

#[test]
fn attribute_names_the_47k_run_electrical_with_its_rises_and_fault() {
    let tb = toolbox(&faulted());
    let work = Work::new();
    let archive = Dir::new("archive");
    let out = campaign(
        &cli(Some(BRIDGE_BY_PULL_UP)),
        &tb.0,
        &root(),
        &["scenarios/sentinel-01/pullup-47k.json"],
        &work.firmware,
        &archive.0.join("a"),
    );
    assert_eq!(out.status.code(), Some(0), "{:?}", lines(&out));
    let run = PathBuf::from(lines(&out)[0]["run"].as_str().unwrap());
    let got = attribute(&tb.0, &run);
    let a = refusal(&got);
    assert_eq!(got.status.code(), Some(0), "{a}");
    assert_eq!(
        (&a["domain"], &a["rule"]),
        (&json!("electrical"), &json!("E1"))
    );
    let kinds: Vec<u64> = a["evidence"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["kind"].as_u64().unwrap())
        .collect();
    assert_eq!(kinds, [7, 7, 9]);
    // Every record decided before the boot is at virtual time 0, the rest at
    // the boot's end.
    let trace = fs::read(run.join("trace.cbor")).unwrap();
    let (_, mut at) = cbor::decode_prefix(&trace, 0).unwrap();
    let mut times = Vec::new();
    while at < trace.len() {
        let (item, next) = cbor::decode_prefix(&trace, at).unwrap();
        times.push(Event::from_value(&item).unwrap().timestamp());
        at = next;
    }
    let records = aethelgard_chaos::replay_dir(&run).unwrap().state.records;
    for (t, r) in times.iter().zip(&records) {
        let want = if r.before_boot() { 0 } else { 100_000_000 };
        assert_eq!(*t, want, "{r:?}");
    }
    // The campaign wrote kind 15 from the solved topology, right after kind 6.
    let Record::I2cBusSolved {
        bus,
        peripheral,
        lines,
        devices,
    } = &records[2]
    else {
        panic!("{:?}", records[2]);
    };
    assert_eq!((bus.as_str(), peripheral.as_str()), ("SENSORS", "I2C1"));
    let lines: Vec<(&str, &str, &str, u8, u64)> = lines
        .iter()
        .map(|l| {
            (
                l.signal.as_str(),
                l.net.as_str(),
                l.pin.as_str(),
                l.alternate_function,
                l.ceiling_ps,
            )
        })
        .collect();
    assert_eq!(
        lines,
        [
            ("I2C1_SCL", "I2C_SCL", "PB6", 4, 300_000),
            ("I2C1_SDA", "I2C_SDA", "PB7", 4, 300_000)
        ]
    );
    assert_eq!(devices, &[("U2".to_owned(), 0x76), ("U3".to_owned(), 0x48)]);
}

#[test]
fn an_indeterminate_run_exits_1_with_its_unexplained_finding_named() {
    let (tb, _work, run) = a_run();
    let (_dir, forged) = reseal(
        &run,
        |_| {},
        |r| {
            let last = r.len() - 1;
            r[last] = Record::Verdict {
                pass: false,
                findings: vec![("renode_error_log".into(), "error".into(), 1)],
            };
        },
    );
    let out = attribute(&tb.0, &forged);
    let a = refusal(&out);
    assert_eq!(out.status.code(), Some(1), "{a}");
    assert_eq!(
        (&a["ok"], &a["domain"], &a["rule"], &a["unexplained"]),
        (
            &json!(false),
            &json!("indeterminate"),
            &json!("I1"),
            &json!(["renode_error_log"])
        )
    );
}

#[test]
fn attribute_refuses_whatever_replay_refuses_with_the_same_bytes_and_code() {
    let (tb, _work, run) = a_run();
    let same = |dir: &Path, kind: &str| {
        let (a, r) = (attribute(&tb.0, dir), replay(&tb.0, dir));
        assert_eq!(a.stdout, r.stdout, "{kind}");
        assert_eq!(a.status.code(), r.status.code(), "{kind}");
        expect_refusal(&a, 3, kind);
    };
    let scratch = Dir::new("refusals");
    same(&scratch.0.join("absent"), "Io");
    // A one-byte change, and a run copied under another name.
    let copy = |label: &str| {
        let to = scratch.0.join(label).join(run.file_name().unwrap());
        fs::create_dir_all(&to).unwrap();
        for name in ["trace.cbor", "manifest.cbor"] {
            fs::copy(run.join(name), to.join(name)).unwrap();
        }
        to
    };
    let flipped = copy("flip");
    let mut trace = fs::read(flipped.join("trace.cbor")).unwrap();
    let at = find(&trace, &INSTRUCTION_COUNT_CBOR) + 4;
    trace[at] ^= 1;
    fs::write(flipped.join("trace.cbor"), &trace).unwrap();
    same(&flipped, "HashMismatch");
    let renamed = scratch.0.join("renamed");
    fs::rename(copy("rename"), &renamed).unwrap();
    same(&renamed, "RunIdMismatch");
    let extra = copy("extra");
    fs::write(extra.join("notes.txt"), b"x").unwrap();
    same(&extra, "UnexpectedEntry");
    // A forged join: kind 15 dropped and the run re-sealed.
    let (_d, no_join) = reseal(
        &run,
        |_| {},
        |r| r.retain(|x| !matches!(x, Record::I2cBusSolved { .. })),
    );
    same(&no_join, "NotACampaignRun");
}

#[test]
fn attribute_needs_nothing_but_the_run_directory() {
    let (tb, _work, run) = a_run();
    let before = attribute(&tb.0, &run);
    // Another working directory, an empty PATH, and the run moved elsewhere.
    let elsewhere = Dir::new("elsewhere");
    let moved = elsewhere.0.join(run.file_name().unwrap());
    fs::create_dir_all(&moved).unwrap();
    for name in ["trace.cbor", "manifest.cbor"] {
        fs::copy(run.join(name), moved.join(name)).unwrap();
    }
    let empty = Dir::new("empty-path");
    let after = run_cli(
        &cli(None),
        &empty.0,
        &empty.0,
        &[os("attribute"), os("--archive"), moved.as_os_str()],
    );
    assert_eq!(after.status.code(), Some(0));
    assert_eq!(after.stdout, before.stdout);
    let _ = tb;
}

/// `AET-WO-1203` §3, the review's A2 inputs: a pull-up below the sink floor is
/// a `solve` refusal, so a scenario's override of it never reaches a run.
#[test]
fn a_pull_up_below_the_sink_floor_in_an_override_is_refused_before_any_run() {
    for ohms in [24, 50, 100] {
        let body = scenario(
            "low",
            "pass",
            &[],
            json!([{"bus": "SENSORS", "pull_up_ohms": ohms}]),
        );
        let v = refused_before_running(
            &[("low.json", body)],
            &["low.json"],
            2,
            "PullUpBelowSinkFloor",
        );
        assert_eq!(v["error"]["id"], "SENSORS", "{v}");
    }
}

// 8. `propose` (`AET-WO-3200` §1.3, §3.4 and §3.5), with the stub tools.

fn propose(tools: &Path, cwd: &Path, run: &Path, scenario: &str, out: &Path) -> Output {
    run_cli(
        &cli(None),
        tools,
        cwd,
        &[
            os("propose"),
            os("--archive"),
            run.as_os_str(),
            os("--scenario"),
            os(scenario),
            os("--out"),
            out.as_os_str(),
        ],
    )
}

const S47: &str = "s47.json";

/// The 47 kOhm run, archived from a work directory holding the scenario it ran.
fn a_47k_run() -> (Dir, Work, PathBuf) {
    let tb = toolbox(&faulted());
    let work = Work::new();
    let findings = ["analog_rise_exceeds_ceiling", "i2c_timeout"];
    let text = scenario("p47", "fail", &findings, json_of(PULL_UP_47K));
    work.dir.write(S47, text.as_bytes());
    let out = work.campaign(&cli(Some(BRIDGE_BY_PULL_UP)), &tb.0, &[S47]);
    assert_eq!(out.status.code(), Some(0), "{:?}", lines(&out));
    let run = work.runs().pop().unwrap();
    (tb, work, run)
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn propose_on_the_47k_run_changes_only_the_pull_up_to_2700_in_identical_bytes_twice() {
    let (tb, work, run) = a_47k_run();
    // The bus fault the CLI's analog pass wrote names the cause evolve's rule
    // reads, so the rule and the writer cannot drift apart unseen.
    let records = aethelgard_chaos::replay_dir(&run).unwrap().state.records;
    assert!(
        records
            .iter()
            .any(|r| matches!(r, Record::BusFault { from, .. }
        if from == &[aethelgard_evolve::propose::PAST_CEILING_CAUSE.to_owned()]))
    );

    let first = work.dir.0.join("p1");
    let out = propose(&tb.0, work.cwd(), &run, S47, &first);
    let line = refusal(&out);
    assert_eq!(out.status.code(), Some(0), "{line}");
    assert_eq!(
        (
            &line["ok"],
            &line["check"],
            &line["outcome"],
            &line["proposer"]
        ),
        (
            &json!(true),
            &json!("propose"),
            &json!("proposal"),
            &json!("rules")
        )
    );
    assert_eq!(names(&first), ["proposal.json", "proposed-spec.json"]);
    let p = read_json(&first.join("proposal.json"));
    assert_eq!(
        p["changes"],
        json!([{"bus": "SENSORS", "pull_up_ohms": 2700}])
    );
    let s = &p["sizing"][0];
    assert_eq!(
        [
            &s["r_now_ohms"],
            &s["rise_worst_ps"],
            &s["ceiling_ps"],
            &s["r_target_ohms"],
            &s["rp_min_ohms"],
            &s["e12_ohms"],
            &s["predicted_rise_ps"]
        ],
        [
            &json!(47_000),
            // The stub bridge's 3,982.3 ns.
            &json!(3_982_300),
            &json!(300_000),
            &json!(2832),
            &json!(1022),
            &json!(2700),
            &json!(228_771)
        ]
    );
    assert_eq!(
        (&p["attribution"]["domain"], &p["attribution"]["rule"]),
        (&json!("electrical"), &json!("E1"))
    );
    assert_eq!(p["attribution"]["masked"], json!([]));
    assert!(
        p["note"]
            .as_str()
            .unwrap()
            .contains("computed from declared values")
    );
    let r = refusal(&replay(&tb.0, &run));
    assert_eq!(p["run_id"], r["run_id"]);
    assert_eq!(p["state_sequence_hash"], r["state_sequence_hash"]);
    assert_eq!(p["schema_version"], 1);
    // Each hash is the run's own artifact of that name, and the base's is the
    // file's.
    for (key, artifact) in [
        ("base_sha256", "base"),
        ("specification_sha256", "specification"),
        ("topology_sha256", "topology"),
    ] {
        assert_eq!(p[key], r["artifacts"][artifact], "{key}");
    }
    assert_eq!(p["scenario"]["sha256"], r["artifacts"]["scenario"]);
    assert_eq!(
        p["base_sha256"],
        json!(hex_of(&Sha256::digest(spec_bytes())))
    );
    // The line names each file it wrote, with its sha256.
    for name in ["proposal.json", "proposed-spec.json"] {
        let bytes = fs::read(first.join(name)).unwrap();
        assert_eq!(
            line["files"][name],
            json!(hex_of(&Sha256::digest(&bytes))),
            "{name}"
        );
    }
    assert_eq!(line["files"].as_object().unwrap().len(), 2);

    // The changes are the scenario override form, and that form holds only
    // a pull-up: the other two overrides describe faults (review A8.11).
    let as_scenario = json!({"schema_version": 1, "name": "x", "base": "b",
        "expect": "pass", "expect_findings": [], "overrides": p["changes"]});
    let parsed =
        aethelgard_chaos::campaign::Scenario::parse(as_scenario.to_string().as_bytes()).unwrap();
    assert!(
        parsed
            .overrides
            .iter()
            .all(|o| matches!(o, aethelgard_chaos::record::Override::PullUpOhms { .. }))
    );

    // The proposed specification is the run's effective one with that one
    // field changed, and its hash is the one proposal.json names.
    let spec_bytes_out = fs::read(first.join("proposed-spec.json")).unwrap();
    assert_eq!(
        p["proposed_specification_sha256"],
        json!(hex_of(&Sha256::digest(&spec_bytes_out)))
    );
    let mut effective: Value = serde_json::from_slice(&spec_bytes()).unwrap();
    let buses = effective["i2c_buses"].as_array_mut().unwrap();
    let sensors = buses.iter_mut().find(|b| b["id"] == "SENSORS").unwrap();
    sensors["pull_up_ohms"] = json!(2700);
    // The engine writes version 19's `hse_hz: 0` back as `hse: null`
    // (`AET-WO-4240a`).
    let mcu = effective["mcu"].as_object_mut().unwrap();
    assert_eq!(mcu.remove("hse_hz"), Some(json!(0)));
    mcu.insert("hse".into(), Value::Null);
    let proposed: Value = serde_json::from_slice(&spec_bytes_out).unwrap();
    assert_eq!(proposed, effective);
    let v = run_cli(
        &cli(None),
        &tb.0,
        work.cwd(),
        &[
            os("validate"),
            os("--file"),
            first.join("proposed-spec.json").as_os_str(),
        ],
    );
    assert_eq!(v.status.code(), Some(0));

    // Again, into another directory, with an empty PATH: the same bytes.
    let second = work.dir.0.join("p2");
    let empty = Dir::new("empty-path");
    let again = propose(&empty.0, work.cwd(), &run, S47, &second);
    assert_eq!(again.status.code(), Some(0));
    for name in ["proposal.json", "proposed-spec.json"] {
        assert_eq!(
            fs::read(first.join(name)).unwrap(),
            fs::read(second.join(name)).unwrap(),
            "{name}"
        );
    }
    let mut a = refusal(&again);
    a["out"] = line["out"].clone();
    assert_eq!(a, line);
}

#[test]
fn propose_on_a_passing_or_indeterminate_run_proposes_nothing_and_names_the_rule() {
    let (tb, work, run) = a_run();
    let out_dir = work.dir.0.join("p");
    let out = propose(&tb.0, work.cwd(), &run, "s.json", &out_dir);
    let line = refusal(&out);
    assert_eq!(out.status.code(), Some(1), "{line}");
    assert_eq!(
        (&line["ok"], &line["outcome"]),
        (&json!(false), &json!("no_proposal"))
    );
    assert_eq!(names(&out_dir), ["proposal.json"]);
    let p = read_json(&out_dir.join("proposal.json"));
    assert_eq!(p["changes"], json!([]));
    assert!(p["reason"].as_str().unwrap().contains("N1"), "{p}");

    // An indeterminate run, through the chaos writer (§3.4).
    let (_d, forged) = reseal(
        &run,
        |_| {},
        |r| {
            let last = r.len() - 1;
            r[last] = Record::Verdict {
                pass: false,
                findings: vec![("renode_error_log".into(), "error".into(), 1)],
            };
        },
    );
    let out_dir = work.dir.0.join("q");
    let out = propose(&tb.0, work.cwd(), &forged, "s.json", &out_dir);
    assert_eq!(out.status.code(), Some(1));
    let p = read_json(&out_dir.join("proposal.json"));
    assert_eq!(
        (&p["outcome"], &p["attribution"]["rule"]),
        (&json!("no_proposal"), &json!("I1"))
    );
    assert!(p["reason"].as_str().unwrap().contains("INV-05"), "{p}");
}

#[test]
fn propose_on_a_software_run_writes_a_generator_report_and_no_specification() {
    let (tb, work, run) = a_run();
    let (_d, forged) = reseal(
        &run,
        |_| {},
        |r| {
            for x in r.iter_mut() {
                if let Record::BootObserved { boot_word, .. } = x {
                    boot_word.observed = Some(0);
                }
                // Without the boot word, the judge never judges an echo
                // (`AET-WO-4300b`), and replay holds it to that.
                if let Record::SerialWitness { echo, .. } = x {
                    *echo = "not_judged".into();
                }
            }
            let last = r.len() - 1;
            r[last] = Record::Verdict {
                pass: false,
                findings: vec![("boot_word_missing".into(), "error".into(), 1)],
            };
        },
    );
    let out_dir = work.dir.0.join("g");
    let out = propose(&tb.0, work.cwd(), &forged, "s.json", &out_dir);
    let line = refusal(&out);
    assert_eq!(out.status.code(), Some(6), "{line}");
    assert_eq!(line["outcome"], "generator_report");
    assert_eq!(names(&out_dir), ["generator-report.json", "proposal.json"]);
    let g = read_json(&out_dir.join("generator-report.json"));
    assert_eq!(g["rule"], "S2");
    assert_eq!(g["generators"], json!(["firmware"]));
    assert_eq!(g["expectations"][0]["what"], "boot_word");
    assert_eq!(g["expectations"][0]["observed"], "0x00000000");
    let p = read_json(&out_dir.join("proposal.json"));
    assert_eq!(
        (&p["changes"], &p["proposed_specification_sha256"]),
        (&json!([]), &Value::Null)
    );
}

#[test]
fn propose_refuses_a_scenario_or_base_that_is_not_the_runs_and_writes_nothing() {
    let (tb, work, run) = a_47k_run();
    let refused = |scenario: &str, kind: &str, label: &str| {
        let out_dir = work.dir.0.join(label);
        expect_refusal(
            &propose(&tb.0, work.cwd(), &run, scenario, &out_dir),
            3,
            kind,
        );
        assert!(!out_dir.exists(), "{label} wrote {}", out_dir.display());
    };
    // Another scenario: same overrides, another name, so other bytes.
    let findings = ["analog_rise_exceeds_ceiling", "i2c_timeout"];
    let other = scenario("other", "fail", &findings, json_of(PULL_UP_47K));
    work.dir.write("other.json", other.as_bytes());
    refused("other.json", "ScenarioMismatch", "a");
    // The run's scenario, with its base edited after the run.
    let base = work.dir.0.join("spec.json");
    let mut edited = spec_bytes();
    edited.push(b'\n');
    fs::write(&base, &edited).unwrap();
    refused(S47, "BaseChanged", "b");
    fs::write(&base, spec_bytes()).unwrap();
    // A base outside the current directory, as campaign refuses it.
    let away = Dir::new("away");
    away.write(S47, &fs::read(work.dir.0.join(S47)).unwrap());
    let out_dir = away.0.join("c");
    expect_refusal(
        &propose(
            &tb.0,
            &root(),
            &run,
            away.0.join(S47).to_str().unwrap(),
            &out_dir,
        ),
        3,
        "BaseOutsideRoot",
    );
    // The same two files copied elsewhere are the same run's.
    away.write("spec.json", &spec_bytes());
    let out = propose(&tb.0, &away.0, &run, S47, &out_dir);
    assert_eq!(out.status.code(), Some(0), "{:?}", lines(&out));
}

#[test]
fn propose_refuses_a_run_replay_refuses_or_a_topology_the_run_did_not_have() {
    let (tb, work, run) = a_47k_run();
    // A one-byte change: replay's refusal, byte for byte.
    let flipped = Dir::new("flip");
    let to = flipped.0.join(run.file_name().unwrap());
    fs::create_dir_all(&to).unwrap();
    for name in ["trace.cbor", "manifest.cbor"] {
        fs::copy(run.join(name), to.join(name)).unwrap();
    }
    let mut trace = fs::read(to.join("trace.cbor")).unwrap();
    let at = find(&trace, &INSTRUCTION_COUNT_CBOR) + 4;
    trace[at] ^= 1;
    fs::write(to.join("trace.cbor"), &trace).unwrap();
    let out = propose(&tb.0, work.cwd(), &to, S47, &work.dir.0.join("x"));
    assert_eq!(out.stdout, replay(&tb.0, &to).stdout);
    expect_refusal(&out, 3, "HashMismatch");
    // Kind 15 and its rises re-sealed with a tighter SCL ceiling: a run replay
    // accepts, whose join is not the one its topology gives.
    let (_d, forged) = reseal(
        &run,
        |_| {},
        |r| {
            for x in r.iter_mut() {
                match x {
                    Record::I2cBusSolved { lines, .. } => lines[0].ceiling_ps = 250_000,
                    Record::RiseComputed {
                        net, ceiling_ps, ..
                    } if net == "I2C_SCL" => *ceiling_ps = 250_000,
                    _ => {}
                }
            }
        },
    );
    assert_eq!(refusal(&replay(&tb.0, &forged))["ok"], true);
    let out_dir = work.dir.0.join("y");
    expect_refusal(
        &propose(&tb.0, work.cwd(), &forged, S47, &out_dir),
        3,
        "TopologyChanged",
    );
    assert!(!out_dir.exists());
}

#[test]
fn propose_writes_only_into_an_empty_or_absent_directory_never_through_a_symlink() {
    let (tb, work, run) = a_47k_run();
    let full = work.dir.0.join("full");
    fs::create_dir_all(&full).unwrap();
    fs::write(full.join("keep.txt"), b"x").unwrap();
    expect_refusal(
        &propose(&tb.0, work.cwd(), &run, S47, &full),
        3,
        "UnwritableOutput",
    );
    assert_eq!(names(&full), ["keep.txt"]);
    let file = work.dir.write("a-file", b"x");
    expect_refusal(
        &propose(&tb.0, work.cwd(), &run, S47, &file),
        3,
        "UnwritableOutput",
    );
    let target = work.dir.0.join("target-dir");
    fs::create_dir_all(&target).unwrap();
    let link = work.dir.0.join("link");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    expect_refusal(
        &propose(&tb.0, work.cwd(), &run, S47, &link),
        3,
        "UnwritableOutput",
    );
    assert!(names(&target).is_empty());
    // An empty directory is written into.
    let empty = work.dir.0.join("empty");
    fs::create_dir_all(&empty).unwrap();
    let out = propose(&tb.0, work.cwd(), &run, S47, &empty);
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn a_generator_report_names_each_generator_once_in_order() {
    // On the measured healthy bus: the I2C clock gate and SCL's alternate
    // function left wrong (the board crate's), and the register the firmware
    // wrote to the device wrong (the firmware's: `AET-WO-2204`, the device's
    // own log shows a write of 0xd1 where the part table reads 0xd0).
    let (tb, work, run) = a_run();
    let (_d, forged) = reseal(
        &run,
        |_| {},
        |r| {
            for x in r.iter_mut() {
                match x {
                    Record::RegisterObserved { name, reading } if name == "RCC.APB1LENR" => {
                        reading.observed = Some(0)
                    }
                    Record::RegisterObserved { name, reading } if name == "GPIOB.AFRL" => {
                        reading.observed = Some(0x4500_0000)
                    }
                    // The record's value word stays read beside its timeout
                    // status, as the judge archives it (`AET-WO-2309`).
                    Record::I2cCheck { status, .. } => {
                        *status = Some("timeout_txis".into());
                    }
                    Record::I2cWitness { observed, .. } => {
                        *observed = Some(vec!["[NOISY] i2c1.u2: Write D1".to_owned()]);
                    }
                    _ => {}
                }
            }
            let last = r.len() - 1;
            r[last] = Record::Verdict {
                pass: false,
                findings: vec![
                    ("i2c_timeout".into(), "error".into(), 1),
                    ("locked_peripheral_access".into(), "error".into(), 1),
                    ("register_mismatch".into(), "error".into(), 2),
                ],
            };
        },
    );
    let a = refusal(&attribute(&tb.0, &forged));
    assert_eq!(a["rule"], "S1", "{a}");
    let out_dir = work.dir.0.join("g2");
    let out = propose(&tb.0, work.cwd(), &forged, "s.json", &out_dir);
    assert_eq!(out.status.code(), Some(6), "{:?}", lines(&out));
    let g = read_json(&out_dir.join("generator-report.json"));
    assert_eq!(g["generators"], json!(["board_crate", "firmware"]));
    let got: Vec<(&str, &str, &str, &str)> = g["expectations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            (
                e["generator"].as_str().unwrap(),
                e["what"].as_str().unwrap(),
                e["solved"].as_str().unwrap(),
                e["observed"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            ("board_crate", "GPIOB.AFRL", "0x04000000", "0x05000000"),
            ("board_crate", "RCC.APB1LENR", "0x00200000", "0x00000000"),
            ("firmware", "i2c1.u2.Write", "0x000000d0", "0x000000d1"),
        ]
    );
}

/// A bridge stub that measures both lines at 500.1 ns.
const BRIDGE_500NS: &str = r#"#!/bin/sh
printf '%s\n' '{"method":"interpolated","net":"I2C_SCL","ngspice":"44.2","rise_30_70_ns":500.1}' '{"method":"interpolated","net":"I2C_SDA","ngspice":"44.2","rise_30_70_ns":500.1}'
"#;

/// Adversarial B1: a 400 kHz bus whose 120 ns rise ceiling would allow
/// 1 MHz. The floor is judged at the bus's declared speed, 1022 ohms at the
/// 3.3 V domain's 3465 mV maximum, never at the Fast-mode Plus floor of the
/// speed the ceiling allows (384 ohms).
#[test]
fn the_floor_is_judged_at_the_buss_declared_speed_not_its_ceilings() {
    let tb = toolbox(&faulted());
    let work = Work::new();
    let mut spec: Value = serde_json::from_slice(&spec_bytes()).unwrap();
    for c in spec["net_constraints"].as_array_mut().unwrap() {
        c["max_rise_time_nanoseconds"] = json!(120);
    }
    // `AET-WO-4418` I1: at 120 ns and 100 pF the rise ceiling is 1416 ohms, so
    // the base carries 1200 (between the floor and the ceiling); the scenario
    // injects 2200, admitted as injected.
    spec["i2c_buses"][0]["pull_up_ohms"] = json!(1200);
    assert_eq!(spec["i2c_buses"][0]["speed_hz"], 400_000);
    work.dir.write("spec.json", spec.to_string().as_bytes());
    let findings = ["analog_rise_exceeds_ceiling", "i2c_timeout"];
    let text = scenario("fast-ceiling", "fail", &findings, json_of(PULL_UP_2K2));
    work.dir.write("s.json", text.as_bytes());
    let out = work.campaign(&cli(Some(BRIDGE_500NS)), &tb.0, &["s.json"]);
    assert_eq!(out.status.code(), Some(0), "{:?}", lines(&out));
    let run = work.runs().pop().unwrap();
    let solved = run_cli(
        &cli(None),
        &tb.0,
        work.cwd(),
        &[os("solve"), os("--file"), os("spec.json")],
    );
    assert_eq!(refusal(&solved)["i2c_ceilings"]["SENSORS"], 1_000_000);
    let out_dir = work.dir.0.join("p");
    let out = propose(&tb.0, work.cwd(), &run, "s.json", &out_dir);
    assert_eq!(out.status.code(), Some(1), "{:?}", lines(&out));
    let p = read_json(&out_dir.join("proposal.json"));
    // 2,200 × 96,000 / 500,100 = 422 ohms: below the 1022 ohm floor.
    let s = &p["sizing"][0];
    assert_eq!(
        (&p["outcome"], &s["rp_min_ohms"], &s["r_target_ohms"]),
        (&json!("no_proposal"), &json!(1022), &json!(422))
    );
    // The floor proposals are held to is the gate's: `solve` takes a pull-up
    // at `rp_min_ohms` on this bus and refuses one ohm less.
    for (ohms, code) in [(1022, 0), (1021, 2)] {
        spec["i2c_buses"][0]["pull_up_ohms"] = json!(ohms);
        work.dir.write("edge.json", spec.to_string().as_bytes());
        let out = run_cli(
            &cli(None),
            &tb.0,
            work.cwd(),
            &[os("solve"), os("--file"), os("edge.json")],
        );
        assert_eq!(out.status.code(), Some(code), "{ohms}: {:?}", lines(&out));
        if code == 2 {
            assert_eq!(refusal(&out)["error"]["kind"], "PullUpBelowSinkFloor");
        }
    }
}

/// Adversarial B3: an `--out` inside the run directory is refused, and the
/// run still replays.
#[test]
fn propose_never_writes_into_the_run_it_reads() {
    let (tb, work, run) = a_47k_run();
    for inside in [run.join("proposal"), run.join("a/b"), run.clone()] {
        expect_refusal(
            &propose(&tb.0, work.cwd(), &run, S47, &inside),
            3,
            "UnwritableOutput",
        );
    }
    // Through a symlink that resolves into the run, too.
    let link = work.dir.0.join("into-run");
    std::os::unix::fs::symlink(&run, &link).unwrap();
    expect_refusal(
        &propose(&tb.0, work.cwd(), &run, S47, &link.join("p")),
        3,
        "UnwritableOutput",
    );
    // A path with no existing ancestor to judge it by is not shown outside.
    expect_refusal(
        &propose(&tb.0, work.cwd(), &run, S47, Path::new("absent/..")),
        3,
        "UnwritableOutput",
    );
    assert_eq!(names(&run), ["manifest.cbor", "trace.cbor"]);
    assert_eq!(refusal(&replay(&tb.0, &run))["ok"], true);
    // A new directory beside the run, in the same archive, is outside it.
    let beside = run.parent().unwrap().join("proposals-beside");
    assert_eq!(
        propose(&tb.0, work.cwd(), &run, S47, &beside).status.code(),
        Some(0)
    );
}

// 2300 F14: `FirmwareChanged` was untested because nothing inside the sandbox can
// change the file. The test process can: it is outside the sandbox. The boot reads
// the firmware before its analog pass, so the window is between one scenario's
// boot and the next, and a bridge stub that sleeps holds the campaign there.

const BRIDGE_SLOW: &str = r#"#!/bin/sh
/bin/sleep 3
if /bin/grep -q 'line 47000' "$1"; then rise=3982.3; else rise=186.4; fi
printf '%s\n' '{"method":"interpolated","net":"I2C_SCL","ngspice":"44.2","rise_30_70_ns":'$rise'}' '{"method":"interpolated","net":"I2C_SDA","ngspice":"44.2","rise_30_70_ns":'$rise'}'
"#;

#[test]
fn a_firmware_changed_while_the_campaign_runs_is_refused() {
    let tb = toolbox(&good());
    let work = Work::new();
    let archive = Dir::new("archive");
    let child = Command::new(cli(Some(BRIDGE_SLOW)))
        .args([
            os("campaign"),
            os("--scenarios"),
            os("scenarios/sentinel-01/pullup-2k2.json"),
            os("scenarios/sentinel-01/pullup-47k.json"),
            os("--firmware"),
            work.firmware.as_os_str(),
            os("--archive"),
            archive.0.join("a").as_os_str(),
        ])
        .current_dir(root())
        .env_clear()
        .env("HOME", std::env::var_os("HOME").unwrap_or_default())
        .env("PATH", &tb.0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Once the first scenario's bridge is asleep, its boot has read the
    // firmware; the second scenario boots the changed file. A fixed delay
    // raced the boot on a slow runner (PR #89's first `gates` run).
    wait_for_the_slow_bridge(child.id());
    // Other bytes, the same self-loop: the boot's reads are the same
    // (`AET-WO-2204` reads each self-loop back), only the firmware changed.
    let mut changed = [1u8; 64];
    changed[0x10..0x14].copy_from_slice(&[0x10, 0xBF, 0xFD, 0xE7]);
    fs::write(&work.firmware, elf_at(0x0800_0000, &changed, 40)).unwrap();
    let out = child.wait_with_output().unwrap();
    let all = lines(&out);
    assert_eq!(out.status.code(), Some(3), "{all:?}");
    assert_eq!(all.len(), 2, "{all:?}");
    assert_eq!(all[0]["scenario"], "pullup-2k2");
    let v = &all[1];
    assert_eq!(v["error"]["kind"], "FirmwareChanged", "{v}");
    assert_eq!(v["error"]["id"], "pullup-47k", "{v}");
    assert!(
        v["error"]["message"]
            .as_str()
            .unwrap()
            .contains("changed while the campaign ran"),
        "{v}"
    );
}

/// Waits until `BRIDGE_SLOW`'s `/bin/sleep 3` runs below `pid`. The sandbox
/// refuses `unshare`, so the campaign's processes are visible in `/proc`.
fn wait_for_the_slow_bridge(pid: u32) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    loop {
        for entry in fs::read_dir("/proc").unwrap().flatten() {
            let Ok(p) = entry.file_name().to_string_lossy().parse::<u32>() else {
                continue;
            };
            let Ok(cmdline) = fs::read(format!("/proc/{p}/cmdline")) else {
                continue;
            };
            if cmdline == b"/bin/sleep\x003\x00" && descends_from(p, pid) {
                return;
            }
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the first scenario's bridge never started"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

fn descends_from(mut p: u32, ancestor: u32) -> bool {
    // `/proc/<pid>/stat` is `pid (comm) state ppid …`, and `comm` may hold
    // spaces or parentheses, so the fields are read after the last `)`.
    let parent = |p: u32| -> Option<u32> {
        let stat = fs::read_to_string(format!("/proc/{p}/stat")).ok()?;
        stat.rsplit_once(')')?
            .1
            .split_whitespace()
            .nth(1)?
            .parse()
            .ok()
    };
    while let Some(q) = parent(p) {
        if q == ancestor {
            return true;
        }
        if q <= 1 {
            return false;
        }
        p = q;
    }
    false
}

// ---------------------------------------------------------------- AET-WO-2301

/// A bridge stub for a droop run: `--rail` answers the `droop-bor3` crossings
/// measured in the pinned image, `--renode` runs the given Renode as its
/// child, and anything else is the 2.2 kOhm line pass.
const DROOP_BRIDGE: &str = r#"#!/bin/sh
if [ "$1" = --rail ]; then
  printf '%s\n' \
    '{"at_ps":1012422222,"falling":true,"level":"VBOR3_rising","method":"interpolated","microvolts":2700000,"ngspice":"44.2"}' \
    '{"at_ps":1014422222,"falling":true,"level":"VBOR3_falling","method":"interpolated","microvolts":2610000,"ngspice":"44.2"}' \
    '{"at_ps":1225977778,"falling":false,"level":"VBOR3_falling","method":"interpolated","microvolts":2610000,"ngspice":"44.2"}' \
    '{"at_ps":1227977778,"falling":false,"level":"VBOR3_rising","method":"interpolated","microvolts":2700000,"ngspice":"44.2"}' \
    '{"accepted_points":100027,"minimum_microvolts":2350000,"rail":"solved"}'
  exit 0
fi
if [ "$1" = --renode ]; then shift; exec "$@"; fi
printf '%s\n' '{"method":"interpolated","net":"I2C_SCL","ngspice":"44.2","rise_30_70_ns":186.4}' '{"method":"interpolated","net":"I2C_SDA","ngspice":"44.2","rise_30_70_ns":186.4}'
"#;

/// What USART1's backend holds after a droop boot that recovered: the
/// pattern from the first boot and again from the one after the release,
/// then the frame, injected after the release (`AET-WO-4300b`; measured).
fn droop_capture_of(firmware: &[u8]) -> Vec<u8> {
    let mut c = aethelgard_twin::serial::pattern("CONSOLE");
    c.extend(capture_of(firmware));
    c
}

/// When U2's witness lines appear in a droop boot's log: since the release
/// and before the probe (a firmware that recovered in the bound), only after
/// the probe (one that talked to the bus late), or never.
#[derive(Clone, Copy)]
enum Witness {
    BeforeProbe,
    AfterProbe,
    Never,
}

/// A `renode` stub for a droop boot: it refuses (exit 98) anything but
/// `--config <file> --disable-gui --console --plain -e <one line>`. The
/// undisturbed boot (`AET-WO-2305` §1.2: no reset, the hooks before one
/// `RunFor` of the whole boot) prints a boot whose boot word lands at
/// instruction 2575, 25,750 ns, so the bound is 125,750 ns. The droop's
/// boot is refused (exit 99) without the rendered reset, its release marker
/// and its probe at the release, the nudge and that bound, and prints the
/// release, U2's witness where `witness` says, the probe `probe`, then a
/// boot that ran 9,877,201 instructions after the release.
fn droop_toolbox(probe: [&str; 3], witness: Witness) -> Dir {
    droop_toolbox_then(probe, witness, "")
}

/// As [`droop_toolbox`], running `then` after its output.
fn droop_toolbox_then(probe: [&str; 3], witness: Witness, then: &str) -> Dir {
    let tb = Dir::new("tb-droop");
    let mut reads = boot_reads(GOOD_RECORD);
    reads[1] = "0x000000000096B6D1".to_owned();
    let (before, after) = match witness {
        Witness::BeforeProbe => (GOOD_WITNESS, ""),
        Witness::AfterProbe => ("", GOOD_WITNESS),
        Witness::Never => ("", ""),
    };
    let mut out = format!(
        "AETHELGARD-RELEASE-0\n{before}AETHELGARD-PROBE-BEGIN-0\n{}\nAETHELGARD-PROBE-END-0\n",
        probe.join("\n")
    );
    // The hooks are added at the release, and their lines are this boot's,
    // counted from its start (`AET-WO-2302`).
    out.push_str(
        &transcript(
            &format!("{after}{GOOD_SPI_WITNESS}"),
            &reads.iter().map(String::as_str).collect::<Vec<_>>(),
            CPU_LISTING,
        )
        .replacen(&injection(0), &injection(1_227_990), 1),
    );
    let out = tb.write("renode.out", out.as_bytes());
    let undisturbed = tb.write(
        "undisturbed.out",
        transcript(
            &format!("{GOOD_WITNESS}{GOOD_SPI_WITNESS}"),
            &boot_reads(GOOD_RECORD)
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            CPU_LISTING,
        )
        .as_bytes(),
    );
    let capture = capture_lines(&tb.write("capture.bin", &droop_capture_of(&elf())));
    let body = format!(
        r#"#!/bin/sh
[ "$1" = --config ] || exit 97
if [ "$3" = --version ]; then printf 'Renode v1.17.0\n  build: {build}\n'; exit 0; fi
[ $# = 7 ] || exit 98
case "$7" in
  *"machine Reset"*) ;;
  *"{HOOK}"*"emulation RunFor \"0.1000000005\"; echo \"AETHELGARD-BOOT-BEGIN\""*) /bin/cat '{undisturbed}'; exit 0;;
  *) exit 99;;
esac
case "$7" in
  *"emulation RunFor \"0.0010144305\"; machine Reset; "*"cpu IsHalted true; "*"emulation RunFor \"0.0002135505\"; {HOOK}; cpu IsHalted false; echo \"AETHELGARD-RELEASE-0\"; emulation RunFor \"0.0000000105\"; emulation RunFor \"0.0001257505\"; echo \"AETHELGARD-PROBE-BEGIN-0\""*) ;;
  *) exit 99;;
esac
{capture}/bin/cat '{out}'
{then}
"#,
        out = out.display(),
        undisturbed = undisturbed.display(),
        build = BUILD,
    );
    let stub = tb.0.join("renode");
    common::stub::write_executable(&stub, body.as_bytes());
    tb
}

/// `AET-WO-2301` §2.1, §2.4: a droop scenario runs the whole path (the rail,
/// the schedule, the bridge owning Renode) and Renode is handed one `-e`
/// command line, so its monitor history is one line whatever the schedule.
#[test]
fn a_droop_scenario_renders_its_reset_through_the_bridge_in_one_command_line() {
    let tb = droop_toolbox(
        ["0x2100B007", "0x22020000", "0x00000060"],
        Witness::BeforeProbe,
    );
    let work = Work::new();
    let archive = Dir::new("archive");
    let out = campaign(
        &cli(Some(DROOP_BRIDGE)),
        &tb.0,
        &work.dir.0,
        &[STUB_DROOP],
        &work.firmware,
        &archive.0.join("a"),
    );
    let all = lines(&out);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{all:?} {:?}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(all[0]["scenario"], "droop-bor3");
    assert_eq!(all[0]["matched"], true, "{all:?}");
    // `AET-WO-2306`'s count, with U3's unmodelled read on the board
    // (`AET-WO-4241` §1.3): the one release is judged by U2's witness, and
    // U3's `identity_not_witnessable` adds nothing to it.
    assert_eq!(
        all[0]["observation_witness"],
        json!({"judged": 1}),
        "{all:?}"
    );
    // The stub exits 98 unless handed exactly `--disable-gui --console
    // --plain -e <one line>`: Renode's history is that one line.
    let run = PathBuf::from(all[0]["run"].as_str().unwrap());
    let r = replay(&tb.0, &run);
    assert_eq!(
        r.status.code(),
        Some(0),
        "{:?}",
        String::from_utf8_lossy(&r.stdout)
    );
}

/// A firmware that has not rewritten its boot word at the recovery bound
/// fails the run (`brownout_unrecovered`), and replay agrees with the verdict.
#[test]
fn a_firmware_that_does_not_recover_in_the_bound_fails_and_replays() {
    let tb = droop_toolbox(
        ["0x00000000", "0xFFFFFFFF", "0xFFFFFFFF"],
        Witness::AfterProbe,
    );
    let work = Work::new();
    let archive = Dir::new("archive");
    let out = campaign(
        &cli(Some(DROOP_BRIDGE)),
        &tb.0,
        &work.dir.0,
        &[STUB_DROOP],
        &work.firmware,
        &archive.0.join("a"),
    );
    let all = lines(&out);
    assert_eq!(out.status.code(), Some(1), "{all:?}");
    assert_eq!(all[0]["verdict"], "fail");
    assert_eq!(all[0]["matched"], false);
    assert_eq!(all[0]["findings"], json!(["brownout_unrecovered"]));
    let run = PathBuf::from(all[0]["run"].as_str().unwrap());
    let r = lines(&replay(&tb.0, &run));
    assert_eq!(r[0]["verdict"], "fail", "{r:?}");
    assert_eq!(r[0]["matched"], false);
    // No rule attributes a brownout: it is never blamed on either half.
    let a = run_cli(
        &cli(None),
        &tb.0,
        &root(),
        &[os("attribute"), os("--archive"), run.as_os_str()],
    );
    let v = lines(&a);
    assert_eq!(a.status.code(), Some(1), "{v:?}");
    assert_eq!(v[0]["domain"], "indeterminate", "{v:?}");
    assert_eq!(
        v[0]["unexplained"],
        json!(["brownout_unrecovered"]),
        "{v:?}"
    );
}

/// `AET-WO-2200` F15: a bridge built from other sources, or one that does not
/// name itself first, is refused before any of its answer is read (exit 4).
#[test]
fn a_stale_or_impostor_bridge_is_refused() {
    let tb = toolbox(&good());
    let work = Work::new();
    for (i, first) in [
        r#"{"bridge":"aethelgard-bridge","source_sha256":"0000000000000000000000000000000000000000000000000000000000000000","version":"0.1.0"}"#,
        r#"{"method":"interpolated","net":"I2C_SCL","ngspice":"44.2","rise_30_70_ns":186.4}"#,
    ]
    .into_iter()
    .enumerate()
    {
        // Hard-linked beside its stub bridge, as `cli()` does, in the target
        // directory so the link stays on one filesystem (`AET-WO-1910` F7);
        // a copy only where the link fails.
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "aet-1910-impostor-{}-{i}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let me = dir.join("aethelgard");
        if fs::hard_link(env!("CARGO_BIN_EXE_aethelgard"), &me).is_err() {
            common::stub::write_executable(&me, fs::read(env!("CARGO_BIN_EXE_aethelgard")).unwrap());
        }
        let stub = dir.join("aethelgard-bridge");
        common::stub::write_executable(
            &stub,
            format!(
                "#!/bin/sh\necho '{first}'\n{}",
                BRIDGE_BY_PULL_UP.split_once('\n').unwrap().1
            )
            .as_bytes(),
        );
        let archive = Dir::new("archive");
        let out = campaign(
            &me,
            &tb.0,
            &root(),
            &["scenarios/sentinel-01/pullup-2k2.json"],
            &work.firmware,
            &archive.0.join("a"),
        );
        let v = expect_refusal(&out, 4, "BridgeMismatch");
        assert_eq!(v["error"]["id"], "aethelgard-bridge");
    }
}

/// `AET-WO-2301` adversarial F1: a firmware that writes its boot word and an
/// OK record before it has talked to the bus has not recovered. The probe
/// reads the device's own log since the release, which only a transfer
/// writes (`AET-WO-2204`); the transfer comes after the probe.
#[test]
fn a_record_that_claims_ok_without_the_device_logging_a_transfer_is_unrecovered() {
    // Late: the transfer comes after the probe; the final boot is witnessed.
    // Never: no transfer at all; the final boot is unwitnessed too.
    for (witness, findings) in [
        (Witness::AfterProbe, json!(["brownout_unrecovered"])),
        (
            Witness::Never,
            json!(["brownout_unrecovered", "i2c_transaction_unwitnessed"]),
        ),
    ] {
        let tb = droop_toolbox(["0x2100B007", "0x22020000", "0x00000060"], witness);
        let work = Work::new();
        let archive = Dir::new("archive");
        let out = campaign(
            &cli(Some(DROOP_BRIDGE)),
            &tb.0,
            &work.dir.0,
            &[STUB_DROOP],
            &work.firmware,
            &archive.0.join("a"),
        );
        let all = lines(&out);
        assert_eq!(out.status.code(), Some(1), "{all:?}");
        assert_eq!(all[0]["findings"], findings);
        let run = PathBuf::from(all[0]["run"].as_str().unwrap());
        assert_eq!(lines(&replay(&tb.0, &run))[0]["verdict"], "fail");
    }
}

/// `AET-WO-2301` D3 and the runner's droop rules: a droop off the MCU's
/// supply, or one whose rail floor lies in a threshold's band at the
/// specification's BOR level, is refused (exit 2) before any run starts or
/// anything is archived. Since `AET-WO-2310` a droop states no BOR level (the
/// specification's is the level), and one older than scenario 6 is refused
/// by what changed.
#[test]
fn a_droop_the_runner_cannot_render_is_refused_before_any_run() {
    let tb = toolbox(&good());
    let droop = |domain: &str, floor: u64| {
        json!({
            "domain": domain, "floor_millivolts": floor, "from_boot_word_ns": 974_250,
            "fall_ns": 20000, "hold_ns": 200000, "rise_ns": 20000,
            "source_milliohms": {"value": 500, "source": {"stimulus": "a test sag"}}, "load_milliamps": {"value": 100, "source": {"stimulus": "a test sag"}}
        })
    };
    let mut stated = droop("VDD_3V3", 2400);
    stated["bor_level"] = 3.into();
    let mut old = droop("VDD_3V3", 2400);
    old["start_ns"] = old["from_boot_word_ns"].take();
    old.as_object_mut().unwrap().remove("from_boot_word_ns");
    old["bor_level"] = 3.into();
    for (version, d, kind) in [
        (7, droop("VDD_OTHER", 2400), "DroopNotMcuSupply"),
        (7, droop("VDD_3V3", 2660), "DroopRefused"),
        (7, stated, "SchemaViolation"),
        (2, old, "PlantedEventNeedsVersion6"),
    ] {
        let work = Work::new();
        let doc = json!({
            "schema_version": version,
            "name": "d",
            "base": "spec.json",
            "expect": "pass",
            "expect_findings": [],
            "overrides": [{"droop": d}],
        });
        work.dir.write("d.json", doc.to_string().as_bytes());
        let out = campaign(
            &cli(Some(DROOP_BRIDGE)),
            &tb.0,
            &work.dir.0,
            &["d.json"],
            &work.firmware,
            &work.archive,
        );
        expect_refusal(&out, 2, kind);
        assert!(!work.archive.exists(), "{kind}: an archive was made");
    }
}

/// A droop boot the reaper kills at its memory cap is a verdict, not an
/// error: the cap's finding, and the release's probe never read counted as
/// unrecovered; replay agrees (the plant: `common::HOLD_PAST_CAP`).
#[test]
fn a_droop_boot_killed_at_a_bound_is_a_verdict_and_replays() {
    let hog = common::HOLD_PAST_CAP;
    let tb = droop_toolbox_then(
        ["0x2100B007", "0x22020000", "0x00000060"],
        Witness::BeforeProbe,
        hog,
    );
    // The stub prints its transcript, then hogs: the reaper's kill discards it.
    let work = Work::new();
    let archive = Dir::new("archive");
    let out = campaign(
        &cli(Some(DROOP_BRIDGE)),
        &tb.0,
        &work.dir.0,
        &[STUB_DROOP],
        &work.firmware,
        &archive.0.join("a"),
    );
    let all = lines(&out);
    assert_eq!(out.status.code(), Some(1), "{all:?}");
    assert_eq!(
        all[0]["findings"],
        json!(["brownout_unrecovered", "memory_cap_exceeded"])
    );
    let run = PathBuf::from(all[0]["run"].as_str().unwrap());
    let r = lines(&replay(&tb.0, &run));
    assert_eq!(r[0]["verdict"], "fail", "{r:?}");
}

/// `AET-WO-1102` merged under `AET-WO-2301`: every identifier the two reference
/// droop scenarios carry passes `check_identifier`: the scenario's name (which
/// `read_scenario` checks), the droop's domain, and each `expect_counts` kind.
#[test]
fn the_droop_scenarios_carry_only_identifiers_the_base_set_admits() {
    use aethelgard_ir::{IdentifierKind, check_identifier};
    for file in ["droop-tolerated.json", "droop-bor3.json"] {
        let v: Value = serde_json::from_slice(
            &fs::read(root().join("scenarios/sentinel-01").join(file)).unwrap(),
        )
        .unwrap();
        let mut ids = vec![
            v["name"].as_str().unwrap().to_owned(),
            v["overrides"][0]["droop"]["domain"]
                .as_str()
                .unwrap()
                .to_owned(),
        ];
        ids.extend(v["expect_counts"].as_object().unwrap().keys().cloned());
        assert_eq!(ids.len(), 5, "{file}");
        for id in ids {
            assert_eq!(
                check_identifier(IdentifierKind::Plain, &id),
                Ok(()),
                "{file}: {id}"
            );
        }
    }
}

/// `AET-WO-2304b` §1.3 (a0): the refusal `AET-WO-4300d` A6 put on a tree
/// board is lifted. A tree board's baseline passes every check before a run
/// and reaches the boot's analog pass, which here has no bridge
/// (`BridgeUnavailable`): nothing refused it as a scenario. The boot itself
/// passes in tier 2 (`battery_sag_tier2`).
#[test]
fn a_scenario_on_a_power_tree_passes_every_check_before_its_run() {
    let tb = toolbox(&good());
    for spec in [common::power::power_tree(), s03()] {
        let work = Work::new();
        work.dir.write("power.json", spec.to_string().as_bytes());
        let doc = json!({
            "schema_version": 2, "name": "p", "base": "power.json", "expect": "pass",
            "expect_findings": [], "overrides": [],
        });
        work.dir.write("p.json", doc.to_string().as_bytes());
        let out = campaign(
            &cli(None),
            &tb.0,
            &work.dir.0,
            &["p.json"],
            &work.firmware,
            &work.archive,
        );
        expect_refusal(&out, 4, "BridgeUnavailable");
    }
}

/// Sentinel-03, as committed (`AET-WO-2304b` §1.2: a healthy 1 mΩ, each
/// output's `esc` declared `none`).
fn s03() -> Value {
    serde_json::from_slice(&fs::read(root().join("examples/sentinel-03.json")).unwrap()).unwrap()
}

fn sag(r: u64, from_boot_word_ns: i64) -> Value {
    json!({"battery_sag": {"series_milliohms": r, "from_boot_word_ns": from_boot_word_ns}})
}

/// One scenario-6 campaign over `spec` with `overrides`, with `bridge` beside
/// the CLI (or none); its output, and whether an archive was made.
fn sag_campaign(spec: &Value, overrides: Value, bridge: Option<&'static str>) -> (Output, bool) {
    let tb = toolbox(&good());
    let work = Work::new();
    work.dir.write("tree.json", spec.to_string().as_bytes());
    let doc = json!({
        "schema_version": 7, "name": "sag", "base": "tree.json", "expect": "pass",
        "expect_findings": [], "overrides": overrides,
    });
    work.dir.write("sag.json", doc.to_string().as_bytes());
    let out = campaign(
        &cli(bridge),
        &tb.0,
        &work.dir.0,
        &["sag.json"],
        &work.firmware,
        &work.archive,
    );
    // Whether any run was archived: a refusal after a boot places the sag
    // (`AET-WO-2310`) comes after the archive directory is made, with no run.
    let made = fs::read_dir(&work.archive).is_ok_and(|mut d| d.next().is_some());
    (out, made)
}

/// A refusal by `kind`, before any run, whose message holds `says`.
fn sag_refused(spec: &Value, overrides: Value, kind: &str, says: &str) -> Value {
    let (out, made) = sag_campaign(spec, overrides, None);
    let v = expect_refusal(&out, 2, kind);
    let m = v["error"]["message"].as_str().unwrap();
    assert!(m.contains(says), "{m}");
    assert!(!made, "an archive was made");
    v
}

/// §1.6: each clause of a battery sag refuses by name before any run, with
/// its own message; a sag the clauses admit reaches its boot (here, no
/// bridge: the boot's analog pass, `BridgeUnavailable`, exit 4). The edges
/// are measured: U10's regulation floor (7,000 mV, D-B9) admits 818 mΩ and
/// refuses 819 mΩ (823 and 824 at `AET-WO-4411`, moved by `AET-WO-4413`'s
/// radio rail). Its instant is placed from the boot word (`AET-WO-2310`),
/// so before the boot only the offset is judged, and says so; past the span
/// once placed is `battery_sag_tier2`'s, after a real boot.
#[test]
fn a_battery_sag_is_refused_by_name_wherever_the_declared_chain_would_be_wrong() {
    let spec = s03();
    // Sentinel-03's undisturbed boot word, 43,929,480 ns, measured: 10 ms.
    let start = -33_929_480;
    let r = "BatterySagRefused";
    sag_refused(
        &json!(serde_json::from_slice::<Value>(&spec_bytes()).unwrap()),
        json!([sag(500, start)]),
        r,
        "no power tree",
    );
    sag_refused(&spec, json!([sag(1, start)]), r, "not a fault");
    sag_refused(&spec, json!([sag(1_400, start)]), r, "no operating point");
    // The edge was 948/949 mΩ after `AET-WO-4300k` (the supervisor's two
    // 1 mA loads, U12 and R61); it is 823/824 mΩ since `AET-WO-4411`, whose
    // radio module (500 mA on its own rail through U13, 490 mW of loss, its
    // pull-ups and U31's two 1 mA rows) raises the constant power. It is
    // 818/819 mΩ since `AET-WO-4413` (the radio rail at 3,303-3,589 mV, U13's
    // loss re-derived at 3.589 V, 512 mW): 819 mΩ puts the battery at
    // 6,998,528 µV, 1,472 µV under U10's 7 V (measured).
    let v = sag_refused(&spec, json!([sag(819, start)]), r, "below regulation");
    let m = v["error"]["message"].as_str().unwrap();
    assert!(
        m.contains("U10")
            && m.contains("6998528 µV")
            && m.contains("7000000 µV")
            && m.contains("3800000 µV"),
        "{m}"
    );
    sag_refused(&spec, json!([sag(820, start)]), r, "below regulation");
    for offset in [100_000_010, -100_000_010, 99_999_999] {
        sag_refused(
            &spec,
            json!([sag(500, offset)]),
            "SchemaViolation",
            "judged before the boot, from the offset alone",
        );
    }
    let droop = json!({"droop": {"domain": "VDD_3V3", "floor_millivolts": 3000,
        "from_boot_word_ns": -42_929_480, "fall_ns": 20_000, "hold_ns": 600_000, "rise_ns": 20_000,
        "source_milliohms": {"value": 500, "source": {"stimulus": "a test sag"}}, "load_milliamps": {"value": 100, "source": {"stimulus": "a test sag"}}}});
    sag_refused(&spec, json!([sag(500, start), droop]), r, "combined");
    for admitted in [2, 500, 818] {
        let (out, made) = sag_campaign(&spec, json!([sag(admitted, start)]), None);
        expect_refusal(&out, 4, "BridgeUnavailable");
        assert!(!made);
    }
}

/// §1.6, `INV-06`: an undeclared healthy R and an undeclared ESC on one
/// output of four each halt by name, never defaulted.
#[test]
fn an_undeclared_path_or_esc_halts_a_battery_sag_by_name() {
    let mut spec = s03();
    spec["power"]["battery"]["series_milliohms"] = Value::Null;
    sag_refused(
        &spec,
        json!([sag(500, -33_929_480)]),
        "SeriesResistanceUndeclared",
        "null",
    );
    let mut spec = s03();
    spec["motor_outputs"][2]["esc"] = Value::Null;
    let v = sag_refused(
        &spec,
        json!([sag(500, -33_929_480)]),
        "EscUndeclared",
        "MOTOR3",
    );
    assert_eq!(v["error"]["id"], "MOTOR3", "{v}");
}

// `AET-WO-2304b` §1.8's deck answers are judged after the sag's boot since
// `AET-WO-2310` (its instant is placed from that boot's word), and no stub
// here boots a power-tree board: `campaign_tier2`'s
// `a_battery_sag_s_deck_answer_is_judged_after_its_boot` holds them.

/// §1.7: a rail out of band is refused on the MCU's supply, on an unknown
/// domain, on a rail with no consumer a judge observes (the power fixture's
/// `VDD_5V`), and when the scenario does not list exactly its consumers'
/// absences; Sentinel-03's `VDD_5V` with CRSF and MAVLINK open passes every
/// check before its run.
#[test]
fn a_rail_out_of_band_is_refused_by_name_and_rendered_by_exactly_its_consumers() {
    let r = "RailOutOfBandRefused";
    let rail = |d: &str| json!({"rail_out_of_band": d});
    let open = |p: &str| json!({"serial_rx_open": p});
    // A lone rail with no composition is refused when the scenario is read.
    sag_refused(&s03(), json!([rail("VDD_5V")]), r, "or by none");
    sag_refused(
        &s03(),
        json!([rail("VDD_3V3"), open("CRSF")]),
        r,
        "the MCU's supply",
    );
    sag_refused(
        &s03(),
        json!([rail("VDD_9V"), open("CRSF")]),
        r,
        "no domain",
    );
    sag_refused(
        &common::power::power_tree(),
        json!([rail("VDD_5V"), {"spi_device_absent": "U4"}]),
        r,
        "no consumer a judge observes",
    );
    sag_refused(
        &s03(),
        json!([rail("VDD_5V"), open("CRSF")]),
        r,
        "rendered by exactly",
    );
    sag_refused(
        &s03(),
        json!([
            rail("VDD_5V"),
            open("CRSF"),
            open("MAVLINK"),
            open("CONSOLE")
        ]),
        r,
        "rendered by exactly",
    );
    let (out, _) = sag_campaign(
        &s03(),
        json!([rail("VDD_5V"), open("CRSF"), open("MAVLINK")]),
        None,
    );
    expect_refusal(&out, 4, "BridgeUnavailable");
}

/// The adversarial pass (`AET-WO-2304b`): a second rail, whichever comes
/// first, is refused before any run (1); and a rail that feeds a regulator
/// is refused naming it, since its output would fall too (2).
#[test]
fn a_second_rail_or_a_rail_feeding_a_regulator_is_refused_before_any_run() {
    let r = "RailOutOfBandRefused";
    let rail = |d: &str| json!({"rail_out_of_band": d});
    let open = |p: &str| json!({"serial_rx_open": p});
    for o in [
        json!([
            rail("VDD_5V"),
            open("CRSF"),
            open("MAVLINK"),
            rail("VDD_3V3")
        ]),
        json!([
            rail("VDD_3V3"),
            open("CRSF"),
            open("MAVLINK"),
            rail("VDD_5V")
        ]),
    ] {
        sag_refused(&s03(), o, r, "more than one rail out of band");
    }
    // Without its radio module (`AET-WO-4411`, its port, U31 and U32 with it):
    // U11 fed from `VDD_5V` would pass the module's 500 mA to U10,
    // overloaded (`RegulatorOverloaded`, 3249 mA of 3000) before the rail is
    // judged.
    let mut spec = s03();
    spec.as_object_mut().unwrap().remove("radio_modules");
    spec["serial_ports"]
        .as_array_mut()
        .unwrap()
        .retain(|p| p["label"] != "WIFI");
    spec["power"]
        .as_object_mut()
        .unwrap()
        .remove("uart_crossings");
    // and U32, its monitor (`AET-WO-4413`), which would then drive nothing
    spec["power"]
        .as_object_mut()
        .unwrap()
        .remove("rail_monitors");
    spec["power"]["loads"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["reference"] != "U31" && l["reference"] != "U32");
    let u11 = spec["power"]["regulators"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|g| g["reference"] == "U11")
        .unwrap();
    u11["input"] = json!("VDD_5V");
    sag_refused(
        &spec,
        json!([rail("VDD_5V"), open("CRSF"), open("MAVLINK")]),
        r,
        "feeds regulator U11",
    );
}

/// `AET-WO-2302`, ruled (a-i): every board boots `MAX_VIRTUAL_NS`, and a
/// droop whose effects run past the boot is refused by name, with its time,
/// never cut short. Since `AET-WO-2310` its instant is placed from the
/// undisturbed boot word, so the refusal follows that boot (on the stub's,
/// 25,750 ns), and no run is archived; one placed at 3 ms is not refused.
/// The stub boots `sentinel-01-minimal` only, so this is that board's.
#[test]
fn a_droop_past_the_boot_is_refused_with_its_time_once_its_boot_places_it() {
    let tb = toolbox(&good());
    let droop = |at: i64| {
        json!({"droop": {
            "domain": "VDD_3V3", "floor_millivolts": 2400,
            "from_boot_word_ns": at - STUB_BOOT_WORD_NS,
            "fall_ns": 20000, "hold_ns": 200000, "rise_ns": 20000,
            "source_milliohms": {"value": 500, "source": {"stimulus": "a test sag"}}, "load_milliamps": {"value": 100, "source": {"stimulus": "a test sag"}}
        }})
    };
    let work = Work::new();
    let scenario = |file: &str, at: i64| {
        let doc = json!({
            "schema_version": 7,
            "name": "late",
            "base": "spec.json",
            "expect": "pass",
            "expect_findings": [],
            "overrides": [droop(at)],
        });
        work.dir.write(file, doc.to_string().as_bytes());
        campaign(
            &cli(Some(DROOP_BRIDGE)),
            &tb.0,
            &work.dir.0,
            &[file],
            &work.firmware,
            &work.archive,
        )
    };
    let out = scenario("d.json", 99_900_000);
    let v = expect_refusal(&out, 2, "DroopRefused");
    let message = v["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("past the boot's 100000000 ns")
            && message.contains("its instant 99900000 ns, placed from the undisturbed boot word"),
        "{message}"
    );
    assert!(
        fs::read_dir(&work.archive).unwrap().next().is_none(),
        "a run was archived"
    );
    // Past the run, placed: refused by name before its droop is checked.
    let out = scenario("past.json", 100_000_010);
    let v = expect_refusal(&out, 2, "PlantedEventUnplaced");
    let message = v["error"]["message"].as_str().unwrap();
    assert!(message.contains("past the run's 100000000 ns"), "{message}");
    // Before reset: refused by name, never planted at 0.
    let out = scenario("before.json", 0);
    let v = expect_refusal(&out, 2, "PlantedEventUnplaced");
    let message = v["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("-25750 ns from the boot word at 25750 ns, lies at or before reset"),
        "{message}"
    );
    let out = scenario("early.json", 3_000_000);
    assert!(
        !String::from_utf8_lossy(&out.stdout).contains("DroopRefused")
            && !String::from_utf8_lossy(&out.stdout).contains("PlantedEventUnplaced"),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

// ---------------------------------------------------------------- AET-WO-4300b

/// As [`DROOP_BRIDGE`], with the rail's crossings late in the 100 ms
/// window: held from 99.6 ms, released at 99.85 ms. The release's probe at
/// 99.95 ms still fits; the serial injection, one quantum after the
/// release's nudge (99,950,010 ns), and the quantum after it do not.
const LATE_DROOP_BRIDGE: &str = r#"#!/bin/sh
if [ "$1" = --rail ]; then
  printf '%s\n' \
    '{"at_ps":99598000000,"falling":true,"level":"VBOR3_rising","method":"interpolated","microvolts":2700000,"ngspice":"44.2"}' \
    '{"at_ps":99600000000,"falling":true,"level":"VBOR3_falling","method":"interpolated","microvolts":2610000,"ngspice":"44.2"}' \
    '{"at_ps":99848000000,"falling":false,"level":"VBOR3_falling","method":"interpolated","microvolts":2610000,"ngspice":"44.2"}' \
    '{"at_ps":99850000000,"falling":false,"level":"VBOR3_rising","method":"interpolated","microvolts":2700000,"ngspice":"44.2"}' \
    '{"accepted_points":100027,"minimum_microvolts":2350000,"rail":"solved"}'
  exit 0
fi
if [ "$1" = --renode ]; then shift; exec "$@"; fi
printf '%s\n' '{"method":"interpolated","net":"I2C_SCL","ngspice":"44.2","rise_30_70_ns":186.4}' '{"method":"interpolated","net":"I2C_SDA","ngspice":"44.2","rise_30_70_ns":186.4}'
"#;

/// The ruling's amendment 3 (`AET-WO-4300b`): a rendered release so late
/// that the serial frames and the quantum after them pass the board's
/// window is refused by name before the boot runs, never cut short. The
/// stub would exit 99 on any boot; it is never asked for one.
#[test]
fn a_release_too_late_for_the_serial_injection_is_refused_by_name() {
    let tb = droop_toolbox(
        ["0x2100B007", "0x22020000", "0x00000060"],
        Witness::BeforeProbe,
    );
    let work = Work::new();
    let archive = Dir::new("archive");
    let out = campaign(
        &cli(Some(LATE_DROOP_BRIDGE)),
        &tb.0,
        &work.dir.0,
        &[STUB_DROOP],
        &work.firmware,
        &archive.0.join("a"),
    );
    let v = refusal(&out);
    assert_eq!(out.status.code(), Some(3), "{v}");
    assert_eq!(v["error"]["kind"], "SerialInjectionPastWindow", "{v}");
    let message = v["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("go in at 99950010 ns")
            && message.contains("MAX_VIRTUAL_NS of 100000000 ns"),
        "{v}"
    );
}

/// `AET-WO-4300b`: replay holds its own copy of the frame's formula and of
/// the pattern's tail and the frame's length (it never depends on the twin,
/// `RUL-16`); the copies are the judge's.
#[test]
fn replay_s_serial_frame_and_lengths_are_the_twin_s() {
    for (fw, label) in [([0u8; 32], "CONSOLE"), ([0xA5; 32], "rc_sbus-2")] {
        assert_eq!(
            aethelgard_chaos::record::serial_frame(&fw, label),
            aethelgard_twin::serial::frame(&fw, label),
            "{label}"
        );
    }
    assert_eq!(
        aethelgard_chaos::record::SERIAL_FRAME_LEN,
        aethelgard_twin::serial::FRAME_LEN
    );
    assert_eq!(
        aethelgard_chaos::record::SERIAL_TAIL_LEN,
        aethelgard_twin::serial::PATTERN_TAIL.len()
    );
}

/// `AET-WO-4300b`: replay's copy of the silicon check (and of the tags a
/// framing needs) gives `aethelgard_ir::serial::check_silicon`'s figures,
/// row and `holds` (and the twin's `needed_tags`) on every baud, word,
/// parity and stop bits the sweep tries, solved and off by one, both tables.
#[test]
fn replay_s_serial_silicon_check_is_the_judge_s_on_a_sweep() {
    use aethelgard_chaos::record::{Reading, SerialFraming};
    use aethelgard_ir::serial::{Framing, Parity, SerialRole, SolvedSerialPort};
    let clock = aethelgard_ir::SolvedClock::reset();
    let mut tried = 0;
    let mut failing = 0;
    // The header is read once per shape, not once per case.
    let shapes: Vec<(u8, Parity, u8, Vec<String>)> = [
        (8u8, Parity::None, 1u8),
        (8, Parity::Even, 2),
        (7, Parity::None, 1),
        (8, Parity::Odd, 1),
        (6, Parity::Even, 1),
    ]
    .into_iter()
    .map(|(d, p, s)| {
        let framing = Framing {
            baud: 1,
            data_bits: d,
            parity: p,
            stop_bits: s,
            inverted: p == Parity::Even,
        };
        let needed = aethelgard_twin::serial::needed_tags(&framing)
            .unwrap()
            .iter()
            .map(|t| format!("{}.{}", t.register, t.field))
            .collect();
        (d, p, s, needed)
    })
    .collect();
    for peripheral in ["USART1", "UART4"] {
        let kernel = aethelgard_ir::serial::kernel_hz(&clock, peripheral).unwrap();
        for baud in [
            1_200u32, 9_600, 57_600, 100_000, 115_200, 230_400, 420_000, 1_000_000, 4_000_000,
        ] {
            for (data_bits, parity, stop_bits, needed) in &shapes {
                let (data_bits, parity, stop_bits) = (*data_bits, *parity, *stop_bits);
                let Some(solved) = aethelgard_ir::serial::solve_brr(kernel, baud) else {
                    continue;
                };
                for brr in [solved, solved + 1, solved - 1] {
                    let framing = Framing {
                        baud,
                        data_bits,
                        parity,
                        stop_bits,
                        inverted: parity == Parity::Even,
                    };
                    let port = SolvedSerialPort {
                        index: 0,
                        peripheral: peripheral.into(),
                        tx: "TX".into(),
                        rx: "RX".into(),
                        role: SerialRole::Gps,
                        framing: framing.clone(),
                        negotiated: None,
                        peer_deviation_ppm: 0,
                        kernel_hz: kernel,
                        brr,
                        actual_millibaud: aethelgard_ir::serial::actual_millibaud(kernel, brr),
                        error_ppm: aethelgard_ir::serial::error_ppm(kernel, brr, baud),
                    };
                    let f = aethelgard_ir::serial::check_silicon(&clock, &port);
                    let records = vec![
                        Record::Scenario {
                            name: "sweep".into(),
                            sha256: [1; 32],
                            expect_pass: false,
                            // The boot word was read and is not the
                            // firmware's (`AET-WO-3201` B2).
                            expect_findings: if f.holds {
                                vec!["boot_word_missing".into()]
                            } else {
                                vec![
                                    "boot_word_missing".into(),
                                    "serial_framing_static_mismatch".into(),
                                ]
                            },
                            overrides: vec![],
                        },
                        Record::Solved {
                            specification_sha256: [2; 32],
                            topology_sha256: [3; 32],
                        },
                        Record::SerialPortSolved {
                            label: "P".into(),
                            index: 0,
                            peripheral: peripheral.into(),
                            tx: "PA0".into(),
                            tx_af: 8,
                            rx: "PA1".into(),
                            rx_af: 8,
                            role: "gps".into(),
                            framing: SerialFraming {
                                baud,
                                data_bits,
                                parity: parity.name().into(),
                                stop_bits,
                                inverted: framing.inverted,
                            },
                            kernel_hz: port.kernel_hz,
                            brr,
                            actual_millibaud: port.actual_millibaud,
                            error_ppm: port.error_ppm,
                        },
                        Record::BootObserved {
                            image_sha256: [4; 32],
                            boot_word: Reading {
                                address: 0x2000_0000,
                                mask: u32::MAX,
                                expected: 1,
                                observed: Some(0),
                            },
                            instructions_expected: 1,
                            instructions_observed: Some(1),
                            pc: None,
                            executable: vec![(0x0800_0000, 0x0801_0000)],
                            brown_out: aethelgard_chaos::record::Reading {
                                address: 0x2000_0004,
                                mask: 0xC,
                                expected: 0,
                                observed: Some(0),
                            },
                            flash_access: Some(Vec::new()),
                        },
                        Record::SerialFramingCheck {
                            label: "P".into(),
                            kernel_hz: f.kernel_hz,
                            brr: f.brr,
                            actual_millibaud: f.actual_millibaud,
                            error_ppm: f.error_ppm,
                            tolerance: f
                                .tolerance
                                .map(|r| (r.table.into(), r.m_bits, r.tolerance_ppm)),
                            holds: f.holds,
                            tags_needed: needed.clone(),
                            tags: None,
                        },
                        Record::Verdict {
                            pass: false,
                            findings: [("boot_word_missing".into(), "error".into(), 1)]
                                .into_iter()
                                .chain((!f.holds).then(|| {
                                    ("serial_framing_static_mismatch".into(), "error".into(), 1)
                                }))
                                .collect(),
                        },
                    ];
                    let summary = aethelgard_chaos::campaign::check_run(&records);
                    assert!(
                        summary.as_ref().is_ok_and(|s| s.matched),
                        "{peripheral} {baud} {data_bits}{parity:?}{stop_bits} BRR {brr}: {summary:?}"
                    );
                    tried += 1;
                    failing += usize::from(!f.holds);
                }
            }
        }
    }
    // The sweep reaches both outcomes, on both tables.
    assert!(
        tried > 200 && failing > 0 && failing < tried,
        "{tried} {failing}"
    );
}

// ---------------------------------------------------------------- AET-WO-2314

/// A planted undisturbed boot: its name, the stub's output, what the stub
/// runs after it, what the refusal must say, and what it must not.
type Plant<'a> = (&'a str, String, &'a str, Vec<&'a str>, Vec<&'a str>);

/// `AET-WO-2314` (ruled D1): a droop placed from an undisturbed boot that
/// wrote no boot word is refused with that boot's own end, as its verdict
/// names it (`spike/2314`, the six endings planted in the stub): the bound and
/// the memory it reached; the flood (no count, D1 (a)); the word it reads,
/// named when it is a park code; and, when the word reads `BOOT_MAGIC` but
/// no hook saw it written, which no finding names, a sentence of its own.
/// Two endings at once are both named.
#[test]
fn an_undisturbed_boot_with_no_boot_word_names_its_end_in_the_refusal() {
    let magic_hook = "BOOTWORD 2100b007 0 2575";
    let first_read = "AETHELGARD-BOOT-BEGIN\n0x2100B007\n";
    let flood = "[00:00:00.040000000] [WARNING] i2c1: Receive buffer underflow!\n".repeat(160_000);
    let word = |t: String, w: &str, hook: &str| {
        t.replacen(magic_hook, &format!("BOOTWORD {hook} 0 2575"), 1)
            .replacen(first_read, &format!("AETHELGARD-BOOT-BEGIN\n{w}\n"), 1)
    };
    let flooded = || text(&format!("{GOOD_WITNESS}{flood}"), GOOD_RECORD, CPU_LISTING);
    let plants: Vec<Plant> = vec![
        (
            "flood",
            flooded(),
            "",
            vec!["renode_log_flood: Renode's output passed 8 MiB"],
            vec![NO_HOOK, "memory:"],
        ),
        (
            "fault word",
            word(good(), "0xDEADBEEF", "deadbeef"),
            "",
            vec!["boot_word_missing: the boot word at 0x20000000 reads 0xdeadbeef, not 0x2100b007"],
            vec![NO_HOOK, "memory:"],
        ),
        (
            "park code",
            word(good(), "0x2100B0F5", "2100b0f5"),
            "",
            vec!["reads 0x2100b0f5, not 0x2100b007: boot_pll1_not_locked"],
            vec![NO_HOOK],
        ),
        (
            "no write",
            good().replacen(&injection(0), "", 1).replacen(
                first_read,
                "AETHELGARD-BOOT-BEGIN\n0x00000000\n",
                1,
            ),
            "",
            vec!["boot_word_missing: the boot word at 0x20000000 reads 0x00000000"],
            vec![NO_HOOK],
        ),
        (
            "magic, no hook",
            good().replacen(&injection(0), "", 1),
            "",
            vec![NO_HOOK],
            vec!["memory:"],
        ),
        (
            "flood and a fault word",
            word(flooded(), "0xDEADBEEF", "deadbeef"),
            "",
            vec!["renode_log_flood: ", "reads 0xdeadbeef"],
            vec![NO_HOOK],
        ),
    ];
    refused_with_its_end(plants);
}

/// The magic-without-hook sentence, which no planted end but that one says.
const NO_HOOK: &str =
    "its boot word reads 0x2100b007 at the run's end, but its hook saw no write of it";

/// As [`an_undisturbed_boot_with_no_boot_word_names_its_end_in_the_refusal`],
/// for a boot the reaper killed at its memory cap: the bound and the memory
/// it reached (apart, since the hog alone takes seconds).
#[test]
fn an_undisturbed_boot_killed_at_a_bound_names_the_bound_and_its_memory() {
    refused_with_its_end(vec![(
        "memory",
        good(),
        common::HOLD_PAST_CAP,
        vec![
            "memory_cap_exceeded: Renode's resident memory passed the 1024 MiB cap",
            "memory: Renode peaked at ",
            "KiB against the bound's 1048576 KiB",
        ],
        vec![NO_HOOK],
    )]);
}

/// Each plant through the stub droop's campaign: refused by name, its
/// message holding what it must say and none of what it must not.
fn refused_with_its_end(plants: Vec<Plant>) {
    for (name, out, then, says, not) in plants {
        let tb = toolbox_built_then(&out, BUILD, then);
        let work = Work::new();
        let o = campaign(
            &cli(Some(DROOP_BRIDGE)),
            &tb.0,
            &work.dir.0,
            &[STUB_DROOP],
            &work.firmware,
            &work.archive,
        );
        let v = expect_refusal(&o, 2, "PlantedEventUnplaced");
        let m = v["error"]["message"].as_str().unwrap();
        assert!(
            m.contains("the undisturbed boot wrote no boot word to place it from: "),
            "{name}: {m}"
        );
        for s in says {
            assert!(m.contains(s), "{name}: `{s}` not in {m}");
        }
        assert!(!m.ends_with(": "), "{name}: an empty end: {m}");
        for s in &not {
            assert!(!m.contains(s), "{name}: `{s}` in {m}");
        }
    }
}

/// `AET-WO-1918` (2), ruled (b): a Renode that never returns from its run is
/// killed at the 120 s wall-clock hang guard and refused as a `ToolError`, and
/// the campaign writes no run: a wall kill cannot reach an archive, so no
/// replay can accept one (`INV-04`). The one slow test in this file (the
/// guard itself, about 2 min): a campaign has no test's hang guard, by design.
#[test]
fn a_renode_that_never_returns_is_refused_and_archives_nothing() {
    let tb = toolbox_built_then(&good(), BUILD, "/bin/sleep 600");
    let work = Work::new();
    work.dir.write(
        "s.json",
        scenario("case", "pass", &[], json_of(PULL_UP_2K2)).as_bytes(),
    );
    let start = std::time::Instant::now();
    let out = work.campaign(&cli(Some(BRIDGE_BY_PULL_UP)), &tb.0, &["s.json"]);
    let took = start.elapsed();
    let v = expect_refusal(&out, 5, "ToolError");
    let message = v["error"]["message"].as_str().unwrap();
    assert!(message.contains("120 s wall-clock hang guard"), "{v}");
    assert!(work.runs().is_empty(), "{:?}", work.runs());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains("wall_bound_exceeded"), "{stdout}");
    // Killed by the guard, not by the stub's own 600 s: the slack covers a
    // loaded runner's start-up and teardown, as for `boot_tier1`'s bounds.
    assert!(took.as_secs() >= 120 && took.as_secs() < 180, "{took:?}");
}
