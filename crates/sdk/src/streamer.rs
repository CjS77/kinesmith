//! The streamer: writes a chronicle as the recorder makes it, checking each line as `kinesmith check` would.

use std::{
    error::Error,
    fmt,
    io::{self, BufWriter, Write},
    time::{Instant, SystemTime},
};

use jiff::Timestamp;
use kinesmith_chronicle::{ChronicleContext, ChronicleFault, ChronicleTime};
use serde::Serialize;

use crate::{
    Event, Header, Marker,
    event::EventLine,
    sources::{SourceKeys, with_stand_in, without_unknown_reference},
};

/// The line number of the header; events follow it.
const HEADER_LINE: usize = 1;

/// Writes a chronicle to `W`: the header first, then each event as the recorder adds it, each checked against its chronicle
/// context, the lines written before it.
///
/// Events are buffered, not flushed one by one, so a crash can lose the last few kilobytes of the chronicle and may leave its
/// last line cut short. Call [`finish`](Self::finish) to write out the rest and learn whether that worked.
pub struct ChronicleStreamer<W: Write> {
    out: BufWriter<W>,
    log: Option<BufWriter<Box<dyn Write + Send>>>,
    context: ChronicleContext,
    sources: SourceKeys,
    policy: FaultPolicy,
    unknown_key_policy: UnknownSourceKeyPolicy,
    clock: ChronicleClock,
    next_line: usize,
    closed: bool,
    /// The id of the latest marker the recorder had written, and how many ids [`next_id`](ChronicleStreamer::next_id) has
    /// handed out since.
    latest_marker: Option<String>,
    numbered: usize,
}

/// What the streamer does with a faulty event.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FaultPolicy {
    /// Writes the event as submitted, and admits it to the chronicle context if it parsed, exactly as `kinesmith check` would
    /// treat it in a file.
    #[default]
    Keep,
    /// Writes a placeholder in its place, a `marker` with id `fault-<line>` and the faults' messages as its `label`, and
    /// carries on (chronicle §1.5).
    Replace,
    /// Writes nothing, returns the event's faults and closes the streamer.
    Abort,
}

impl FaultPolicy {
    /// The fault log's `action` for an event this policy handles.
    fn action(self) -> &'static str {
        match self {
            Self::Keep => "kept",
            Self::Replace => "replaced",
            Self::Abort => "aborted",
        }
    }
}

/// What the streamer does with a reference to an unknown source key: one that no event written before it has, or a poll
/// answer's option key that its poll lacks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum UnknownSourceKeyPolicy {
    /// Reports the reference as a fault, its event's only fault for that reference, handled by the [`FaultPolicy`].
    #[default]
    Fault,
    /// Leaves out an edit, redaction, reaction or poll answer with the reference, and writes a message whose `reply_to_source`
    /// is unknown without `reply_to`, checking the rest of it as usual. The fault log gets an entry with action `dropped` for
    /// each.
    Drop,
}

/// Why the streamer could not write.
///
/// It is a [`std::error::Error`], so a recorder can pass it on with `?`:
///
/// ```no_run
/// use kinesmith_sdk::{ChronicleStreamer, Header, Marker};
///
/// fn record() -> Result<(), Box<dyn std::error::Error>> {
///     let mut streamer = ChronicleStreamer::start(Header::new("demo", None), std::io::stdout())?;
///     streamer.add(Marker::new("start"))?;
///     Ok(streamer.finish()?)
/// }
/// ```
#[derive(Debug)]
pub enum StreamError {
    Io(io::Error),
    Faults(Vec<ChronicleFault>),
    /// An earlier event was refused under [`FaultPolicy::Abort`]; the streamer writes nothing more.
    Closed,
    /// The event was refused, not written, because an event written earlier has its source key.
    SourceKeyReused(String),
    /// The message, file or reaction was refused, not written, because it has a source key but no id for the key to stand for.
    SourceKeyWithoutId(String),
    /// The keyed poll was refused, not written, because it gives this option key to two options.
    OptionKeyReused(String),
}

