use ratatui::{Frame, widgets::{Paragraph, Wrap, Block, Borders, Clear}, layout::Alignment};

use crate::render::Canvas;
use crate::ui::{Button, Field, Rect, Theme, Tone};

/// A frame-scoped rendering surface. The game never owns a terminal backend.
pub struct Screen<'frame, 'buffer> {
    frame: &'frame mut Frame<'buffer>,
}

impl<'frame, 'buffer> Screen<'frame, 'buffer> {
    pub(crate) fn new(frame: &'frame mut Frame<'buffer>) -> Self {
        Self { frame }
    }

    pub fn size(&self) -> (u16, u16) {
        let area = self.frame.area();
        (area.width, area.height)
    }

    pub fn area(&self) -> Rect {
        self.frame.area()
    }

    pub fn text(&mut self, text: &str) {
        self.frame.render_widget(
            Paragraph::new(text).wrap(Wrap { trim: false }),
            self.frame.area(),
        );
    }

    /// Draw procedural graphics before overlaying the UI.
    pub fn canvas(&mut self, area: Rect, canvas: &Canvas) {
        let area = self.frame.area().intersection(area);
        canvas.render(self.frame, area);
    }

    pub fn panel(&mut self, area: Rect, title: &str, theme: &Theme) {
        let area = self.frame.area().intersection(area);
        self.frame.render_widget(Clear, area);
        self.frame.render_widget(Block::default().borders(Borders::ALL).title(title)
            .style(theme.style(Tone::Normal)).border_style(theme.style(Tone::Muted)), area);
    }

    pub fn label(&mut self, area: Rect, text: &str, tone: Tone, theme: &Theme) {
        let area = self.frame.area().intersection(area);
        self.frame.render_widget(Paragraph::new(text).style(theme.style(tone)), area);
    }

    pub fn field(&mut self, area: Rect, field: &Field, focused: bool, theme: &Theme) {
        let area = self.frame.area().intersection(area);
        let text = field.display(area.width);
        self.label(area, &text, if focused { Tone::Focused } else { Tone::Normal }, theme);
    }

    pub fn button(&mut self, area: Rect, button: &Button, focused: bool, theme: &Theme) {
        let area = self.frame.area().intersection(area);
        self.frame.render_widget(Paragraph::new(button.label()).alignment(Alignment::Center)
            .style(theme.style(if focused { Tone::Focused } else { Tone::Accent })), area);
    }
}
