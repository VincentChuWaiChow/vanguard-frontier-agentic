//! The output the screen keeps (record task-6.6 D-8): the newest lines the
//! engine delivered, under a fixed number of lines and bytes. What it no
//! longer shows is counted, never silently gone.

use std::collections::VecDeque;

use vfa_engine::security::sanitize::sanitize_line;

/// The most lines kept.
pub const TAIL_LINES: usize = 200;
/// The most text kept, in bytes.
pub const TAIL_BYTES: usize = 128 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Out,
    Err,
}

impl Stream {
    pub fn word(self) -> &'static str {
        match self {
            Self::Out => "out",
            Self::Err => "err",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub stream: Stream,
    /// One line, as the engine redacted it, without control characters.
    pub text: String,
    /// The engine cut this line short.
    pub truncated: bool,
}

#[derive(Debug, Default)]
pub struct Tail {
    lines: VecDeque<Line>,
    bytes: usize,
    forgotten: u64,
}

impl Tail {
    /// Take one delivered line and forget the oldest ones over the bounds.
    pub fn push(&mut self, stream: Stream, text: &str, truncated: bool) {
        // The engine keeps tabs on purpose. A space keeps the columns apart;
        // the sanitizer's mark would read as bytes that were no text.
        let text = sanitize_line(&text.replace('\t', "    "));
        self.bytes += text.len();
        self.lines.push_back(Line {
            stream,
            text,
            truncated,
        });
        while self.lines.len() > TAIL_LINES || (self.bytes > TAIL_BYTES && self.lines.len() > 1) {
            if let Some(line) = self.lines.pop_front() {
                self.bytes -= line.text.len();
                self.forgotten += 1;
            }
        }
    }

    pub fn lines(&self) -> impl Iterator<Item = &Line> {
        self.lines.iter()
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// Delivered lines that are no longer kept.
    pub fn forgotten(&self) -> u64 {
        self.forgotten
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_oldest_lines_are_forgotten_and_counted() {
        let mut tail = Tail::default();
        for number in 0..TAIL_LINES + 3 {
            tail.push(Stream::Out, &format!("line {number}"), false);
        }
        assert_eq!(tail.len(), TAIL_LINES);
        assert_eq!(tail.forgotten(), 3);
        assert_eq!(tail.lines().next().unwrap().text, "line 3");
    }

    #[test]
    fn the_byte_bound_holds_and_the_newest_line_is_kept() {
        let mut tail = Tail::default();
        let long = "x".repeat(TAIL_BYTES / 2 + 1);
        tail.push(Stream::Out, &long, false);
        tail.push(Stream::Err, &long, true);
        assert_eq!(tail.len(), 1, "two such lines are over the bound");
        assert_eq!(tail.forgotten(), 1);
        let kept = tail.lines().next().unwrap();
        assert_eq!((kept.stream, kept.truncated), (Stream::Err, true));
    }

    #[test]
    fn a_line_cannot_carry_control_characters() {
        let mut tail = Tail::default();
        tail.push(Stream::Out, "a\u{1b}[31mred\rb\u{202e}c", false);
        let text = &tail.lines().next().unwrap().text;
        assert!(!text.contains(['\u{1b}', '\r', '\u{202e}']), "{text:?}");
    }

    #[test]
    fn a_tab_reads_as_space_and_not_as_undecodable_bytes() {
        let mut tail = Tail::default();
        tail.push(Stream::Out, "ok\tpkg/a\t0.012s", false);
        assert_eq!(tail.lines().next().unwrap().text, "ok    pkg/a    0.012s");
    }
}
