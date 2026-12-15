//! Offline Stellar Atlas. Local demonstration time never controls a game world.
use std::{cell::Cell, io, time::Duration};

use engine::{
    Event, KeyCode, KeyEventKind, MouseButton, MouseEventKind, Scene, Screen, Transition,
    camera::Camera,
    render::{Canvas, Color, Layer, Marker, Point, Primitive, Viewport},
    time::Clock,
    ui::{Rect, Theme, Tone, hit},
};

use crate::{login::Login, stars, world::BODIES};

#[derive(Clone, Copy)]
struct Layout {
    map: Rect,
    panel: Rect,
}

impl Layout {
    fn new(area: Rect) -> Option<Self> {
        if area.width < 34 || area.height < 16 { return None; }
        let y = area.y + 2;
        let height = area.height - 2;
        if area.width >= 72 {
            let map_width = area.width - 32;
            Some(Self {
                map: Rect::new(area.x, y, map_width, height),
                panel: Rect::new(area.x + map_width, y, 32, height),
            })
        } else {
            let map_height = height - 10;
            Some(Self {
                map: Rect::new(area.x, y, area.width, map_height),
                panel: Rect::new(area.x, y + map_height, area.width, 10),
            })
        }
    }

    fn row(self, offset: u16) -> Rect {
        Rect::new(self.panel.x + 1, self.panel.y + offset, self.panel.width - 2, 1)
    }

    fn control(self, offset: u16, index: u16, count: u16) -> Rect {
        let row = self.row(offset);
        let start = row.width * index / count;
        let end = row.width * (index + 1) / count;
        Rect::new(row.x + start, row.y, end - start, 1)
    }
}

pub struct Atlas {
    camera: Camera,
    clock: Clock,
    theme: Theme,
    selected: usize,
    grid: bool,
    orbits: bool,
    area: Cell<Rect>,
    last_resize: Option<(u16, u16)>,
}

impl Default for Atlas {
    fn default() -> Self {
        Self {
            camera: Camera::new(9.0, 2.0).expect("constant valid camera"),
            clock: Clock::default(),
            theme: Theme::default(),
            selected: 0,
            grid: true,
            orbits: true,
            area: Cell::new(Rect::default()),
            last_resize: None,
        }
    }
}

impl Atlas {
    fn speed_by(&mut self, factor: f64) {
        self.clock.set_speed(self.clock.speed() * factor);
    }

    fn select_at(&mut self, area: Rect, column: u16, row: u16) {
        let click = Point::new(f64::from(column), f64::from(row));
        let Some(world) = self.camera.screen_to_world(area, click) else { return; };
        let Some(view) = self.camera.viewport(area) else { return; };
        let span = view.at(1.0, 1.0);
        let origin = view.at(0.0, 0.0);
        let tolerance = 1.5 * ((span.x - origin.x) / f64::from(area.width - 1))
            .max((span.y - origin.y) / f64::from(area.height - 1));
        let time = self.clock.simulated_seconds();
        let nearest = BODIES.iter().enumerate().filter_map(|(i, body)| {
            let position = body.position(time);
            if !view.contains(position) { return None; }
            let distance = (world.x - position.x).hypot(world.y - position.y);
            (distance <= body.radius + tolerance).then_some((i, distance))
        }).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((index, _)) = nearest { self.selected = index; }
    }

    fn click(&mut self, layout: Layout, column: u16, row: u16) {
        if hit(layout.control(4, 0, 2), column, row) { self.grid = !self.grid; }
        else if hit(layout.control(4, 1, 2), column, row) { self.orbits = !self.orbits; }
        else if hit(layout.control(5, 0, 3), column, row) { self.clock.toggle_pause(); }
        else if hit(layout.control(5, 1, 3), column, row) { self.speed_by(0.5); }
        else if hit(layout.control(5, 2, 3), column, row) { self.speed_by(2.0); }
        else if hit(layout.map, column, row) { self.select_at(layout.map, column, row); }
    }

