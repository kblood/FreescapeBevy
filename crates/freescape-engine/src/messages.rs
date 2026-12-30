//! The message line: one text at a time, in the order the rules gave them.

use freescape_data::rules::message;
use std::collections::VecDeque;

/// How a text behaves next to others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Must be read: stays until there was time for that.
    Story,
    /// The state of a switch, such as the gait. Only the latest one matters.
    Notice,
    /// "No effect" and "out of reach": shown only when nothing else is.
    Hint,
}

#[derive(Clone, Debug)]
struct Line {
    text: String,
    kind: Kind,
    shown: f32,
}

impl Line {
    /// Seconds this text stays when nothing waits, and when something does.
    fn seconds(&self) -> (f32, f32) {
        let n = self.text.chars().count() as f32;
        match self.kind {
            Kind::Story => ((3.0 + 0.07 * n).min(20.0), 1.0 + 0.045 * n),
            Kind::Notice => (1.5 + 0.03 * n, 0.8),
            Kind::Hint => (1.5, 0.0),
        }
    }
}

/// Texts that can wait. The game has fewer than this many different ones on any path, and a text
/// that is already waiting is not queued again.
const MAX_WAITING: usize = 32;

#[derive(Clone, Debug, Default)]
pub struct Messages {
    now: Option<Line>,
    waiting: VecDeque<Line>,
    /// The game has ended: the last text stays.
    ended: bool,
}

impl Messages {
    /// The text to show, empty for none.
    pub fn text(&self) -> &str {
        self.now.as_ref().map_or("", |l| &l.text)
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// A message of the rules by its number.
    pub fn kind_of(index: u8) -> Kind {
        match index {
            message::NO_EFFECT | message::OUT_OF_REACH => Kind::Hint,
            message::CRAWL | message::WALK | message::RUN => Kind::Notice,
            _ => Kind::Story,
        }
    }

    pub fn push(&mut self, text: &str, kind: Kind) {
        let line = Line { text: text.to_string(), kind, shown: 0.0 };
        if text.trim().is_empty() {
            return;
        }
        match kind {
            Kind::Hint => {
                if self.now.as_ref().is_none_or(|l| l.kind == Kind::Hint) {
                    self.now = Some(line);
                }
                return;
            }
            Kind::Notice => self.waiting.retain(|l| l.kind != Kind::Notice),
            Kind::Story => {}
        }
        match &mut self.now {
            Some(now) if now.text == line.text => {
                if self.waiting.is_empty() {
                    now.shown = 0.0;
                }
            }
            Some(now) if now.kind == Kind::Story || (now.kind, kind) == (Kind::Notice, Kind::Story) => {
                if self.waiting.iter().all(|l| l.text != line.text) {
                    if self.waiting.len() == MAX_WAITING {
                        self.waiting.pop_front();
                    }
                    self.waiting.push_back(line);
                }
            }
            now => *now = Some(line),
        }
    }

    /// The text of the end comes last and stays.
    pub fn push_last(&mut self, text: &str) {
        self.push(text, Kind::Story);
        self.ended = true;
    }

    pub fn tick(&mut self, seconds: f32) {
        let Some(now) = &mut self.now else { return };
        now.shown += seconds;
        let (full, least) = now.seconds();
        if now.shown >= if self.waiting.is_empty() { full } else { least } {
            if !(self.ended && self.waiting.is_empty()) {
                self.now = self.waiting.pop_front();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything shown over a long time, with the seconds each text was up.
    fn watch(m: &mut Messages) -> Vec<(String, f32)> {
        let mut seen: Vec<(String, f32)> = Vec::new();
        for _ in 0..60 * 600 {
            if m.text().is_empty() {
                break;
            }
            match seen.last_mut() {
                Some((text, t)) if text == m.text() => *t += 1.0 / 60.0,
                _ => seen.push((m.text().to_string(), 1.0 / 60.0)),
            }
            m.tick(1.0 / 60.0);
        }
        seen
    }

    #[test]
    fn every_message_is_shown_in_order_for_long_enough() {
        let mut m = Messages::default();
        let texts: Vec<String> = (0..12).map(|i| format!("message number {i}")).collect();
        for t in &texts {
            m.push(t, Kind::Story);
        }
        let seen = watch(&mut m);
        assert_eq!(seen.iter().map(|s| &s.0).collect::<Vec<_>>(), texts.iter().collect::<Vec<_>>());
        assert!(seen.iter().all(|s| s.1 > 1.5), "{seen:?}");
    }

    #[test]
    fn hints_never_cover_a_message() {
        let mut m = Messages::default();
        m.push("NO EFFECT", Kind::Hint);
        assert_eq!(m.text(), "NO EFFECT");
        m.push("A LARGE KEY", Kind::Story);
        assert_eq!(m.text(), "A LARGE KEY", "a message replaces a hint at once");
        m.push("OUT OF REACH", Kind::Hint);
        let seen = watch(&mut m);
        assert_eq!(seen.len(), 1, "{seen:?}");
    }

    #[test]
    fn only_the_latest_gait_is_told() {
        let mut m = Messages::default();
        m.push("A RIDDLE", Kind::Story);
        for t in ["CRAWL", "WALK", "RUN"] {
            m.push(t, Kind::Notice);
        }
        let seen: Vec<String> = watch(&mut m).into_iter().map(|s| s.0).collect();
        assert_eq!(seen, ["A RIDDLE", "RUN"]);
    }

    #[test]
    fn nothing_grows_without_limit() {
        let mut m = Messages::default();
        for i in 0..10_000 {
            m.push("NOT ENOUGH ROOM", Kind::Story);
            m.push(&format!("text {i}"), Kind::Story);
        }
        assert!(m.waiting.len() <= MAX_WAITING);
        let mut m = Messages::default();
        for _ in 0..10_000 {
            m.push("NOT ENOUGH ROOM", Kind::Story);
        }
        assert!(m.waiting.is_empty());
    }

    #[test]
    fn the_end_stays() {
        let mut m = Messages::default();
        m.push("GLUG GLUG GLUG", Kind::Story);
        m.push_last("THE END");
        for _ in 0..100 {
            m.tick(1.0);
        }
        assert_eq!(m.text(), "THE END");
    }
}
