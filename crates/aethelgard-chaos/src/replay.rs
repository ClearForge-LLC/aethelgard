//! The replay fold and the state-sequence hash (`INV-04`).

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use crate::ArchiveError;
use crate::cbor::{self, Value};
use crate::event::Event;
use crate::record::Record;

/// The state a trace folds into.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub registers: BTreeMap<u32, u32>,
    pub pins: BTreeMap<String, u8>,
    pub interrupts: BTreeMap<u32, u64>,
    pub nets: BTreeMap<String, i64>,
    pub faults: u64,
    /// A campaign run's records, in trace order (`AET-WO-2300`).
    pub records: Vec<Record>,
}

impl State {
    /// Fold one event in and return its delta: one array in the profile, which
    /// is what the hash chain sees (`README.md`, "Replay and the state hash").
    /// A write that changes nothing still has a delta.
    fn apply(&mut self, event: &Event) -> Value {
        let u = |n: u64| Value::Uint(n);
        match event {
            Event::RegisterWrite { address, value, .. } => {
                self.registers.insert(*address, *value);
                Value::Array(vec![u(0), u(u64::from(*address)), u(u64::from(*value))])
            }
            Event::PinLevel { pin, level, .. } => {
                self.pins.insert(pin.clone(), *level);
                Value::Array(vec![u(1), Value::Text(pin.clone()), u(u64::from(*level))])
            }
            Event::Interrupt { line, .. } => {
                let count = self.interrupts.entry(u32::from(*line)).or_insert(0);
                *count += 1;
                Value::Array(vec![u(2), u(u64::from(*line)), u(*count)])
            }
            Event::AnalogSample {
                net, microvolts, ..
            } => {
                self.nets.insert(net.clone(), *microvolts);
                Value::Array(vec![
                    u(3),
                    Value::Text(net.clone()),
                    Value::from_i64(*microvolts),
                ])
            }
            Event::FaultInjected { .. } => {
                self.faults += 1;
                Value::Array(vec![u(4), u(self.faults)])
            }
            // A record is its own change: the delta is its whole payload.
            Event::Record { record, .. } => {
                self.records.push(record.clone());
                let mut items = vec![u(record.kind())];
                items.extend(record.fields());
                Value::Array(items)
            }
        }
    }
}

/// The most records a run may fold. A campaign run holds a few dozen; the cap
/// bounds the memory the fold builds, which the 256 MiB trace bound does not
/// (a 10-byte record costs about 350 bytes of state).
pub const MAX_RECORDS: usize = 65_536;

/// The wire kinds of the records a run holds at most once: scenario, topology,
/// boot, verdict, the declared rail and the expected counts. The fold refuses
/// a second here, by its index, before `check_run`'s counts see the run
/// (review round 3 B6: kept, since it names what `check_run` cannot).
const ONCE_KINDS: [u64; 6] = [5, 6, 10, 14, 16, 20];

/// The incremental fold. The writer and the reader both drive it, so a
/// trace's `state_hash` is computed one way only.
pub struct Replayer {
    state: State,
    hash: [u8; 32],
    count: u64,
    last_timestamp: u64,
    scratch: Vec<u8>,
    /// The bytes the hash chain has read, the fold's work (`AET-WO-1920` F2):
    /// a count, so a test can bound the work per event without a clock.
    hashed: u64,
    /// Which of the once-only record kinds (scenario, topology, boot, verdict)
    /// have been folded in.
    once_seen: [bool; 6],
}

impl Replayer {
    /// `header_bytes` are the header item's encoding; `h0` is their sha256.
    pub fn new(header_bytes: &[u8]) -> Self {
        Self {
            state: State::default(),
            hash: Sha256::digest(header_bytes).into(),
            count: 0,
            last_timestamp: 0,
            scratch: Vec::new(),
            hashed: 0,
            once_seen: [false; 6],
        }
    }

    /// Fold one event; refuses a timestamp that goes backwards.
    pub fn apply(&mut self, event: &Event) -> Result<(), ArchiveError> {
        if event.timestamp() < self.last_timestamp {
            return Err(ArchiveError::TimestampRegressed { index: self.count });
        }
        self.last_timestamp = event.timestamp();
        // A run holds exactly one scenario, topology, boot and verdict
        // (`check_run`); refuse a second here, before it is stored.
        if matches!(event, Event::Record { .. }) && self.state.records.len() >= MAX_RECORDS {
            return Err(ArchiveError::TooManyRecords {
                index: self.count,
                limit: MAX_RECORDS,
            });
        }
        if let Event::Record { record, .. } = event
            && let Some(slot) = ONCE_KINDS.iter().position(|k| *k == record.kind())
        {
            if self.once_seen[slot] {
                return Err(ArchiveError::DuplicateRecord {
                    index: self.count,
                    kind: record.kind(),
                });
            }
            self.once_seen[slot] = true;
        }
        let delta = self.state.apply(event);
        self.scratch.clear();
        cbor::encode(&delta, &mut self.scratch);
        let mut hasher = Sha256::new();
        hasher.update(self.hash);
        hasher.update(&self.scratch);
        self.hash = hasher.finalize().into();
        self.hashed += (self.hash.len() + self.scratch.len()) as u64;
        self.count += 1;
        Ok(())
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub fn event_count(&self) -> u64 {
        self.count
    }

    /// The bytes the hash chain has read so far: each event's 32-byte chain
    /// hash and its delta's encoding. Nothing archived reads it.
    pub fn hashed_bytes(&self) -> u64 {
        self.hashed
    }

    /// The state-sequence hash so far; with no events, `h0`.
    pub fn state_hash(&self) -> [u8; 32] {
        self.hash
    }
}
