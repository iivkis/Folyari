use crate::{Event, KeyCode, KeyEventKind, KeyModifiers};

/// Focus for an ordered set of controls.
pub struct Focus {
    index: usize,
    count: usize,
}

impl Focus {
    pub fn new(count: usize) -> Self {
        Self { index: 0, count: count.max(1) }
    }
    pub fn index(&self) -> usize { self.index }
    pub fn select(&mut self, index: usize) {
        if index < self.count { self.index = index; }
    }
    pub fn handle(&mut self, event: Event) -> bool {
        let Event::Key(key) = event else { return false; };
        if key.kind == KeyEventKind::Release { return false; }
        match key.code {
            KeyCode::BackTab => self.previous(),
            KeyCode::Tab if key.modifiers.contains(KeyModifiers::SHIFT) => self.previous(),
            KeyCode::Tab => self.index = (self.index + 1) % self.count,
            _ => return false,
        }
        true
    }
    fn previous(&mut self) {
        self.index = if self.index == 0 { self.count - 1 } else { self.index - 1 };
    }
}