/// A fault log entry, its keys in `schema/fault-log.md`'s order.
#[derive(Serialize)]
struct FaultEntry<'a> {
    line: usize,
    action: &'static str,
    faults: Vec<&'a str>,
    event: EventLine<'a>,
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
            log: None,
            context: ChronicleContext::after(Some(&parsed)),
            sources: SourceKeys::default(),
            policy: FaultPolicy::default(),
            unknown_key_policy: UnknownSourceKeyPolicy::default(),
            clock: ChronicleClock {
                at_start_s: seconds_between(started, now),
                since,
            },
            next_line: HEADER_LINE + 1,
            closed: false,
            latest_marker: None,
            numbered: 0,
        })
    }

    /// Sets what the streamer does with a faulty event; [`FaultPolicy::Keep`] unless set.
    pub fn fault_policy(self, policy: FaultPolicy) -> Self {
        Self { policy, ..self }
    }

    /// Sets what the streamer does with a reference to an unknown source key; [`UnknownSourceKeyPolicy::Fault`] unless set.
    ///
    /// A key is unknown when no event written before this one has it, so [`UnknownSourceKeyPolicy::Drop`] leaves out exactly
    /// the references that [`UnknownSourceKeyPolicy::Fault`] would report.
    pub fn unknown_source_key_policy(self, policy: UnknownSourceKeyPolicy) -> Self {
        Self {
            unknown_key_policy: policy,
            ..self
        }
    }

    /// Sets the fault log, a second writer that gets one JSONL line per faulty event: its line, the action taken, its faults
    /// and the event as submitted (`schema/fault-log.md`). Like the chronicle it is buffered, not flushed per event, so a crash
    /// can lose its last entries; [`finish`](Self::finish) flushes it.
    pub fn fault_log(self, log: impl Write + Send + 'static) -> Self {
        let log: Box<dyn Write + Send> = Box::new(log);
        Self {
            log: Some(BufWriter::new(log)),
            ..self
        }
    }

    /// Proposes an id for the recorder's next event: `<latest marker id>.<n>`, `n` counting from 1 after each marker the
    /// recorder has written, or `<n>` alone before the first. Events get no id unless the recorder sets one.
    ///
    /// Numbered ids shift when events are added before them, from one recording to the next, so anchor a storyboard on the
    /// marker, not on a numbered id (chronicle §1.4). The count is of ids handed out, not events written: an event refused
    /// under [`FaultPolicy::Replace`] or [`FaultPolicy::Abort`] does not give its number back, and a placeholder is not one of
    /// the recorder's markers, so it does not restart the count.
    pub fn next_id(&mut self) -> String {
        self.numbered += 1;
        let n = self.numbered;
        self.latest_marker
            .as_ref()
            .map_or_else(|| n.to_string(), |marker| format!("{marker}.{n}"))
    }

    /// Writes `event` stamped with the chronicle time now, rounded to milliseconds.
    pub fn add(&mut self, event: impl Into<Event>) -> Result<(), StreamError> {
        let t = self.clock.now_s();
        self.add_at(t, event)
    }

    /// Writes `event` at the chronicle time `t` the recorder gives, as when replaying a log.
    ///
    /// Its references by source key are resolved to ids first. A key no written event has is a fault, the only one reported
    /// for that reference, and the reference is written empty; under [`UnknownSourceKeyPolicy::Drop`] the reference is
    /// dropped instead. Its own source key is remembered once it is written. Whatever the fault policy, nothing is written
    /// and a [`StreamError`] names the key when the event has a source key but no id, a written event already has its source
    /// key, or a keyed poll gives an option key twice.
    pub fn add_at(&mut self, t: f64, event: impl Into<Event>) -> Result<(), StreamError> {
        if self.closed {
            return Err(StreamError::Closed);
        }
        let mut event = event.into();
        if let Some(refusal) = self.sources.refusal(&event) {
            return Err(refusal);
        }
        let unknown_keys = self.sources.resolve(self.next_line, &mut event);
        if self.unknown_key_policy == UnknownSourceKeyPolicy::Drop && !unknown_keys.is_empty() {
            return self.drop_unknown_reference(t, event, &unknown_keys);
        }
        self.write_checked(t, event, unknown_keys)
    }

    /// Flushes what is still buffered, reporting a failure that dropping the streamer would hide.
    pub fn finish(mut self) -> io::Result<()> {
        let out = self.out.flush();
        let log = self.log.as_mut().map_or(Ok(()), Write::flush);
        out.and(log)
    }

    /// Logs `event`'s reference to an unknown key as `dropped`, then writes what is left of it: a message without `reply_to`,
    /// or nothing.
    fn drop_unknown_reference(&mut self, t: f64, event: Event, unknown_keys: &[ChronicleFault]) -> Result<(), StreamError> {
        self.log_fault(EventLine { t, event: &event }, "dropped", unknown_keys)?;
        without_unknown_reference(event).map_or(Ok(()), |event| self.write_checked(t, event, Vec::new()))
    }

    /// Checks `event`, whose references to unknown keys are `unknown_keys`, and writes it, or handles its faults by the fault
    /// policy.
    fn write_checked(&mut self, t: f64, event: Event, unknown_keys: Vec<ChronicleFault>) -> Result<(), StreamError> {
        let line = event.line(t);
        let (parsed, faults) = if unknown_keys.is_empty() {
            self.check(&line)
        } else {
            (
                None,
                unknown_keys
                    .into_iter()
                    .chain(self.check_apart_from_references(t, &event))
                    .collect(),
            )
        };
        if !faults.is_empty() {
            self.log_fault(EventLine { t, event: &event }, self.policy.action(), &faults)?;
        }
        match self.policy {
            _ if faults.is_empty() => self.write_event(&event, &line, parsed),
            FaultPolicy::Keep => self.write_event(&event, &line, parsed),
            FaultPolicy::Replace => self.write_placeholder(t, &faults),
            FaultPolicy::Abort => {
                self.closed = true;
                Err(StreamError::Faults(faults))
            }
        }
    }

    /// Writes the fault log's entry for `event`, handled with `action` for its `faults` at the next line.
    fn log_fault(&mut self, event: EventLine, action: &'static str, faults: &[ChronicleFault]) -> Result<(), StreamError> {
        let Some(log) = self.log.as_mut() else { return Ok(()) };
        let entry = FaultEntry {
            line: self.next_line,
            action,
            faults: faults.iter().map(|fault| fault.message.as_str()).collect(),
            event,
        };
        serde_json::to_writer(&mut *log, &entry).map_err(io::Error::from)?;
        Ok(writeln!(log)?)
    }

    /// `line` as the next line of the file: the event, if it parsed, and its faults against the chronicle context.
    fn check(&self, line: &str) -> (Option<kinesmith_chronicle::Event>, Vec<ChronicleFault>) {
        match kinesmith_chronicle::Event::parse(self.next_line, line) {
            Ok(event) => {
                let faults = self.context.faults_in(self.next_line, &event);
                (Some(event), faults)
            }
            Err(fault) => (None, vec![fault]),
        }
    }

    /// The faults of `event` at `t` but those of its reference, which names a source key no written event has. That reference
    /// is checked as a stand-in id, since the line written leaves it empty.
    fn check_apart_from_references(&self, t: f64, event: &Event) -> Vec<ChronicleFault> {
        let line = with_stand_in(event).line(t);
        match kinesmith_chronicle::Event::parse(self.next_line, &line) {
            Ok(event) => self.context.faults_apart_from_references(self.next_line, &event),
            Err(fault) => vec![fault],
        }
    }

    /// Writes `event`'s `line` as the next line, remembers its source keys, and restarts the numbering of
    /// [`next_id`](Self::next_id) if it is a marker.
    fn write_event(&mut self, event: &Event, line: &str, parsed: Option<kinesmith_chronicle::Event>) -> Result<(), StreamError> {
        self.write(line, parsed)?;
        self.sources.remember(event);
        if let Some(marker) = event.marker_id() {
            self.latest_marker = Some(marker.to_owned());
            self.numbered = 0;
        }
        Ok(())
    }

    /// Writes `line` as the next line, admitting `parsed` to the chronicle context.
    fn write(&mut self, line: &str, parsed: Option<kinesmith_chronicle::Event>) -> Result<(), StreamError> {
        if let Some(mut event) = parsed {
            self.context.admit(self.next_line, &mut event);
        }
        self.next_line += 1;
        Ok(writeln!(self.out, "{line}")?)
    }

    /// Writes the placeholder for an event at `t` refused with `faults`. It is checked and admitted like any event, and written
    /// even if faulty, as when the recorder has used its id.
    fn write_placeholder(&mut self, t: f64, faults: &[ChronicleFault]) -> Result<(), StreamError> {
        let label = faults.iter().map(|fault| fault.message.as_str()).collect::<Vec<_>>().join("; ");
        let marker = Marker::new(format!("fault-{}", self.next_line)).label(label);
        let line = Event::from(marker).line(self.placeholder_t(t));
        let (parsed, _faults) = self.check(&line);
        self.write(&line, parsed)
    }

    /// The refused event's `t`, unless that `t` is itself a fault: not a chronicle time, or earlier than the line before. Then
    /// the line before's `t`, or 0 when there is none.
    fn placeholder_t(&self, t: f64) -> f64 {
        let before = self.context.last_t().map_or(0.0, ChronicleTime::seconds);
        ChronicleTime::try_from(t)
            .ok()
            .map(ChronicleTime::seconds)
            .filter(|t| *t >= before)
            .unwrap_or(before)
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

impl fmt::Display for StreamError {
    /// The I/O error; each fault on its own line, with the line it would have had; why the streamer is closed; or the source
    /// or option key that refused the event.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{error}"),
            Self::Faults(faults) => {
                let lines = faults.iter().map(ToString::to_string).collect::<Vec<_>>();
                write!(f, "{}", lines.join("\n"))
            }
            Self::Closed => write!(f, "the streamer is closed: an earlier event was refused under Abort"),
            Self::SourceKeyReused(key) => write!(f, "source key `{key}` is already an event's: the event was not written"),
            Self::SourceKeyWithoutId(key) => write!(f, "source key `{key}` is on an event without an id: the event was not written"),
            Self::OptionKeyReused(key) => write!(f, "option key `{key}` is on two of the poll's options: the poll was not written"),
        }
    }
}

