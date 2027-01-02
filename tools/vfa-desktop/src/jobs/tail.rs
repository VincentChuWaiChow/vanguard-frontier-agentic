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

impl Line {
    /// `text` as the screen shows it.
    pub fn new(stream: Stream, text: &str, truncated: bool) -> Self {
        // The engine keeps tabs on purpose. A space keeps the columns apart;
        // the sanitizer's mark would read as bytes that were no text.
        Self {
            stream,
            text: sanitize_line(&text.replace('\t', "    ")),
            truncated,
        }
    }
}

/// How much of one stream is here, and how many of its lines went.
#[derive(Debug, Default, Clone, Copy)]
struct Share {
    lines: usize,
    bytes: usize,
    forgotten: u64,
}

/// The newest of some lines, under both bounds, and how many went. A quarter
/// of each bound is every stream's own: one that prints much cannot push out
/// the last lines of the other, such as the error a step ends with.
#[derive(Debug, Default)]
pub struct Newest {
    lines: VecDeque<Line>,
    /// By [`Stream`].
    shares: [Share; 2],
}

impl Newest {
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    fn forgotten(&self) -> u64 {
        self.shares.iter().map(|share| share.forgotten).sum()
    }

    /// How many lines came in all.
    pub fn taken(&self) -> u64 {
        self.lines.len() as u64 + self.forgotten()
    }

    /// Add lines that came after these. Where some of a stream between the
    /// two are gone, so are these of that stream: what is kept of each stream
    /// is one unbroken piece of it.
    pub fn join(&mut self, later: Newest) {
        for stream in [Stream::Out, Stream::Err] {
            let gone = later.shares[stream as usize].forgotten;
            if gone > 0 {
                self.lines.retain(|line| line.stream != stream);
                let share = &mut self.shares[stream as usize];
                *share = Share {
                    forgotten: share.forgotten + share.lines as u64 + gone,
                    ..Share::default()
                };
            }
        }
        for line in later.lines {
            self.push(line);
        }
    }

