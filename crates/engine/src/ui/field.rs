use ratatui::text::Line;
use crate::{Event, KeyCode, KeyEventKind, KeyModifiers};

/// A bounded single-line field. Masking is a presentation feature, not encryption.
/// No Debug implementation is provided to avoid accidental plaintext logging.
pub struct Field {
    value: String,
    masked: bool,
    max_chars: usize,
}

impl Field {
    pub fn new(masked: bool, max_chars: usize) -> Self {
        Self { value: String::new(), masked, max_chars }
    }

    pub fn value(&self) -> &str { &self.value }

    pub fn clear(&mut self) { self.value.clear(); }

    /// Append printable characters or remove the last Unicode scalar.
    pub fn handle(&mut self, event: Event) -> bool {
        let Event::Key(key) = event else { return false; };
        if key.kind == KeyEventKind::Release { return false; }
        match key.code {
            KeyCode::Backspace => { self.value.pop(); true }
            KeyCode::Char(c) if !c.is_control() && !key.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER) => {
                if self.value.chars().count() < self.max_chars {
                    self.value.push(c);
                }
                true
            }
            _ => false,
        }
    }

    /// Return only the visible suffix, measured in terminal columns.
    pub(crate) fn display(&self, width: u16) -> String {
        if self.masked {
            return "*".repeat(self.value.chars().count().min(usize::from(width)));
        }
        let mut start = 0;
        while Line::raw(&self.value[start..]).width() > usize::from(width) {
            let Some(ch) = self.value[start..].chars().next() else { break; };
            start += ch.len_utf8();
        }
        self.value[start..].to_owned()
    }
}
