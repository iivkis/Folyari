//! Reusable terminal UI components. No application-specific state lives here.

mod button;
mod field;
mod focus;
mod theme;

pub use button::Button;
pub use field::Field;
pub use focus::Focus;
pub use theme::{Theme, Tone};
pub use ratatui::layout::Rect;

/// A centered rectangle clipped to the available size.
pub fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect::new(area.x + (area.width - width) / 2, area.y + (area.height - height) / 2, width, height)
}

pub fn hit(area: Rect, column: u16, row: u16) -> bool {
    column >= area.x && column < area.right() && row >= area.y && row < area.bottom()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind, Screen};
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn focus_cycles_both_directions() {
        let mut focus = Focus::new(3);
        assert!(focus.handle(Event::Key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))));
        assert_eq!(focus.index(), 1);
        assert!(focus.handle(Event::Key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT))));
        assert_eq!(focus.index(), 0);
        focus.handle(Event::Key(KeyEvent::new(KeyCode::Tab, KeyModifiers::SHIFT)));
        assert_eq!(focus.index(), 2);
        focus.handle(Event::Key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)));
        assert_eq!(focus.index(), 0);
        focus.select(2);
        focus.select(99);
        assert_eq!(focus.index(), 2);
    }

    #[test]
    fn field_edits_and_masks_without_exposing_plaintext() {
        let mut field = Field::new(true, 4);
        for c in ['a', 'é', '界', 'd', 'e'] {
            field.handle(Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)));
        }
        assert_eq!(field.value(), "aé界d");
        assert_eq!(field.display(8), "****");
        field.handle(Event::Key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE)));
        assert_eq!(field.value(), "aé界");
        field.clear();
        assert_eq!(field.value(), "");
        let mut plain = Field::new(false, 8);
        for c in ['a', '界', 'b'] {
            plain.handle(Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)));
        }
        assert_eq!(plain.display(3), "界b");
        assert_eq!(plain.display(1), "b");
    }

    #[test]
    fn button_and_bounds_use_half_open_coordinates() {
        let area = Rect::new(3, 4, 5, 1);
        let button = Button::new("Go");
        let click = |column| Event::Mouse(MouseEvent { kind: MouseEventKind::Down(MouseButton::Left), column, row: 4, modifiers: KeyModifiers::NONE });
        assert!(button.activated(click(3), area, false));
        assert!(!button.activated(click(8), area, false));
        assert!(button.activated(Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)), area, true));
        assert!(!button.activated(Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)), area, false));
        assert_eq!(centered(Rect::new(0, 0, 1, 1), 44, 16), Rect::new(0, 0, 1, 1));
    }

    #[test]
    fn rendered_buffer_masks_secret_and_marks_focus() -> std::io::Result<()> {
        let mut terminal = Terminal::new(TestBackend::new(28, 8))?;
        let theme = Theme::default();
        let mut field = Field::new(true, 32);
        for c in "hidden".chars() {
            field.handle(Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)));
        }
        terminal.draw(|frame| {
            let mut screen = Screen::new(frame);
            screen.panel(Rect::new(0, 0, 28, 8), "Panel", &theme);
            screen.field(Rect::new(2, 2, 24, 1), &field, true, &theme);
            screen.button(Rect::new(2, 4, 24, 1), &Button::new("Go"), false, &theme);
            screen.label(Rect::new(2, 6, 24, 1), "Denied", Tone::Error, &theme);
        })?;
        let buffer = terminal.backend().buffer();
        let row = |y| (0..28).map(|x| buffer[(x, y)].symbol()).collect::<String>();
        assert!(row(2).contains("******"));
        assert!(!row(2).contains("hidden"));
        assert_eq!(buffer[(2, 2)].bg, theme.focus_background());
        assert!(row(4).contains("Go"));
        assert!(row(6).contains("Denied"));
        Ok(())
    }
}
