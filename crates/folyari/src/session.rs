//! Minimal post-login destination until Stellar Atlas is implemented.
use std::io;
use engine::{Event, KeyCode, Scene, Screen, Transition, ui::{Rect, Theme, Tone, centered}};
use crate::login::Login;

#[derive(Default)]
pub struct Session {
    theme: Theme,
    last_resize: Option<(u16, u16)>,
}

impl Scene for Session {
    fn event(&mut self, event: Event) -> io::Result<Transition> {
        if event.is_key(KeyCode::Esc) { return Ok(Transition::Switch(Box::new(Login::default()))); }
        if let Event::Resize { width, height } = event { self.last_resize = Some((width, height)); }
        Ok(Transition::Stay)
    }

    fn render(&self, screen: &mut Screen<'_, '_>) {
        let area = screen.area();
        if area.width < 34 || area.height < 16 {
            screen.text("Window too small\nEsc - Login");
            return;
        }
        let panel = centered(area, 44, 16);
        let row = |offset| Rect::new(panel.x + 2, panel.y + offset, panel.width - 4, 1);
        screen.panel(panel, "FOLYARI", &self.theme);
        screen.label(row(1), "SESSION", Tone::Accent, &self.theme);
        screen.label(row(3), "Access Granted", Tone::Success, &self.theme);
        screen.label(row(5), "Stellar Atlas - future milestone", Tone::Muted, &self.theme);
        if let Some((w,h)) = self.last_resize {
            screen.label(row(7), &format!("RESIZE={w}x{h}"), Tone::Normal, &self.theme);
        }
        screen.label(row(13), "Esc - Login", Tone::Muted, &self.theme);
    }
}
