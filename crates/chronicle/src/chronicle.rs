//! The `Chronicle` aggregate: a header and its events, built only from a file with no faults (spec §3).

use std::{fs, io, path::Path};

use crate::{
    ChronicleFault, ConversationId, Edit, Event, EventId, EventKind, Header, PollAnswer, Reaction, Redaction,
    asset::{asset_path, check_shape},
    rules,
};

/// A whole chronicle, valid by construction: its header, and its events in file order, each with its line number.
#[derive(Debug)]
pub struct Chronicle {
    header: Header,
    events: Vec<(usize, Event)>,
}

impl Chronicle {
    /// Reads the chronicle at `path`. The outer `Err` is the file failing to read (missing, or not UTF-8); the inner one holds
    /// every fault in the file, sorted by line. Asset paths are checked on every event that parsed, whatever else failed.
    pub fn load(path: impl AsRef<Path>) -> io::Result<Result<Self, Vec<ChronicleFault>>> {
        let path = path.as_ref();
        let folder = path.parent().unwrap_or(Path::new(""));
        fs::read_to_string(path).map(|text| {
            let parsed = Self::parse(&text);
            let asset_faults = asset_faults(&parsed.events, folder);
            parsed.into_chronicle(asset_faults)
        })
    }

    pub fn header(&self) -> &Header {
        &self.header
    }

    /// The events in file order, each with its line number.
    pub fn events(&self) -> &[(usize, Event)] {
        &self.events
    }

    /// The event named `id`, with its line, when the chronicle has one.
    pub fn event(&self, id: &EventId) -> Option<(usize, &Event)> {
        self.events
            .iter()
            .find(|(_, event)| event.kind.id() == Some(id))
            .map(|(line, event)| (*line, event))
    }

    /// The conversation `event` is in. An edit, a redaction, a poll answer or a reaction is in the conversation of the event it
    /// names; a marker is in none.
    pub fn conversation_of<'a>(&'a self, event: &'a Event) -> Option<&'a ConversationId> {
        match &event.kind {
            EventKind::Edit(Edit { replaces: id, .. })
            | EventKind::Redaction(Redaction { redacts: id, .. })
            | EventKind::PollAnswer(PollAnswer { poll: id, .. })
            | EventKind::Reaction(Reaction { reacts_to: id, .. }) => self.event(id).and_then(|(_, named)| self.conversation_of(named)),
            kind => kind.conversation().and_then(Option::as_ref),
        }
    }

    /// Checks every line of a chronicle's text, carrying on past faults so that all of them are reported along with the header
    /// and events that did parse. The rules that span lines run over whatever parsed.
    fn parse(text: &str) -> Parsed {
        let (header_text, event_lines) = split_header(text);
        let header = parse_line(1, header_text, Header::parse);
        let (events, line_faults): (Vec<_>, Vec<_>) = event_lines.map(|(line, text)| parse_event(line, text)).partition(Result::is_ok);
        let (events, rule_faults) = rules::check(header.as_ref().ok(), events.into_iter().filter_map(Result::ok).collect());
        let faults = header
            .as_ref()
            .err()
            .cloned()
            .into_iter()
            .chain(line_faults.into_iter().filter_map(Result::err))
            .chain(rule_faults)
            .collect();
        Parsed {
            header: header.ok(),
            events,
            faults,
        }
    }
}

/// What parsing a chronicle's text yields: the header if it parsed, the events that parsed, and the faults on the lines that
/// didn't or that broke a rule.
struct Parsed {
    header: Option<Header>,
    events: Vec<(usize, Event)>,
    faults: Vec<ChronicleFault>,
}

impl Parsed {
    /// Builds the `Chronicle` when neither parsing nor `more` found a fault; otherwise returns all the faults, sorted by line.
    fn into_chronicle(self, more: Vec<ChronicleFault>) -> Result<Chronicle, Vec<ChronicleFault>> {
        let mut faults: Vec<_> = self.faults.into_iter().chain(more).collect();
        faults.sort_by_key(|f| f.line);
        match self.header {
            Some(header) if faults.is_empty() => Ok(Chronicle {
                header,
                events: self.events,
            }),
            _ => Err(faults),
        }
    }
}

/// Parses one event line, keeping its line number with it.
fn parse_event(line: usize, text: &str) -> Result<(usize, Event), ChronicleFault> {
    parse_line(line, text, |t| Event::parse(line, t)).map(|event| (line, event))
}

/// Refuses every event whose well-shaped asset path names no file in `folder`. A path that breaks the shape rule is a fault the
/// rules already report, and is never looked up on disk.
fn asset_faults(events: &[(usize, Event)], folder: &Path) -> Vec<ChronicleFault> {
    events
        .iter()
        .filter_map(|(line, event)| asset_path(event).map(|path| (*line, path)))
        .filter(|(line, path)| check_shape(*line, path).is_ok())
        .filter_map(|(line, path)| check_exists(line, folder, path).err())
        .collect()
}

