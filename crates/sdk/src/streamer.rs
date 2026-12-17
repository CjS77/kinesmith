//! The streamer: writes a chronicle as the recorder makes it, checking each line as `kinesmith check` would.

use std::{
    io::{self, BufWriter, Write},
    time::{Instant, SystemTime},
};

use jiff::Timestamp;
use kinesmith_chronicle::{ChronicleContext, ChronicleFault};

use crate::{Event, Header};

/// The line number of the header; events follow it.
const HEADER_LINE: usize = 1;

/// Writes a chronicle to `W`: the header first, then each event as the recorder adds it, each checked against its chronicle
/// context, the lines written before it.
///
/// Events are buffered, not flushed one by one, so a crash can lose the last few kilobytes of the chronicle and may leave its
/// last line cut short. Call [`finish`](Self::finish) to write out the rest and learn whether that worked.
pub struct ChronicleStreamer<W: Write> {
    out: BufWriter<W>,
    context: ChronicleContext,
    policy: FaultPolicy,
    clock: ChronicleClock,
    next_line: usize,
}

/// What the streamer does with a faulty event.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FaultPolicy {
    /// Writes the event as submitted, and admits it to the chronicle context if it parsed, exactly as `kinesmith check` would
    /// treat it in a file.
    #[default]
    Keep,
}

/// Why the streamer could not write.
#[derive(Debug)]
pub enum StreamError {
    Io(io::Error),
    Faults(Vec<ChronicleFault>),
}

/// Chronicle time now: the time from `started` to the moment the streamer started, plus a monotonic clock since then.
struct ChronicleClock {
    at_start_s: f64,
    since: Instant,
}

impl<W: Write> ChronicleStreamer<W> {
    /// Writes `header` as line 1, with `started: None` resolved to the time now. A faulty header writes nothing and fails with
    /// its fault: without a header there is no chronicle.
    pub fn start(header: Header, out: W) -> Result<Self, StreamError> {
        let (now, since) = (SystemTime::now(), Instant::now());
        let started = header.started().unwrap_or(now);
        let line = header.line(timestamp(started)?);
        let parsed = kinesmith_chronicle::Header::parse(&line).map_err(|fault| StreamError::Faults(vec![fault]))?;
        let mut out = BufWriter::new(out);
        writeln!(out, "{line}")?;
        Ok(Self {
            out,
            context: ChronicleContext::after(Some(&parsed)),
            policy: FaultPolicy::default(),
            clock: ChronicleClock {
                at_start_s: seconds_between(started, now),
                since,
            },
            next_line: HEADER_LINE + 1,
        })
    }

    /// Writes `event` stamped with the chronicle time now, rounded to milliseconds.
    pub fn add(&mut self, event: impl Into<Event>) -> Result<(), StreamError> {
        let t = self.clock.now_s();
        self.add_at(t, event)
    }

    /// Writes `event` at the chronicle time `t` the recorder gives, as when replaying a log.
    pub fn add_at(&mut self, t: f64, event: impl Into<Event>) -> Result<(), StreamError> {
        let line = event.into().line(t);
        let _faults = self.check(&line);
        match self.policy {
            FaultPolicy::Keep => Ok(writeln!(self.out, "{line}")?),
        }
    }

    /// Flushes what is still buffered, reporting a failure that dropping the streamer would hide.
    pub fn finish(mut self) -> io::Result<()> {
        self.out.flush()
    }

    /// The faults in `line`, the next line of the file, which is admitted to the chronicle context if it parsed.
    fn check(&mut self, line: &str) -> Vec<ChronicleFault> {
        let number = self.next_line;
        self.next_line += 1;
        match kinesmith_chronicle::Event::parse(number, line) {
            Ok(mut event) => {
                let faults = self.context.faults_in(number, &event);
                self.context.admit(number, &mut event);
                faults
            }
            Err(fault) => vec![fault],
        }
    }
}

impl ChronicleClock {
    fn now_s(&self) -> f64 {
        let seconds = self.at_start_s + self.since.elapsed().as_secs_f64();
        (seconds * 1000.0).round() / 1000.0
    }
}

/// `started` as a timestamp, or a header fault when it is outside the years -9999 to 9999 a chronicle can hold.
fn timestamp(started: SystemTime) -> Result<Timestamp, StreamError> {
    Timestamp::try_from(started)
        .map_err(|e| StreamError::Faults(vec![ChronicleFault::new(HEADER_LINE, format!("`started` is out of range: {e}"))]))
}

/// The seconds from `from` to `to`, negative when `to` comes first.
fn seconds_between(from: SystemTime, to: SystemTime) -> f64 {
    to.duration_since(from)
        .map_or_else(|early| -early.duration().as_secs_f64(), |late| late.as_secs_f64())
}

impl From<io::Error> for StreamError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
