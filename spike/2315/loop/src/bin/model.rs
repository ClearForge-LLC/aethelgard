//! AET-WO-2315 R1 (b), ruled (i): the same physics as its own executable, shaped as Tviburi would ship a model: an
//! artifact the consumer pins by sha256 (`model/LEDGER.md` states what it models), run by the loop. One line a quantum
//! on stdin (`A until n (at motor u_bits)*`, or `F motor factor_bits`), one reply line on stdout: the 7 sensor integers,
//! then the 14 state values as f64 bits, so the loop's trace is exactly what (a) would write.

use physics::{Body, Mode, Params};
use std::io::{BufRead, Write};

fn reply(b: &Body, out: &mut impl Write) {
    let mut l: Vec<String> = b.sensors().iter().map(i64::to_string).collect();
    let e = b.q.euler().map(f64::to_degrees);
    let row = [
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
    ];
    l.extend(row.iter().map(|v| format!("{:x}", v.to_bits())));
    writeln!(out, "{}", l.join(" ")).unwrap();
    out.flush().unwrap();
}

fn main() {
    let path = std::env::args().nth(1).expect("params.tsv");
    let p = Params::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut b = Body::new(p, Mode::Flight);
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    reply(&b, &mut out);
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let f: Vec<&str> = line.split_whitespace().collect();
        match f[0] {
            "A" => {
                let until: u64 = f[1].parse().unwrap();
                let n: usize = f[2].parse().unwrap();
                let cmds: Vec<(u64, usize, f64)> = (0..n)
                    .map(|i| {
                        let g = &f[3 + 3 * i..6 + 3 * i];
                        (g[0].parse().unwrap(), g[1].parse().unwrap(), f64::from_bits(u64::from_str_radix(g[2], 16).unwrap()))
                    })
                    .collect();
                b.advance(until, &cmds);
            }
            "F" => b.factor[f[1].parse::<usize>().unwrap()] = f64::from_bits(u64::from_str_radix(f[2], 16).unwrap()),
            _ => panic!("model: {line}"),
        }
        reply(&b, &mut out);
    }
}
