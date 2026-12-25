//! AET-WO-2315: two loop traces, event by event (the wall-clock attack, F1 against F2). Prints the counts and the first
//! differing event of each trace, or "identical". Usage: tracediff RUN_A/trace RUN_B/trace

use aethelgard_chaos::{Event, cbor};

fn events(dir: &str) -> Vec<Event> {
    let bytes = std::fs::read(format!("{dir}/{}", aethelgard_chaos::archive::TRACE)).unwrap();
    let (_header, mut at) = cbor::decode_prefix(&bytes, 0).unwrap();
    let mut out = Vec::new();
    while at < bytes.len() {
        let (v, next) = cbor::decode_prefix(&bytes, at).unwrap();
        out.push(Event::from_value(&v).unwrap());
        at = next;
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (x, y) = (events(&a[1]), events(&a[2]));
    println!("events: {} and {}", x.len(), y.len());
    match x.iter().zip(&y).position(|(p, q)| p != q) {
        Some(i) => {
            println!("first difference at event {i}:");
            println!("  a: {:?}", x[i]);
            println!("  b: {:?}", y[i]);
            let n = x.iter().zip(&y).filter(|(p, q)| p != q).count();
            println!("events differing in place: {n}");
        }
        None if x.len() == y.len() => println!("identical"),
        None => println!("one is a prefix of the other"),
    }
}
