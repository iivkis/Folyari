//! Public input events routed by the runtime. Backend polling remains private.

pub use crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

/// Input supported by the current engine milestone. Coordinates are zero-based
/// terminal cells. Resize dimensions are in cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Key(KeyEvent),
    Mouse(MouseEvent),
    Resize { width: u16, height: u16 },
}

impl Event {
    /// Returns true for a pressed or repeating key, never for a key release.
    pub fn is_key(&self, code: KeyCode) -> bool {
        matches!(self, Self::Key(key) if key.code == code && key.kind != KeyEventKind::Release)
    }

    pub(crate) fn from_terminal(event: crossterm::event::Event) -> Option<Self> {
        use crossterm::event::Event as TerminalEvent;
        match event {
            TerminalEvent::Key(key) => Some(Self::Key(key)),
            TerminalEvent::Mouse(mouse) => Some(Self::Mouse(mouse)),
            TerminalEvent::Resize(width, height) => Some(Self::Resize { width, height }),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::Event as TerminalEvent;

    #[test]
    fn maps_keyboard_with_modifiers_and_release() {
        let key = KeyEvent::new_with_kind(KeyCode::Char('a'), KeyModifiers::CONTROL, KeyEventKind::Release);
        let event = Event::from_terminal(TerminalEvent::Key(key)).unwrap();
        assert_eq!(event, Event::Key(key));
        assert!(!event.is_key(KeyCode::Char('a')));
        let press = Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(press.is_key(KeyCode::Enter));
    }

    #[test]
    fn maps_mouse_and_resize_without_losing_coordinates() {
        let mouse = MouseEvent { kind: MouseEventKind::Down(MouseButton::Left), column: 7, row: 3, modifiers: KeyModifiers::SHIFT };
        assert_eq!(Event::from_terminal(TerminalEvent::Mouse(mouse)), Some(Event::Mouse(mouse)));
        assert_eq!(Event::from_terminal(TerminalEvent::Resize(42, 12)), Some(Event::Resize { width: 42, height: 12 }));
        assert_eq!(Event::from_terminal(TerminalEvent::FocusLost), None);
    }
}
