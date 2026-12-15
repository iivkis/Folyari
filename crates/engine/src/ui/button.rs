use crate::{Event, KeyCode, KeyEventKind, MouseButton, MouseEventKind};
use super::{Rect, hit};

pub struct Button<'a> {
    label: &'a str,
}

impl<'a> Button<'a> {
    pub const fn new(label: &'a str) -> Self { Self { label } }
    pub fn label(&self) -> &str { self.label }

    pub fn activated(&self, event: Event, area: Rect, focused: bool) -> bool {
        match event {
            Event::Key(key) => focused && key.kind == KeyEventKind::Press && key.code == KeyCode::Enter,
            Event::Mouse(mouse) => mouse.kind == MouseEventKind::Down(MouseButton::Left)
                && hit(area, mouse.column, mouse.row),
            _ => false,
        }
    }
}