impl Error for StreamError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for StreamError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn io_displays_the_io_error() {
        let error = StreamError::Io(io::Error::other("disk full"));
        assert_eq!(error.to_string(), "disk full");
        assert_eq!(error.source().map(ToString::to_string).as_deref(), Some("disk full"));
    }

    #[test]
    fn faults_display_one_per_line_with_their_line_numbers() {
        let error = StreamError::Faults(vec![
            ChronicleFault::new(3, "unknown actor"),
            ChronicleFault::new(3, "`t` goes back"),
        ]);
        assert_eq!(error.to_string(), "line 3: unknown actor\nline 3: `t` goes back");
        assert!(error.source().is_none());
    }

    #[test]
    fn key_refusals_name_the_key() {
        let displayed = [
            StreamError::SourceKeyReused("$a".into()),
            StreamError::SourceKeyWithoutId("$b".into()),
            StreamError::OptionKeyReused("yes".into()),
        ]
        .map(|error| (error.to_string(), error.source().is_none()));
        assert_eq!(
            displayed,
            [
                ("source key `$a` is already an event's: the event was not written".into(), true),
                (
                    "source key `$b` is on an event without an id: the event was not written".into(),
                    true
                ),
                (
                    "option key `yes` is on two of the poll's options: the poll was not written".into(),
                    true
                ),
            ]
        );
    }

    #[test]
    fn closed_says_why() {
        assert_eq!(
            StreamError::Closed.to_string(),
            "the streamer is closed: an earlier event was refused under Abort"
        );
    }
}