    fn canvas(&self, view: Viewport) -> Canvas {
        let mut canvas = Canvas::new(view, Marker::Braille);
        stars::add_layers(&mut canvas, view, self.clock.real_elapsed().as_secs_f64());
        if self.grid {
            let mut grid = Layer::default();
            let min = view.at(0.0, 0.0);
            let max = view.at(1.0, 1.0);
            // Adapt grid spacing to zoom; bounded iteration even after extreme pan.
            let step = ( (max.x - min.x).max(max.y - min.y) / 12.0 ).log2().ceil().exp2();
            let x = (min.x / step).ceil() * step;
            let y = (min.y / step).ceil() * step;
            for i in 0..=13 {
                let gx = x + f64::from(i) * step;
                let gy = y + f64::from(i) * step;
                if gx <= max.x {
                    grid.push(Primitive::Line { from: Point::new(gx, min.y), to: Point::new(gx, max.y), color: Color::DarkGray });
                }
                if gy <= max.y {
                    grid.push(Primitive::Line { from: Point::new(min.x, gy), to: Point::new(max.x, gy), color: Color::DarkGray });
                }
            }
            canvas.push(grid);
        }
        if self.orbits {
            let mut orbits = Layer::default();
            for body in BODIES {
                orbits.push(Primitive::Circle { center: Point::new(0.0, 0.0), radius: body.orbit, color: Color::Gray });
            }
            canvas.push(orbits);
        }
        let time = self.clock.simulated_seconds();
        let mut bodies = Layer::default();
        for body in BODIES {
            let position = body.position(time);
            bodies.push(Primitive::Circle { center: position, radius: body.radius, color: body.color });
            bodies.push(Primitive::Points { points: vec![position], color: body.color });
        }
        canvas.push(bodies);

        let selected = BODIES[self.selected];
        let mut highlight = Layer::default();
        highlight.push(Primitive::Circle { center: selected.position(time),
            radius: selected.radius + 0.3, color: self.theme.accent_color() });
        canvas.push(highlight);

        let mut labels = Layer::default();
        for body in BODIES {
            let p = body.position(time);
            labels.push(Primitive::Label { position: Point::new(p.x + body.radius + 0.2, p.y), text: body.name.into() });
        }
        canvas.push(labels);
        canvas
    }
}

impl Scene for Atlas {
    fn diagnostics(&self) -> engine::diagnostics::SceneInfo {
        engine::diagnostics::SceneInfo {
            name: Some("Stellar Atlas"), objects: Some(BODIES.len()), zoom: Some(self.camera.zoom()),
            marker: Layout::new(self.area.get()).map(|_| Marker::Braille),
        }
    }

