use ratatui::style::{Color, Modifier, Style};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Normal,
    Muted,
    Accent,
    Focused,
    Success,
    Error,
}

/// Shared semantic palette. Callers choose a tone rather than backend styles.
pub struct Theme {
    background: Color,
    foreground: Color,
    muted: Color,
    accent: Color,
    success: Color,
    error: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self { background: Color::Black, foreground: Color::White, muted: Color::Gray,
            accent: Color::Cyan, success: Color::Green, error: Color::Red }
    }
}

impl Theme {
    /// Accent shared by UI focus and selected graphical objects.
    pub fn accent_color(&self) -> Color { self.accent }

    pub(crate) fn style(&self, tone: Tone) -> Style {
        let base = Style::default().bg(self.background);
        match tone {
            Tone::Normal => base.fg(self.foreground),
            Tone::Muted => base.fg(self.muted),
            Tone::Accent => base.fg(self.accent).add_modifier(Modifier::BOLD),
            Tone::Focused => base.fg(self.background).bg(self.accent).add_modifier(Modifier::BOLD),
            Tone::Success => base.fg(self.success).add_modifier(Modifier::BOLD),
            Tone::Error => base.fg(self.error).add_modifier(Modifier::BOLD),
        }
    }

    #[cfg(test)]
    pub(crate) fn focus_background(&self) -> Color { self.accent }
}
