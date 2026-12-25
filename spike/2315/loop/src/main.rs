//! AET-WO-2315: the closed flight loop. Renode runs unmodified ArduPilot on Sentinel-03 one quantum at a time; each
//! quantum the IMU and barometer are written from the physics, the twin runs, and the DShot frames it sent are read
//! from the DMA model's transfer lines and applied to the physics at their own instants. No wall clock is in the loop.
//!
//! Usage: loop RUN_DIR QUANTUM_NS END_NS INPUT.json CAPTURE_DIR [s0] [a1=NS] [a2] [model=BIN,SHA256] [check=INPUT.resc] [window=FROM_NS:TO_NS:Q_NS]
//! `window=` runs quantum Q_NS from FROM_NS to TO_NS and QUANTUM_NS elsewhere (F3: 10 µs for the air, within the spend).

use aethelgard_chaos::{Event, Header, TraceWriter, cbor, replay_dir};
use aethelgard_twin::{dshot, mavlink};
use physics::{Body, Mode, Params, Sensors, decimal};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

const SENTINEL: &str = "AET2315-Q";
const WAIT: Duration = Duration::from_secs(600);
const NETS: [&str; 7] = ["imu.ax", "imu.ay", "imu.az", "imu.gx", "imu.gy", "imu.gz", "baro.p"];
/// TIM1's update request on DMAMUX1 (RM0433 Rev 9 Table 124, p. 697; `4412` RESULTS §2).
const TIM1_UP: u32 = 15;
const TIM1: u32 = 0x4001_0000;
const USART1_RDR: u32 = 0x4001_1024;

fn sha(path: &Path) -> [u8; 32] {
    Sha256::digest(fs::read(path).unwrap()).into()
}