    pub fn push(&mut self, line: Line) {
        let share = &mut self.shares[line.stream as usize];
        share.lines += 1;
        share.bytes += line.text.len();
        self.lines.push_back(line);
        loop {
            let many = self.lines.len() > TAIL_LINES;
            let bytes: usize = self.shares.iter().map(|share| share.bytes).sum();
            if !many && (bytes <= TAIL_BYTES || self.lines.len() == 1) {
                return;
            }
            // The oldest line of a stream that has more than its own part,
            // never the line that just came.
            let over = |line: &Line| {
                let share = self.shares[line.stream as usize];
                if many {
                    share.lines > TAIL_LINES / 4
                } else {
                    share.bytes > TAIL_BYTES / 4
                }
            };
            let older = self.lines.len() - 1;
            let victim = self.lines.iter().take(older).position(over).unwrap_or(0);
            if let Some(line) = self.lines.remove(victim) {
                let share = &mut self.shares[line.stream as usize];
                share.lines -= 1;
                share.bytes -= line.text.len();
                share.forgotten += 1;
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct Tail {
    shown: Newest,
    /// The operator reads the shown lines: they stay as they are, and the
    /// ones that arrive wait, under the same bounds.
    held: bool,
    waiting: Newest,
}

impl Tail {
    /// Take delivered lines over, and forget the oldest ones over the bounds.
    pub fn take_over(&mut self, mut newest: Newest) {
        for line in &mut newest.lines {
            *line = Line::new(line.stream, &line.text, line.truncated);
        }
        if self.held {
            self.waiting.join(newest);
        } else {
            self.shown.join(newest);
        }
    }

    #[cfg(test)]
    fn push(&mut self, line: Line) {
        let mut newest = Newest::default();
        newest.push(line);
        self.take_over(newest);
    }

    /// Keep the shown lines as they are, or let the waiting ones join them.
    /// Returns whether any did.
    pub fn hold(&mut self, held: bool) -> bool {
        self.held = held;
        if held || self.waiting.lines.is_empty() {
            return false;
        }
        self.shown.join(std::mem::take(&mut self.waiting));
        true
    }

    pub fn lines(&self) -> impl Iterator<Item = &Line> {
        self.shown.lines.iter()
    }

    pub fn len(&self) -> usize {
        self.shown.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.shown.lines.is_empty()
    }

    /// Delivered lines before the shown ones that are no longer kept.
    pub fn forgotten(&self) -> u64 {
        self.shown.forgotten()
    }

    /// Lines delivered since the shown ones are held.
    pub fn newer(&self) -> u64 {
        self.waiting.taken()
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
            tail.push(Line::new(Stream::Out, &format!("line {number}"), false));
        }
        assert_eq!(tail.len(), TAIL_LINES);
        assert_eq!(tail.forgotten(), 3);
        assert_eq!(tail.lines().next().unwrap().text, "line 3");
    }

    #[test]
    fn a_stream_that_prints_much_leaves_the_last_lines_of_the_other() {
        let line = |stream, text: &str| Line::new(stream, text, false);
        let shown = |tail: &Tail, stream| {
            let lines = tail.lines().filter(|line| line.stream == stream);
            lines.map(|line| line.text.clone()).collect::<Vec<_>>()
        };
        let mut tail = Tail::default();
        // The error was read before much of the output printed ahead of it.
        tail.push(line(Stream::Out, "first"));
        tail.push(line(Stream::Err, "error: it failed"));
        let mut flood = Newest::default();
        for number in 0..500 {
            flood.push(line(Stream::Out, &format!("line {number}")));
        }
        tail.take_over(flood);
        assert_eq!(shown(&tail, Stream::Err), ["error: it failed"]);
        let out = shown(&tail, Stream::Out);
        // One unbroken piece of that stream: its newest lines.
        assert_eq!((out.len(), out[0].as_str()), (TAIL_LINES - 1, "line 301"));
        assert_eq!((tail.len(), tail.forgotten()), (TAIL_LINES, 302));

        // The bytes are shared the same way.
        let long = "x".repeat(TAIL_BYTES / 3);
        for _ in 0..4 {
            tail.push(line(Stream::Out, &long));
        }
        assert_eq!(shown(&tail, Stream::Err), ["error: it failed"]);

        // No more than its own part: old errors give way to new output.
        tail.clear();
        for number in 0..TAIL_LINES {
            tail.push(line(Stream::Err, &format!("error {number}")));
        }
        for number in 0..TAIL_LINES {
            tail.push(line(Stream::Out, &format!("line {number}")));
        }
        let err = shown(&tail, Stream::Err);
        assert_eq!((err.len(), err[0].as_str()), (TAIL_LINES / 4, "error 150"));
        assert_eq!(tail.forgotten(), TAIL_LINES as u64);
    }

    #[test]
    fn the_byte_bound_holds_and_the_newest_line_is_kept() {
        let mut tail = Tail::default();
        let long = "x".repeat(TAIL_BYTES / 2 + 1);
        tail.push(Line::new(Stream::Out, &long, false));
        tail.push(Line::new(Stream::Err, &long, true));
        assert_eq!(tail.len(), 1, "two such lines are over the bound");
        assert_eq!(tail.forgotten(), 1);
        let kept = tail.lines().next().unwrap();
        assert_eq!((kept.stream, kept.truncated), (Stream::Err, true));
    }

    #[test]
    fn held_lines_stay_and_newer_ones_join_later() {
        let mut tail = Tail::default();
        let mut number = 0;
        let mut push = |tail: &mut Tail, count: usize| {
            for _ in 0..count {
                tail.push(Line::new(Stream::Out, &format!("line {number}"), false));
                number += 1;
            }
        };
        let first = |tail: &Tail| tail.lines().next().unwrap().text.clone();
        push(&mut tail, TAIL_LINES);
        assert!(!tail.hold(true));
        push(&mut tail, 5);
        assert_eq!((first(&tail).as_str(), tail.newer()), ("line 0", 5));
        assert!(tail.hold(false));
        assert_eq!((first(&tail).as_str(), tail.newer()), ("line 5", 0));
        assert_eq!((tail.len(), tail.forgotten()), (TAIL_LINES, 5));
        assert!(!tail.hold(false), "nothing waited");

        // More than the bound arrives meanwhile: no gap inside what is shown,
        // and every line that is not shown is counted.
        tail.clear();
        push(&mut tail, 3);
        tail.hold(true);
        push(&mut tail, TAIL_LINES + 7);
        assert_eq!((tail.len(), tail.newer()), (3, TAIL_LINES as u64 + 7));
        assert!(tail.hold(false));
        assert_eq!((tail.len(), tail.forgotten()), (TAIL_LINES, 10));
        assert_eq!(first(&tail), "line 215");
    }

    #[test]
    fn a_line_cannot_carry_control_characters() {
        let mut tail = Tail::default();
        tail.push(Line::new(Stream::Out, "a\u{1b}[31mred\rb\u{202e}c", false));
        let text = &tail.lines().next().unwrap().text;
        assert!(!text.contains(['\u{1b}', '\r', '\u{202e}']), "{text:?}");
    }

    #[test]
    fn a_tab_reads_as_space_and_not_as_undecodable_bytes() {
        let mut tail = Tail::default();
        tail.push(Line::new(Stream::Out, "ok\tpkg/a\t0.012s", false));
        assert_eq!(tail.lines().next().unwrap().text, "ok    pkg/a    0.012s");
    }
}
