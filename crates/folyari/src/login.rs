//! Local demonstration login. This is not an authentication system.
use std::{cell::Cell, io, time::Duration};
use engine::time::Clock;
use engine::{Event, KeyCode, KeyEventKind, MouseButton, MouseEventKind, Scene, Screen, Transition,
    ui::{Button, Field, Focus, Rect, Theme, Tone, centered, hit}};

use crate::{atlas::Atlas, stars};

const SUBMIT: Button<'static> = Button::new("Initialize Session");

struct Layout { panel: Rect, operator: Rect, key: Rect, button: Rect }

impl Layout {
    fn new(area: Rect) -> Option<Self> {
        if area.width < 34 || area.height < 16 { return None; }
        let panel = centered(area, 44, 16);
        let row = |offset| Rect::new(panel.x + 2, panel.y + offset, panel.width - 4, 1);
        Some(Self { panel, operator: row(3), key: row(6), button: row(9) })
    }

    fn row(&self, offset: u16) -> Rect {
        Rect::new(self.panel.x + 2, self.panel.y + offset, self.panel.width - 4, 1)
    }
}

pub struct Login {
    operator: Field,
    key: Field,
    focus: Focus,
    denied: bool,
    theme: Theme,
    area: Cell<Rect>,
    clock: Clock,
}

impl Default for Login {
    fn default() -> Self {
        Self { operator: Field::new(false, 64), key: Field::new(true, 64),
            focus: Focus::new(3), denied: false, theme: Theme::default(), area: Cell::new(Rect::default()), clock: Clock::default() }
    }
}

impl Login {
    fn submit(&mut self) -> Transition {
        // Public synthetic fixture; never use real credentials here.
        let valid = self.operator.value() == "operator" && self.key.value() == "demo";
        self.key.clear();
        if valid {
            Transition::Switch(Box::new(Atlas::default()))
        } else {
            self.denied = true;
            self.focus.select(1);
            Transition::Stay
        }
    }
}

impl Scene for Login {
    fn diagnostics(&self) -> engine::diagnostics::SceneInfo {
        engine::diagnostics::SceneInfo {
            name: Some("Login"), objects: None, zoom: None,
            marker: Layout::new(self.area.get()).map(|_| engine::render::Marker::Braille),
        }
    }

    fn event(&mut self, event: Event) -> io::Result<Transition> {
        if event.is_key(KeyCode::Esc) { return Ok(Transition::Exit); }
        if let Event::Resize { width, height } = event {
            self.area.set(Rect::new(0, 0, width, height));
            return Ok(Transition::Stay);
        }
        let Some(layout) = Layout::new(self.area.get()) else { return Ok(Transition::Stay); };
        if self.focus.handle(event) { return Ok(Transition::Stay); }
        if SUBMIT.activated(event, layout.button, self.focus.index() == 2)
            || matches!(event, Event::Key(key) if key.code == KeyCode::Enter && key.kind == KeyEventKind::Press)
        {
            return Ok(self.submit());
        }
        if let Event::Mouse(mouse) = event
            && mouse.kind == MouseEventKind::Down(MouseButton::Left)
        {
            if hit(layout.operator, mouse.column, mouse.row) { self.focus.select(0); }
            else if hit(layout.key, mouse.column, mouse.row) { self.focus.select(1); }
        }
        match self.focus.index() {
            0 => { self.operator.handle(event); }
            1 => { self.key.handle(event); }
            _ => {}
        }
        Ok(Transition::Stay)
    }

    fn update(&mut self, delta: Duration) -> io::Result<()> {
        self.clock.advance(delta);
        Ok(())
    }

    fn render(&self, screen: &mut Screen<'_, '_>) {
        let area = screen.area();
        self.area.set(area);
        let Some(layout) = Layout::new(area) else {
            screen.text("Window too small\nEsc - Exit");
            return;
        };
        stars::render(screen, self.clock.real_elapsed().as_secs_f64());
        screen.panel(layout.panel, "FOLYARI", &self.theme);
        screen.label(layout.row(1), "LOGIN", Tone::Accent, &self.theme);
        screen.label(layout.row(2), "Operator ID", Tone::Normal, &self.theme);
        screen.field(layout.operator, &self.operator, self.focus.index() == 0, &self.theme);
        screen.label(layout.row(5), "Access Key", Tone::Normal, &self.theme);
        screen.field(layout.key, &self.key, self.focus.index() == 1, &self.theme);
        screen.button(layout.button, &SUBMIT, self.focus.index() == 2, &self.theme);
        if self.denied { screen.label(layout.row(11), "Access Denied", Tone::Error, &self.theme); }
        screen.label(layout.row(13), "Tab / Shift+Tab  |  Esc - Exit", Tone::Muted, &self.theme);
        screen.label(layout.row(14), concat!("Engine v", env!("CARGO_PKG_VERSION")), Tone::Muted, &self.theme);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::{KeyEvent, KeyModifiers, MouseEvent};

    fn key(code: KeyCode) -> Event { Event::Key(KeyEvent::new(code, KeyModifiers::NONE)) }

    fn type_text(login: &mut Login, text: &str) -> io::Result<()> {
        for c in text.chars() { login.event(key(KeyCode::Char(c)))?; }
        Ok(())
    }

    fn login() -> Login {
        let login = Login::default();
        login.area.set(Rect::new(0, 0, 80, 24));
        login
    }

    #[test]
    fn failed_then_valid_keyboard_login() -> io::Result<()> {
        let mut login = login();
        type_text(&mut login, "operator")?;
        login.event(key(KeyCode::Tab))?;
        type_text(&mut login, "wrong")?;
        assert!(matches!(login.event(key(KeyCode::Enter))?, Transition::Stay));
        assert!(login.denied);
        assert_eq!(login.key.value(), "");
        type_text(&mut login, "demox")?;
        login.event(key(KeyCode::Backspace))?;
        login.event(key(KeyCode::Tab))?;
        assert_eq!(login.focus.index(), 2);
        assert!(matches!(login.event(key(KeyCode::Enter))?, Transition::Switch(_)));
        assert_eq!(login.key.value(), "");
        Ok(())
    }

    #[test]
    fn mouse_focus_and_submit_use_layout() -> io::Result<()> {
        let mut login = login();
        let layout = Layout::new(login.area.get()).unwrap();
        let click = |rect: Rect| Event::Mouse(MouseEvent { kind: MouseEventKind::Down(MouseButton::Left),
            column: rect.x, row: rect.y, modifiers: KeyModifiers::NONE });
        login.event(click(layout.operator))?;
        type_text(&mut login, "operator")?;
        login.event(click(layout.key))?;
        assert_eq!(login.focus.index(), 1);
        type_text(&mut login, "demo")?;
        assert!(matches!(login.event(click(layout.button))?, Transition::Switch(_)));
        Ok(())
    }

    #[test]
    fn small_window_does_not_accept_hidden_controls() -> io::Result<()> {
        let mut login = login();
        login.event(Event::Resize { width: 1, height: 1 })?;
        assert!(matches!(login.event(key(KeyCode::Enter))?, Transition::Stay));
        assert!(matches!(login.event(key(KeyCode::Esc))?, Transition::Exit));
        Ok(())
    }
}
