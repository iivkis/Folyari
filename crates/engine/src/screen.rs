use ratatui::{Frame, widgets::{Paragraph, Wrap}};

/// A frame-scoped rendering surface. The game never owns a terminal backend.
pub struct Screen<'frame, 'buffer> {
    frame: &'frame mut Frame<'buffer>,
}

impl<'frame, 'buffer> Screen<'frame, 'buffer> {
    pub(crate) fn new(frame: &'frame mut Frame<'buffer>) -> Self {
        Self { frame }
    }

    /// The current drawable dimensions in terminal cells.
    pub fn size(&self) -> (u16, u16) {
        let area = self.frame.area();
        (area.width, area.height)
    }

    /// Render text within the current frame. The runtime owns presentation.
    pub fn text(&mut self, text: &str) {
        self.frame.render_widget(
            Paragraph::new(text).wrap(Wrap { trim: false }),
            self.frame.area(),
        );
    }
}
