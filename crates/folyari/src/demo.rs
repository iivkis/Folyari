//! Minimal scenes exercising the public engine API, not the Login or Atlas.
use std::io;

use engine::{Event, KeyCode, MouseButton, MouseEventKind, Scene, Screen, Transition};

pub struct Home;

impl Scene for Home {
    fn event(&mut self, event: Event) -> io::Result<Transition> {
        if event.is_key(KeyCode::Esc) {
            return Ok(Transition::Exit);
        }
        if event.is_key(KeyCode::Enter)
            || matches!(event, Event::Mouse(mouse) if mouse.kind == MouseEventKind::Down(MouseButton::Left))
        {
            return Ok(Transition::Switch(Box::new(Details::default())));
        }
        Ok(Transition::Stay)
    }

    fn render(&self, screen: &mut Screen<'_, '_>) {
        let (width, height) = screen.size();
        screen.text(&format!("FOLYARI\nHOME\nEngine v{}\nWindow {width}x{height}\nEnter / left click - Details\nEsc - Exit", env!("CARGO_PKG_VERSION")));
    }
}

#[derive(Default)]
struct Details {
    last_resize: Option<(u16, u16)>,
}

impl Scene for Details {
    fn event(&mut self, event: Event) -> io::Result<Transition> {
        if event.is_key(KeyCode::Esc) {
            return Ok(Transition::Switch(Box::new(Home)));
        }
        if let Event::Resize { width, height } = event {
            self.last_resize = Some((width, height));
        }
        Ok(Transition::Stay)
    }

    fn render(&self, screen: &mut Screen<'_, '_>) {
        let (width, height) = screen.size();
        let status = self.last_resize.map_or_else(String::new, |(w,h)| format!("\nRESIZE {w}x{h}"));
        screen.text(&format!("FOLYARI\nDETAILS\nWindow {width}x{height}\nEsc - Home{status}"));
    }
}