/// Split a monitor script on `; ` outside double quotes (hook bodies carry `;` and newlines).
fn split_commands(s: &str) -> Vec<String> {
    let (mut out, mut cur, mut quoted) = (Vec::new(), String::new(), false);
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == '"' {
            quoted = !quoted;
        }
        if !quoted && c == ';' && b.get(i + 1) == Some(&' ') {
            out.push(std::mem::take(&mut cur));
            i += 2;
            continue;
        }
        cur.push(c);
        i += 1;
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// The CLI's own setup (its `-e` script, captured from `/proc`), up to its input timeline, with its scratch paths
/// mapped to the run's copy. Left out, as deviations: the witness hooks and access logs, the devices' NOISY logging,
/// and the motion stimuli (the physics writes them). Kept: the models, the platform, the ELF, the cold writes, VTOR,
/// the reset macro, the DMA models' transfer lines, the panic and fault hooks, the two temperature stimuli.
fn setup(capture: &Path, tool: &Path) -> Vec<String> {
    let argv = fs::read(capture.join("argv.bin")).unwrap();
    let args: Vec<&[u8]> = argv.split(|&b| b == 0).collect();
    let e = args.iter().position(|a| *a == b"-e").expect("no -e");
    let script = String::from_utf8(args[e + 1].to_vec()).unwrap();
    let cwd = fs::read_to_string(capture.join("cwd.txt")).unwrap().trim().to_owned();
    let mut kept = Vec::new();
    for c in split_commands(&script) {
        if c.starts_with("include @") && c.ends_with("input.resc") {
            break;
        }
        let drop = (c.starts_with("logLevel -1") && !c.ends_with("sysbus.dma1") && !c.ends_with("sysbus.dma2"))
            || c.starts_with("sysbus SetHookBeforePeripheralWrite sysbus.spi")
            || c.starts_with("sysbus SetHookBeforePeripheralWrite sysbus.flashController")
            || c.starts_with("sysbus LogPeripheralAccess")
            || c.contains(" Acceleration")
            || c.contains(" AngularRate")
            || c.contains(" Pressure ");
        if !drop {
            kept.push(c.replace(&cwd, &tool.display().to_string()));
        }
    }
    kept
}

struct Renode {
    child: Child,
    stdin: ChildStdin,
    rx: Receiver<String>,
    lines_out: u64,
}

impl Renode {
    fn start(run: &Path, tool: &Path, commands: &[String]) -> Renode {
        let cfg = fs::read_to_string(tool.join("renode.config")).unwrap();
        let cfg: String = cfg
            .lines()
            .map(|l| if l.starts_with("history-path") { "history-path = /dev/null".to_owned() } else { l.to_owned() })
            .collect::<Vec<_>>()
            .join("\n");
        let cfg_path = run.join("renode.config");
        fs::write(&cfg_path, cfg + "\n").unwrap();
        let home = run.join("home");
        fs::create_dir_all(&home).unwrap();
        let mut child = Command::new("renode")
            .arg("--config")
            .arg(&cfg_path)
            .args(["--disable-gui", "--console", "--plain"])
            .env_clear()
            .env("HOME", &home)
            .env("PATH", "/usr/local/bin:/usr/bin:/bin")
            .env("DOTNET_EnableDiagnostics", "0")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("renode");
        let (tx, rx) = channel();
        let o = child.stdout.take().unwrap();
        std::thread::spawn(move || {
            for line in BufReader::new(o).lines() {
                let Ok(line) = line else { break };
                if tx.send(line.trim_matches('\r').to_owned()).is_err() {
                    break;
                }
            }
        });
        let stdin = child.stdin.take().unwrap();
        let mut r = Renode { child, stdin, rx, lines_out: 0 };
        // `true`: the file backend flushes after each line, so a quantum's lines are on disk when its RunFor returns.
        r.exec(&format!("logFile @{} {}", run.join("renode.log").display(), std::env::var("AET_LOG_FLUSH").unwrap_or("true".into())));
        r.exec("logLevel 3 console");
        for c in commands {
            r.exec(c);
        }
        r
    }

    /// One line and the constant sentinel; the replies that are whole hex values.
    fn exec(&mut self, line: &str) -> Vec<u64> {
        let text = format!("{line}; echo \"{SENTINEL}\"\n");
        self.stdin.write_all(text.as_bytes()).unwrap();
        self.stdin.flush().unwrap();
        let mut vals = Vec::new();
        loop {
            match self.rx.recv_timeout(WAIT) {
                Ok(l) if l.trim().ends_with(SENTINEL) => break,
                Ok(l) => {
                    self.lines_out += 1;
                    let l = l.trim();
                    if let Some(h) = l.strip_prefix("0x") {
                        if let Ok(v) = u64::from_str_radix(h, 16) {
                            vals.push(v);
                        }
                    }
                }
                Err(RecvTimeoutError::Timeout) => panic!("renode: no sentinel in {WAIT:?} after `{line}`"),
                Err(RecvTimeoutError::Disconnected) => panic!("renode exited after `{line}`"),
            }
        }
        vals
    }

    /// Resident KiB of Renode's process tree.
    fn tree_rss_kib(&self) -> u64 {
        let root = self.child.id();
        let mut parent: BTreeMap<u32, u32> = BTreeMap::new();
        let mut rss: BTreeMap<u32, u64> = BTreeMap::new();
        for e in fs::read_dir("/proc").unwrap().flatten() {
            let Ok(pid) = e.file_name().to_string_lossy().parse::<u32>() else { continue };
            let Ok(st) = fs::read_to_string(e.path().join("status")) else { continue };
            for l in st.lines() {
                if let Some(v) = l.strip_prefix("PPid:") {
                    parent.insert(pid, v.trim().parse().unwrap_or(0));
                }
                if let Some(v) = l.strip_prefix("VmRSS:") {
                    rss.insert(pid, v.trim().trim_end_matches(" kB").trim().parse().unwrap_or(0));
                }
            }
        }
        let under = |mut p: u32| loop {
            if p == root {
                return true;
            }
            match parent.get(&p) {
                Some(&q) if q != 0 && q != p => p = q,
                _ => return false,
            }
        };
        rss.iter().filter(|(p, _)| under(**p)).map(|(_, k)| k).sum()
    }
}

fn self_rss_kib() -> u64 {
    fs::read_to_string("/proc/self/status")
        .unwrap()
        .lines()
        .find_map(|l| l.strip_prefix("VmRSS:"))
        .map(|v| v.trim().trim_end_matches(" kB").trim().parse().unwrap())
        .unwrap()
}

/// New whole lines of Renode's log file.
struct Tail {
    file: File,
    pos: u64,
    rest: String,
}

impl Tail {
    fn lines(&mut self) -> Vec<String> {
        self.file.seek(SeekFrom::Start(self.pos)).unwrap();
        let mut s = String::new();
        let n = self.file.read_to_string(&mut s).unwrap();
        self.pos += n as u64;
        self.rest.push_str(&s);
        let mut out = Vec::new();
        while let Some(i) = self.rest.find('\n') {
            out.push(self.rest[..i].to_owned());
            self.rest.drain(..=i);
        }
        out
    }
}

/// The physics, in this process (R1 (a)) or as its own pinned executable (R1 (b)).
enum Model {
    InProc(Box<Body>),
    Child { child: Child, stdin: ChildStdin, out: BufReader<ChildStdout>, last: (Sensors, [f64; 14]) },
}

impl Model {
    /// Advance and return the sensors and the state row (h, vz up, roll, pitch, yaw, u1-4, s1-4, on_ground).
    fn advance(&mut self, until: u64, cmds: &[(u64, usize, f64)]) -> (Sensors, [f64; 14]) {
        match self {
            Model::InProc(b) => {
                b.advance(until, cmds);
                (b.sensors(), state_row(b))
            }
            Model::Child { stdin, out, last, .. } => {
                let mut l = format!("A {until} {}", cmds.len());
                for (t, m, u) in cmds {
                    l.push_str(&format!(" {t} {m} {:x}", u.to_bits()));
                }
                writeln!(stdin, "{l}").unwrap();
                stdin.flush().unwrap();
                *last = read_reply(out);
                *last
            }
        }
    }
    fn sensors(&mut self) -> (Sensors, [f64; 14]) {
        match self {
            Model::InProc(b) => (b.sensors(), state_row(b)),
            Model::Child { last, .. } => *last,
        }
    }
    fn fault(&mut self, motor: usize, factor: f64) {
        match self {
            Model::InProc(b) => b.factor[motor] = factor,
            Model::Child { stdin, out, last, .. } => {
                writeln!(stdin, "F {motor} {:x}", factor.to_bits()).unwrap();
                stdin.flush().unwrap();
                *last = read_reply(out);
            }
        }
    }
}

pub fn state_row(b: &Body) -> [f64; 14] {
    let e = b.q.euler().map(f64::to_degrees);
    [
        b.height(),
        -b.vel[2],
        e[0],
        e[1],
        e[2],
        b.u[0],
        b.u[1],
        b.u[2],
        b.u[3],
        b.s[0],
        b.s[1],
        b.s[2],
        b.s[3],
        f64::from(u8::from(b.on_ground)),
    ]
}

fn read_reply(out: &mut BufReader<ChildStdout>) -> (Sensors, [f64; 14]) {
    let mut l = String::new();
    out.read_line(&mut l).unwrap();
    let f: Vec<&str> = l.split_whitespace().collect();
    assert_eq!(f.len(), 21, "model reply: {l}");
    let s: Sensors = std::array::from_fn(|i| f[i].parse().unwrap());
    let r: [f64; 14] = std::array::from_fn(|i| f64::from_bits(u64::from_str_radix(f[7 + i], 16).unwrap()));
    (s, r)
}

fn command_text(k: usize, v: i64) -> String {
    let (dev, prop, digits) = match k {
        0 => ("sysbus.spi2.spi2mux.u5", "AccelerationX", 6),
        1 => ("sysbus.spi2.spi2mux.u5", "AccelerationY", 6),
        2 => ("sysbus.spi2.spi2mux.u5", "AccelerationZ", 6),
        3 => ("sysbus.spi2.spi2mux.u5", "AngularRateX", 4),
        4 => ("sysbus.spi2.spi2mux.u5", "AngularRateY", 4),
        5 => ("sysbus.spi2.spi2mux.u5", "AngularRateZ", 4),
        _ => ("sysbus.i2c1.u7", "Pressure", 3),
    };
    format!("{dev} {prop} {}", decimal(v, digits))
}

fn run_for(ns: u64) -> String {
    format!("emulation RunFor \"{}.{:09}5\"", ns / 1_000_000_000, ns % 1_000_000_000)
}

/// The CLI's own byte schedule, read from its `input.resc` (`WriteChar` lines between `RunFor`s): `(at_ns, byte)`.
fn resc_schedule(path: &Path) -> Vec<(u64, u8)> {
    let mut t = 0u64;
    let mut out = Vec::new();
    for l in fs::read_to_string(path).unwrap().lines() {
        if let Some(s) = l.strip_prefix("emulation RunFor \"") {
            let s = s.trim_end_matches('"');
            let (a, b) = s.split_once('.').unwrap();
            let ns: u64 = a.parse::<u64>().unwrap() * 1_000_000_000 + b[..9].parse::<u64>().unwrap();
            t += ns;
        } else if let Some((_, v)) = l.split_once(" WriteChar 0x") {
            out.push((t, u8::from_str_radix(v.trim(), 16).unwrap()));
        }
    }
    out
}

/// The trace, with every event's encoded size counted even past the writer's bound (R3's figure).
struct Rec {
    trace: TraceWriter,
    bytes: u64,
    events: u64,
    full_at: Option<u64>,
}

impl Rec {
    fn put(&mut self, ev: Event) {
        let mut b = Vec::new();
        cbor::encode(&ev.to_value(), &mut b);
        self.bytes += b.len() as u64;
        self.events += 1;
        if self.full_at.is_none() {
            if let Err(e) = self.trace.append(&ev) {
                eprintln!("trace refused at {} ns: {e}", ev.timestamp());
                self.full_at = Some(ev.timestamp());
            }
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let run = PathBuf::from(&a[1]);
    let q: u64 = a[2].parse().unwrap();
    let end: u64 = a[3].parse().unwrap();
    let input = PathBuf::from(&a[4]);
    let capture = PathBuf::from(&a[5]);
    let opt = |k: &str| a.iter().skip(6).find_map(|x| x.strip_prefix(k).map(str::to_owned));
    let s0 = a.iter().skip(6).any(|x| x == "s0");
    let a2 = a.iter().skip(6).any(|x| x == "a2");
    let a1_at: Option<u64> = opt("a1=").map(|v| v.parse().unwrap());
    let model_bin = opt("model=");
    let window: Option<(u64, u64, u64)> = opt("window=").map(|w| {
        let v: Vec<u64> = w.split(':').map(|x| x.parse().unwrap()).collect();
        (v[0], v[1], v[2])
    });
    fs::create_dir_all(&run).unwrap();
    let tool = run.join("tool");
    let cp = Command::new("cp").arg("-r").arg(capture.join("tool")).arg(&tool).status().unwrap();
    assert!(cp.success());
    let params_path = PathBuf::from("/repo/spike/2315/model/params.tsv");
    let params = Params::parse(&fs::read_to_string(&params_path).unwrap()).unwrap();
    assert!(end % q == 0 && q % params.step_ns == 0);
    if let Some((from, to, wq)) = window {
        assert!(from % q == 0 && to % q == 0 && q % wq == 0 && wq % params.step_ns == 0 && to <= end);
    }
    let quantum = |t: u64| match window {
        Some((from, to, wq)) if t >= from && t < to => wq,
        _ => q,
    };

    // The declared input, scheduled as the CLI schedules it (one character a quantum of the twin's 100 µs).
    let doc: serde_json::Value = serde_json::from_slice(&fs::read(&input).unwrap()).unwrap();
    let frames: Vec<mavlink::InputFrame> = doc["frames"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| mavlink::InputFrame {
            at_ns: f["at_ns"].as_u64().unwrap(),
            bytes: (0..f["mavlink"].as_str().unwrap().len() / 2)
                .map(|i| u8::from_str_radix(&f["mavlink"].as_str().unwrap()[2 * i..2 * i + 2], 16).unwrap())
                .collect(),
            fill: u32::try_from(f["fill"].as_u64().unwrap()).unwrap(),
        })
        .collect();
    let bytes = mavlink::schedule(&frames, 100_000);
    assert!(bytes.iter().all(|(t, _)| t % q == 0), "a byte off the quantum's grid");
    if let Some(check) = opt("check=") {
        let cli = resc_schedule(Path::new(&check));
        let ours: Vec<(u64, u8)> = bytes.iter().copied().filter(|(t, _)| *t < 12_000_000_000).collect();
        assert_eq!(ours, cli, "the byte schedule differs from the CLI's");
        eprintln!("byte schedule = the CLI's input.resc ({} bytes)", cli.len());
    }

    let mut model = match &model_bin {
        None => Model::InProc(Box::new(Body::new(params.clone(), if s0 { Mode::Kinematic } else { Mode::Flight }))),
        Some(spec) => {
            let (bin, want) = spec.split_once(',').unwrap();
            let got: String = sha(Path::new(bin)).iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(got, want, "the model is not the pinned artifact");
            let mut child = Command::new(bin)
                .arg(&params_path)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            let stdin = child.stdin.take().unwrap();
            let mut out = BufReader::new(child.stdout.take().unwrap());
            let last = read_reply(&mut out);
            Model::Child { child, stdin, out, last }
        }
    };

    let commands = setup(&capture, &tool);
    fs::write(run.join("setup.cmds"), commands.join("\n---\n")).unwrap();
    let mut r = Renode::start(&run, &tool, &commands);
    r.exec(&format!("sysbus.usart1 CreateFileBackend @{} true", run.join("usart1.bin").display()));
    let log = run.join("renode.log");
    let mut tail = Tail { file: File::open(&log).unwrap(), pos: 0, rest: String::new() };

    let elf = tool.join("firmware.elf");
    let header = Header {
        run_id: [0x23, 0x15, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        artifacts: {
            let mut v = vec![
                ("firmware".to_owned(), sha(&elf)),
                ("input".to_owned(), sha(&input)),
                ("params".to_owned(), sha(&params_path)),
            ];
            v.sort();
            v
        },
        tools: Vec::new(),
        tool_sha256: Vec::new(),
    };
    let mut rec = Rec { trace: TraceWriter::create(&run.join("trace"), &header).unwrap(), bytes: 0, events: 0, full_at: None };

    let mut secs = File::create(run.join("seconds.tsv")).unwrap();
    writeln!(
        secs,
        "t_s\twall_s\trenode_s\ttail_s\tmodel_s\tload1\trenode_rss_kib\tloop_rss_kib\tlog_bytes\ttrace_bytes\ttransfers\twrites\tlate\tzoh_accel_ug\tzoh_gyro_e4dps\tzoh_press_mpa\tairborne_quanta"
    )
    .unwrap();
    let mut states = File::create(run.join("state.tsv")).unwrap();
    writeln!(states, "t_ns\th\tvz_up\troll\tpitch\tyaw\tu1\tu2\tu3\tu4\ts1\ts2\ts3\ts4\tground").unwrap();

    let wall0 = Instant::now();
    let (mut width, mut period) = (0usize, 0u32);
    let mut written: Option<Sensors> = None;
    let (mut transfers, mut malformed, mut late, mut writes, mut rss_peak, mut loop_peak) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let mut rss_samples: Vec<(u64, u64)> = Vec::new();
    let (mut zoh, mut airborne) = ([0i64; 3], 0u64);
    let mut first_transfer: Option<u64> = None;
    let mut a2_done = false;
    let mut a1_done = false;
    let mut next_byte = 0usize;
    let mut sec_rss = 0u64;
    // The per-quantum script lives on the container's tmpfs (`img.sh` mounts one at /run/user/<uid>), not the disk.
    let resc = std::env::var("AET_RESC").map(PathBuf::from).unwrap_or_else(|_| run.join("q.resc"));
    let (mut busy_renode, mut busy_tail, mut busy_model) = (Duration::ZERO, Duration::ZERO, Duration::ZERO);
    let include = format!("include @{}", resc.display());
    let mut t = 0u64;
    while t < end {
        let q = quantum(t);
        if let Some(at) = a1_at {
            if !a1_done && t >= at {
                model.fault(0, 0.5);
                a1_done = true;
            }
        }
        if a2 && !a2_done {
            if let Some(f) = first_transfer {
                if t >= f + 2_000_000 {
                    let cr1 = r.exec(&format!("sysbus ReadDoubleWord {TIM1:#x}"))[0];
                    r.exec(&format!("sysbus WriteDoubleWord {TIM1:#x} {:#x}", cr1 & !1));
                    eprintln!("a2: TIM1 CR1 {cr1:#x} -> {:#x} at {t} ns (first transfer end {f})", cr1 & !1);
                    a2_done = true;
                }
            }
        }
        let (s, _) = model.sensors();
        let mut text = String::new();
        for k in 0..7 {
            if written.is_none_or(|w| w[k] != s[k]) {
                text.push_str(&command_text(k, s[k]));
                text.push('\n');
                rec.put(Event::AnalogSample { timestamp: t, net: NETS[k].to_owned(), microvolts: s[k] });
                writes += 1;
            }
        }
        written = Some(s);
        while next_byte < bytes.len() && bytes[next_byte].0 < t + q {
            let (bt, b) = bytes[next_byte];
            assert_eq!(bt, t, "a byte between boundaries");
            text.push_str(&format!("sysbus.usart1 WriteChar {b:#04x}\n"));
            rec.put(Event::RegisterWrite { timestamp: t, address: USART1_RDR, value: u32::from(b) });
            next_byte += 1;
        }
        text.push_str(&run_for(q));
        text.push('\n');
        fs::write(&resc, &text).unwrap();
        let c0 = Instant::now();
        r.exec(&include);
        busy_renode += c0.elapsed();
        let c1 = Instant::now();

        // The DShot frames this quantum sent, each applied at its transfer's end.
        let mut cmds: Vec<(u64, usize, f64)> = Vec::new();
        let mut got = Vec::new();
        for l in tail.lines() {
            let body = l.find("dma1: stream ").or_else(|| l.find("dma2: stream ")).map(|i| &l[i + 6..]);
            if let Some(tr) = body.and_then(dshot::transfer) {
                if tr.request == TIM1_UP {
                    got.push(tr);
                }
            }
        }
        if !got.is_empty() {
            let v = r.exec("sysbus ReadDoubleWord 0x40010048; sysbus ReadDoubleWord 0x4001002c");
            width = ((v[0] >> 8) & 0x1f) as usize + 1;
            period = u32::try_from(v[1]).unwrap() + 1;
        }
        for tr in got {
            transfers += 1;
            first_transfer.get_or_insert(tr.end_ns);
            let at = if tr.end_ns <= t || tr.end_ns > t + q {
                late += 1;
                t + q
            } else {
                tr.end_ns
            };
            for (m, f) in dshot::frames(&tr, width, period).into_iter().enumerate().take(4) {
                match f {
                    dshot::Frame::Packet { throttle, .. } => cmds.push((at, m, params.command(throttle))),
                    _ => malformed += 1,
                }
            }
        }
        cmds.sort_by_key(|c| c.0);
        busy_tail += c1.elapsed();
        let c2 = Instant::now();
        let (s1, row) = model.advance(t + q, &cmds);
        busy_model += c2.elapsed();
        for (at, m, u) in &cmds {
            rec.put(
                Event::AnalogSample { timestamp: *at, net: format!("m{}", m + 1), microvolts: (u * 1e6).round() as i64 },
            );
        }
        if row[13] == 0.0 {
            airborne += 1;
            zoh[0] = zoh[0].max((0..3).map(|k| (s1[k] - s[k]).abs()).max().unwrap());
            zoh[1] = zoh[1].max((3..6).map(|k| (s1[k] - s[k]).abs()).max().unwrap());
            zoh[2] = zoh[2].max((s1[6] - s[6]).abs());
        }
        t += q;
        if t % 10_000_000 == 0 {
            let mut l = format!("{t}");
            for v in row {
                l.push_str(&format!("\t{v:.6}"));
            }
            writeln!(states, "{l}").unwrap();
        }
        if t % 100_000_000 == 0 {
            let k = r.tree_rss_kib();
            rss_samples.push((t, k));
            sec_rss = sec_rss.max(k);
            rss_peak = rss_peak.max(k);
            loop_peak = loop_peak.max(self_rss_kib());
        }
        if t % 1_000_000_000 == 0 {
            let load = fs::read_to_string("/proc/loadavg").unwrap();
            writeln!(
                secs,
                "{}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                t / 1_000_000_000,
                wall0.elapsed().as_secs_f64(),
                busy_renode.as_secs_f64(),
                busy_tail.as_secs_f64(),
                busy_model.as_secs_f64(),
                load.split(' ').next().unwrap(),
                sec_rss,
                self_rss_kib(),
                fs::metadata(&log).unwrap().len(),
                rec.bytes,
                transfers,
                writes,
                late,
                zoh[0],
                zoh[1],
                zoh[2],
                airborne
            )
            .unwrap();
            secs.flush().unwrap();
            states.flush().unwrap();
            zoh = [0; 3];
            sec_rss = 0;
            airborne = 0;
        }
    }
    let end_reads = r.exec("cpu PC; cpu ExecutedInstructions; sysbus ReadDoubleWord 0x40010000");
    let _ = r.stdin.write_all(b"quit\n");
    let _ = r.child.wait();
    if let Model::Child { mut child, stdin, .. } = model {
        drop(stdin);
        let _ = child.wait();
    }
    let (trace_bytes, events, trace_full_at) = (rec.bytes, rec.events, rec.full_at);
    let manifest = rec.trace.commit().unwrap();
    let replay = replay_dir(&run.join("trace")).map(|rp| rp.manifest == manifest);
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    let summary = serde_json::json!({
        "quantum_ns": q, "window": window, "end_ns": end, "wall_s": wall0.elapsed().as_secs_f64(),
        "mode": if s0 { "s0" } else if model_bin.is_some() { "b" } else { "a" },
        "a1_at_ns": a1_at, "a2": a2,
        "renode_peak_rss_kib": rss_peak, "loop_peak_rss_kib": loop_peak,
        "renode_rss_samples": rss_samples,
        "log_bytes": fs::metadata(&log).unwrap().len(),
        "trace_bytes_counted": trace_bytes, "events_counted": events, "trace_full_at_ns": trace_full_at,
        "manifest": { "trace_bytes": manifest.trace_bytes, "trace_sha256": hex(&manifest.trace_sha256),
                      "events": manifest.event_count, "state_hash": hex(&manifest.state_hash) },
        "replay_ok": replay.as_ref().map(|b| *b).ok(), "replay_err": replay.err().map(|e| e.to_string()),
        "transfers": transfers, "malformed_frames": malformed, "late_transfers": late, "sensor_writes": writes,
        "first_transfer_end_ns": first_transfer, "dshot_width": width, "dshot_period": period,
        "bytes_injected": next_byte, "monitor_lines_other": r.lines_out,
        "end_reads": end_reads,
    });
    fs::write(run.join("summary.json"), serde_json::to_string_pretty(&summary).unwrap()).unwrap();
    println!("{}", serde_json::to_string(&summary).unwrap().chars().take(1500).collect::<String>());
}