    fn event(&mut self, event: Event) -> io::Result<Transition> {
        if event.is_key(KeyCode::Esc) {
            return Ok(Transition::Switch(Box::new(Login::default())));
        }
        if let Event::Resize { width, height } = event {
            self.area.set(Rect::new(0, 0, width, height));
            self.last_resize = Some((width, height));
            return Ok(Transition::Stay);
        }
        let Some(layout) = Layout::new(self.area.get()) else { return Ok(Transition::Stay); };
        let step = 0.8 / self.camera.zoom();
        match event {
            Event::Key(key) if key.kind != KeyEventKind::Release => match key.code {
                KeyCode::Left | KeyCode::Char('a') => self.camera.pan(-step, 0.0),
                KeyCode::Right | KeyCode::Char('d') => self.camera.pan(step, 0.0),
                KeyCode::Up | KeyCode::Char('w') => self.camera.pan(0.0, step),
                KeyCode::Down | KeyCode::Char('s') => self.camera.pan(0.0, -step),
                KeyCode::Char('+' | '=') => self.camera.zoom_by(1.25),
                KeyCode::Char('-') => self.camera.zoom_by(0.8),
                KeyCode::Tab if key.kind == KeyEventKind::Press => self.selected = (self.selected + 1) % BODIES.len(),
                KeyCode::Char(' ') if key.kind == KeyEventKind::Press => self.clock.toggle_pause(),
                KeyCode::Char('g') if key.kind == KeyEventKind::Press => self.grid = !self.grid,
                KeyCode::Char('o') if key.kind == KeyEventKind::Press => self.orbits = !self.orbits,
                KeyCode::Char('[') => self.speed_by(0.5),
                KeyCode::Char(']') => self.speed_by(2.0),
                _ => {}
            },
            Event::Mouse(mouse) => match mouse.kind {
                MouseEventKind::Down(MouseButton::Left) => self.click(layout, mouse.column, mouse.row),
                MouseEventKind::ScrollUp if hit(layout.map, mouse.column, mouse.row) => self.camera.zoom_by(1.25),
                MouseEventKind::ScrollDown if hit(layout.map, mouse.column, mouse.row) => self.camera.zoom_by(0.8),
                _ => {}
            },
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
            screen.text("Window too small\nEsc - Login");
            return;
        };
        screen.label(Rect::new(area.x, area.y, area.width, 1), "FOLYARI | STELLAR ATLAS", Tone::Accent, &self.theme);
        screen.label(Rect::new(area.x, area.y + 1, area.width, 1), "Access Granted | LOCAL TEST", Tone::Success, &self.theme);
        if let Some(view) = self.camera.viewport(layout.map) {
            screen.canvas(layout.map, &self.canvas(view));
        }
        screen.panel(layout.panel, "Object / Local simulation", &self.theme);
        let body = BODIES[self.selected];
        let p = body.position(self.clock.simulated_seconds());
        screen.label(layout.row(1), &format!("Selected:{}", body.name), Tone::Accent, &self.theme);
        screen.label(layout.row(2), &format!("{} | orbit {:.1}u / {:.0}s", body.kind, body.orbit, body.period), Tone::Normal, &self.theme);
        screen.label(layout.row(3), &format!("X:{:.2} Y:{:.2} (test units)", p.x, p.y), Tone::Normal, &self.theme);
        screen.label(layout.control(4, 0, 2), if self.grid { "[G] Grid:ON" } else { "[G] Grid:OFF" }, Tone::Accent, &self.theme);
        screen.label(layout.control(4, 1, 2), if self.orbits { "[O] Orbit:ON" } else { "[O] Orbit:OFF" }, Tone::Accent, &self.theme);
        screen.label(layout.control(5, 0, 3), if self.clock.paused() { "PAUSED" } else { "RUNNING" }, Tone::Accent, &self.theme);
        screen.label(layout.control(5, 1, 3), "[ slower", Tone::Accent, &self.theme);
        screen.label(layout.control(5, 2, 3), "] faster", Tone::Accent, &self.theme);
        screen.label(layout.row(6), &format!("Time {:.3}x | Zoom {:.2}x", self.clock.speed(), self.camera.zoom()), Tone::Normal, &self.theme);
        screen.label(layout.row(7), "WASD +/- Tab Space [] Esc", Tone::Muted, &self.theme);
        let status = self.last_resize.map_or_else(|| "LOCAL MODEL - NOT CANON".into(), |(w,h)| format!("RESIZE={w}x{h}"));
        screen.label(layout.row(8), &status, Tone::Muted, &self.theme);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::{KeyEvent, KeyModifiers, MouseEvent};

    fn key(code: KeyCode) -> Event { Event::Key(KeyEvent::new(code, KeyModifiers::NONE)) }
    fn click(column: u16, row: u16) -> Event {
        Event::Mouse(MouseEvent { kind: MouseEventKind::Down(MouseButton::Left), column, row, modifiers: KeyModifiers::NONE })
    }
    fn atlas() -> Atlas {
        let atlas = Atlas::default();
        atlas.area.set(Rect::new(0, 0, 80, 24));
        atlas
    }

    #[test]
    fn controls_move_camera_select_toggle_and_pause() -> io::Result<()> {
        let mut atlas = atlas();
        atlas.event(key(KeyCode::Right))?;
        assert!(atlas.camera.center().x > 0.0);
        atlas.event(key(KeyCode::Char('+')))?;
        assert!(atlas.camera.zoom() > 1.0);
        atlas.event(key(KeyCode::Tab))?;
        assert_eq!(atlas.selected, 1);
        atlas.event(key(KeyCode::Char('g')))?;
        atlas.event(key(KeyCode::Char('o')))?;
        assert!(!atlas.grid && !atlas.orbits);
        atlas.event(key(KeyCode::Char(']')))?;
        atlas.update(Duration::from_secs(2))?;
        assert_eq!(atlas.clock.simulated_seconds(), 4.0);
        atlas.event(key(KeyCode::Char(' ')))?;
        atlas.update(Duration::from_secs(1))?;
        assert_eq!(atlas.clock.simulated_seconds(), 4.0);
        assert_eq!(atlas.clock.real_elapsed(), Duration::from_secs(3));
        assert!(matches!(atlas.event(key(KeyCode::Esc))?, Transition::Switch(_)));
        Ok(())
    }

    #[test]
    fn mouse_selects_projected_body_and_controls() -> io::Result<()> {
        let mut atlas = atlas();
        let layout = Layout::new(atlas.area.get()).unwrap();
        let point = atlas.camera.world_to_screen(layout.map, BODIES[1].position(0.0)).unwrap();
        atlas.event(click(point.x.round() as u16, point.y.round() as u16))?;
        assert_eq!(atlas.selected, 1);
        let control = layout.control(4, 0, 2);
        atlas.event(click(control.x, control.y))?;
        assert!(!atlas.grid);
        let control = layout.control(5, 2, 3);
        atlas.event(click(control.x, control.y))?;
        assert_eq!(atlas.clock.speed(), 2.0);
        let control = layout.control(5, 0, 3);
        atlas.event(click(control.x, control.y))?;
        assert!(atlas.clock.paused());
        atlas.event(Event::Mouse(MouseEvent { kind: MouseEventKind::ScrollUp, column: layout.map.x, row: layout.map.y, modifiers: KeyModifiers::NONE }))?;
        assert!(atlas.camera.zoom() > 1.0);
        Ok(())
    }

    #[test]
    fn narrow_layout_and_tiny_resize_are_safe() -> io::Result<()> {
        let mut atlas = atlas();
        let narrow = Rect::new(0, 0, 42, 20);
        let layout = Layout::new(narrow).unwrap();
        assert_eq!(layout.map.bottom(), layout.panel.y);
        assert_eq!(layout.panel.bottom(), narrow.bottom());
        atlas.event(Event::Resize { width: 1, height: 1 })?;
        assert!(Layout::new(atlas.area.get()).is_none());
        atlas.event(key(KeyCode::Tab))?;
        assert_eq!(atlas.selected, 0);
        assert!(matches!(atlas.event(key(KeyCode::Esc))?, Transition::Switch(_)));
        Ok(())
    }
}