/// Splits a chronicle's text into line 1 and the numbered lines after it. A final newline ends the last line; it doesn't start
/// an empty one.
fn split_header(text: &str) -> (&str, impl Iterator<Item = (usize, &str)>) {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let (header, rest) = body.split_once('\n').map_or((body, None), |(header, rest)| (header, Some(rest)));
    (header, (2..).zip(rest.into_iter().flat_map(|rest| rest.split('\n'))))
}

/// Refuses an asset path that names no file, relative to the chronicle's folder.
fn check_exists(line: usize, folder: &Path, path: &str) -> Result<(), ChronicleFault> {
    if folder.join(path).is_file() {
        Ok(())
    } else {
        Err(ChronicleFault::new(line, format!("the asset \"{path}\" does not exist")))
    }
}

/// Refuses an empty line, and parses any other.
fn parse_line<T>(line: usize, text: &str, parse: impl FnOnce(&str) -> Result<T, ChronicleFault>) -> Result<T, ChronicleFault> {
    if text.trim().is_empty() {
        Err(ChronicleFault::new(
            line,
            "the line is empty, but every line must be one JSON object",
        ))
    } else {
        parse(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = r#"{"kinesmith": 1, "title": "T", "started": "2026-12-14T09:12:03Z", "actors": {"ana": {"name": "Ana"}},
        "conversations": {"hq": {"title": "HQ"}}}"#;
    const MARKER: &str = r#"{"t": 0, "kind": "marker", "id": "m0"}"#;
    const MESSAGE: &str = r#"{"t": 1, "kind": "message", "actor": "ana", "text": "Hi"}"#;

    fn example(name: &str) -> String {
        format!("{}/../../examples/{name}", env!("CARGO_MANIFEST_DIR"))
    }

    fn chronicle(lines: &[&str]) -> String {
        lines.iter().map(|line| format!("{}\n", line.replace('\n', ""))).collect()
    }

    fn from_text(text: &str) -> Result<Chronicle, Vec<ChronicleFault>> {
        Chronicle::parse(text).into_chronicle(Vec::new())
    }

    fn fault_lines(text: &str) -> Vec<usize> {
        from_text(text)
            .expect_err("the chronicle was accepted")
            .iter()
            .map(|f| f.line)
            .collect()
    }

    #[test]
    fn loads_ua_1() {
        let chronicle = Chronicle::load(example("ua-1-report/ua-1.chronicle.jsonl")).unwrap().unwrap();
        assert_eq!(chronicle.header().title(), "A report on our standard template");
        assert_eq!(chronicle.events().first().map(|(line, _)| *line), Some(2));
    }

    #[test]
    fn loads_ua_5() {
        let chronicle = Chronicle::load(example("ua-5-meeting/ua-5.chronicle.jsonl")).unwrap().unwrap();
        assert_eq!(chronicle.header().conversations().len(), 3);
    }

    fn id(raw: &str) -> EventId {
        EventId::try_from(raw.to_string()).unwrap()
    }

    #[test]
    fn finds_an_event_by_id_with_its_line() {
        let chronicle = Chronicle::load(example("ua-1-report/ua-1.chronicle.jsonl")).unwrap().unwrap();
        let (line, event) = chronicle.event(&id("turn-1.pdf")).unwrap();
        assert_eq!(line, 13);
        assert!(matches!(event.kind, EventKind::File(_)));
        assert!(chronicle.event(&id("turn-1.pdff")).is_none());
    }

    #[test]
    fn an_event_is_in_its_own_conversation_or_that_of_the_event_it_names() {
        let poll = r#"{"t": 2, "kind": "poll", "id": "p1", "actor": "ana", "question": "Q?", "options": ["Yes", "No"]}"#;
        let answer = r#"{"t": 3, "kind": "poll_answer", "actor": "ana", "poll": "p1", "option": "Yes"}"#;
        let edit = r#"{"t": 4, "kind": "edit", "id": "e1", "replaces": "m1", "text": "Hey"}"#;
        let reaction = r#"{"t": 5, "kind": "reaction", "actor": "ana", "reacts_to": "m1", "emoji": "👀"}"#;
        let message = MESSAGE.replace(r#""kind": "message","#, r#""kind": "message", "id": "m1","#);
        let chronicle = from_text(&chronicle(&[HEADER, MARKER, &message, poll, answer, edit, reaction])).unwrap();
        let conversation = |line: usize| {
            chronicle
                .conversation_of(&chronicle.events()[line - 2].1)
                .map(ConversationId::as_str)
        };
        assert_eq!(
            [2, 3, 5, 6, 7].map(conversation),
            [None, Some("hq"), Some("hq"), Some("hq"), Some("hq")]
        );
    }

    #[test]
    fn keeps_events_in_file_order_with_their_lines() {
        let chronicle = from_text(&chronicle(&[HEADER, MARKER, MESSAGE])).unwrap();
        let lines: Vec<_> = chronicle.events().iter().map(|(line, event)| (*line, event.t.seconds())).collect();
        assert_eq!(lines, [(2, 0.0), (3, 1.0)]);
    }

    #[test]
    fn a_final_newline_is_not_an_empty_line() {
        assert!(from_text(&chronicle(&[HEADER, MARKER])).is_ok());
        assert!(from_text(&chronicle(&[HEADER, MARKER]).replace("}\n", "}\r\n")).is_ok());
    }

    #[test]
    fn reports_faults_on_three_lines() {
        let text = chronicle(&[HEADER, MARKER, "", MESSAGE, "[1, 2]", MESSAGE, r#"{"t": 5, "kind": "dance"}"#]);
        assert_eq!(fault_lines(&text), [3, 5, 7]);
    }

    #[test]
    fn reports_a_bad_event_line_below_a_broken_header() {
        let text = chronicle(&[r#"{"kinesmith": 2}"#, MARKER, "not json"]);
        assert_eq!(fault_lines(&text), [1, 3]);
    }

    #[test]
    fn applies_the_rules_that_span_lines() {
        assert_eq!(fault_lines(&chronicle(&[HEADER, MARKER, MARKER, MESSAGE])), [3]);
    }

    #[test]
    fn reports_a_syntax_fault_and_a_reused_id_together() {
        assert_eq!(fault_lines(&chronicle(&[HEADER, MARKER, "not json", MARKER])), [3, 4]);
    }

    #[test]
    fn reports_a_syntax_fault_and_a_time_going_back_together() {
        let later = MESSAGE.replace(r#""t": 1"#, r#""t": 5"#);
        assert_eq!(fault_lines(&chronicle(&[HEADER, &later, "not json", MESSAGE])), [3, 4]);
    }

    #[test]
    fn reports_a_time_going_back_below_a_broken_header() {
        let later = MESSAGE.replace(r#""t": 1"#, r#""t": 5"#);
        assert_eq!(fault_lines(&chronicle(&[r#"{"kinesmith": 2}"#, &later, MARKER])), [1, 3]);
    }

    #[test]
    fn an_empty_line_is_a_fault() {
        let faults = from_text(&format!("{}\n\n{MARKER}\n", HEADER.replace('\n', ""))).unwrap_err();
        assert_eq!(
            faults,
            [ChronicleFault::new(2, "the line is empty, but every line must be one JSON object")]
        );
    }

    #[test]
    fn an_empty_file_is_a_fault_on_line_1() {
        assert_eq!(fault_lines(""), [1]);
    }

    /// Writes a chronicle with `lines` into a fresh folder holding `assets/a.pdf`, and returns the chronicle's path.
    fn on_disk(name: &str, lines: &[&str]) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("kinesmith-chronicle-{name}-{}", std::process::id()));
        fs::create_dir_all(folder.join("assets")).unwrap();
        fs::write(folder.join("assets/a.pdf"), "").unwrap();
        let path = folder.join("c.chronicle.jsonl");
        fs::write(&path, chronicle(lines)).unwrap();
        path
    }

    fn file_at(path: &str) -> String {
        format!(r#"{{"t": 2, "kind": "file", "actor": "ana", "path": "{path}", "mime": "application/pdf"}}"#)
    }

    #[test]
    fn refuses_each_bad_asset_path_on_its_line() {
        let lines = [
            file_at("assets/a.pdf"),
            file_at("/tmp/a.pdf"),
            file_at("other/a.pdf"),
            file_at("assets/../a.pdf"),
            r#"{"t": 3, "kind": "terminal", "actor": "ana", "path": "assets/missing.cast"}"#.to_string(),
        ];
        let lines: Vec<_> = [HEADER].into_iter().chain(lines.iter().map(String::as_str)).collect();
        let path = on_disk("bad-assets", &lines);
        let faults = Chronicle::load(&path).unwrap().unwrap_err();
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
        assert_eq!(faults.iter().map(|f| f.line).collect::<Vec<_>>(), [3, 4, 5, 6]);
        assert!(faults[3].message.contains("assets/missing.cast"));
    }

    #[test]
    fn reports_a_syntax_fault_and_a_bad_asset_path_together() {
        let bad_asset = file_at("/tmp/a.pdf");
        let path = on_disk("syntax-and-asset", &[HEADER, "not json", &bad_asset]);
        let faults = Chronicle::load(&path).unwrap().unwrap_err();
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
        assert_eq!(faults.iter().map(|f| f.line).collect::<Vec<_>>(), [2, 3]);
        assert!(faults[1].message.contains("/tmp/a.pdf"));
    }

    #[test]
    fn a_missing_file_is_an_io_error() {
        assert!(Chronicle::load(example("no-such.chronicle.jsonl")).is_err());
    }
}
