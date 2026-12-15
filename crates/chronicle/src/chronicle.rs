//! The `Chronicle` aggregate: a header and its events, built only from a file with no faults (spec §3).

use std::{fs, io, path::Path};

use crate::{ChronicleFault, Event, Header};

/// A whole chronicle, valid by construction: its header, and its events in file order, each with its line number.
#[derive(Debug)]
pub struct Chronicle {
    header: Header,
    events: Vec<(usize, Event)>,
}

impl Chronicle {
    /// Reads the chronicle at `path`. The outer `Err` is the file failing to read (missing, or not UTF-8); the inner one holds
    /// every fault in the file, sorted by line.
    pub fn load(path: impl AsRef<Path>) -> io::Result<Result<Self, Vec<ChronicleFault>>> {
        fs::read_to_string(path).map(|text| Self::parse(&text))
    }

    pub fn header(&self) -> &Header {
        &self.header
    }

    /// The events in file order, each with its line number.
    pub fn events(&self) -> &[(usize, Event)] {
        &self.events
    }

    /// Checks every line of a chronicle's text, carrying on past faults so that all of them are reported.
    fn parse(text: &str) -> Result<Self, Vec<ChronicleFault>> {
        let (header_text, event_lines) = split_header(text);
        let mut faults = Vec::new();
        let header = parse_line(1, header_text, Header::parse).map_err(|f| faults.push(f)).ok();
        let events = event_lines
            .filter_map(|(line, text)| {
                parse_line(line, text, |t| Event::parse(line, t))
                    .map(|e| (line, e))
                    .map_err(|f| faults.push(f))
                    .ok()
            })
            .collect();
        faults.sort_by_key(|f| f.line);
        match header {
            Some(header) if faults.is_empty() => Ok(Self { header, events }),
            _ => Err(faults),
        }
    }
}

/// Splits a chronicle's text into line 1 and the numbered lines after it. A final newline ends the last line; it doesn't start
/// an empty one.
fn split_header(text: &str) -> (&str, impl Iterator<Item = (usize, &str)>) {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let (header, rest) = body.split_once('\n').map_or((body, None), |(header, rest)| (header, Some(rest)));
    (header, (2..).zip(rest.into_iter().flat_map(|rest| rest.split('\n'))))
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

    fn fault_lines(text: &str) -> Vec<usize> {
        Chronicle::parse(text)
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

    #[test]
    fn keeps_events_in_file_order_with_their_lines() {
        let chronicle = Chronicle::parse(&chronicle(&[HEADER, MARKER, MESSAGE])).unwrap();
        let lines: Vec<_> = chronicle.events().iter().map(|(line, event)| (*line, event.t)).collect();
        assert_eq!(lines, [(2, 0.0), (3, 1.0)]);
    }

    #[test]
    fn a_final_newline_is_not_an_empty_line() {
        assert!(Chronicle::parse(&chronicle(&[HEADER, MARKER])).is_ok());
        assert!(Chronicle::parse(&chronicle(&[HEADER, MARKER]).replace("}\n", "}\r\n")).is_ok());
    }

    #[test]
    fn reports_faults_on_three_lines() {
        let text = chronicle(&[HEADER, MARKER, "", MESSAGE, "[1, 2]", MARKER, r#"{"t": 5, "kind": "dance"}"#]);
        assert_eq!(fault_lines(&text), [3, 5, 7]);
    }

    #[test]
    fn reports_a_bad_event_line_below_a_broken_header() {
        let text = chronicle(&[r#"{"kinesmith": 2}"#, MARKER, "not json"]);
        assert_eq!(fault_lines(&text), [1, 3]);
    }

    #[test]
    fn an_empty_line_is_a_fault() {
        let faults = Chronicle::parse(&format!("{}\n\n{MARKER}\n", HEADER.replace('\n', ""))).unwrap_err();
        assert_eq!(
            faults,
            [ChronicleFault::new(2, "the line is empty, but every line must be one JSON object")]
        );
    }

    #[test]
    fn an_empty_file_is_a_fault_on_line_1() {
        assert_eq!(fault_lines(""), [1]);
    }

    #[test]
    fn a_missing_file_is_an_io_error() {
        assert!(Chronicle::load(example("no-such.chronicle.jsonl")).is_err());
    }
}
