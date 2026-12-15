use ratatui::{Frame, style::Style, text::Span, widgets::canvas::{Canvas as Widget, Circle, Context, Line, Points}};

use super::{Color, Point, Viewport};
use crate::ui::Rect;

pub use ratatui::symbols::Marker;

/// Generic geometric primitives. Labels overlay all geometric layers.
pub enum Primitive {
    Points { points: Vec<Point>, color: Color },
    Line { from: Point, to: Point, color: Color },
    Circle { center: Point, radius: f64, color: Color },
    Label { position: Point, text: String },
}

/// Primitives in a layer are painted in insertion order. Subsequent layers
/// overlay earlier layers at the terminal-cell level.
#[derive(Default)]
pub struct Layer {
    primitives: Vec<Primitive>,
}

impl Layer {
    pub fn push(&mut self, primitive: Primitive) {
        self.primitives.push(primitive);
    }
}

pub struct Canvas {
    viewport: Viewport,
    marker: Marker,
    layers: Vec<Layer>,
}

impl Canvas {
    pub fn new(viewport: Viewport, marker: Marker) -> Self {
        Self { viewport, marker, layers: Vec::new() }
    }

    pub fn push(&mut self, layer: Layer) {
        self.layers.push(layer);
    }

    pub(crate) fn render(&self, frame: &mut Frame<'_>, area: Rect) {
        if area.width < 2 || area.height < 2 { return; }
        let view = self.viewport;
        frame.render_widget(Widget::default()
            .background_color(Color::Black)
            .marker(self.marker)
            .x_bounds([view.left, view.right])
            .y_bounds([view.bottom, view.top])
            .paint(|ctx| {
                for layer in &self.layers {
                    for primitive in &layer.primitives {
                        self.paint(ctx, primitive);
                    }
                    ctx.layer();
                }
            }), area);
    }

    fn paint(&self, ctx: &mut Context<'_>, primitive: &Primitive) {
        let view = self.viewport;
        match primitive {
            Primitive::Points { points, color } => {
                let coordinates: Vec<_> = points.iter().copied().filter(|p| view.contains(*p))
                    .map(|p| (p.x, p.y)).collect();
                ctx.draw(&Points { coords: &coordinates, color: *color });
            }
            Primitive::Line { from, to, color } => {
                if let Some((a, b)) = view.clip_line(*from, *to) {
                    ctx.draw(&Line { x1: a.x, y1: a.y, x2: b.x, y2: b.y, color: *color });
                }
            }
            Primitive::Circle { center, radius, color } => {
                if view.intersects_circle(*center, *radius) {
                    ctx.draw(&Circle { x: center.x, y: center.y, radius: *radius, color: *color });
                }
            }
            Primitive::Label { position, text } => {
                if view.contains(*position) {
                    ctx.print(position.x, position.y, Span::styled(text.clone(), Style::default().fg(Color::White).bg(Color::Black)));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};
    use crate::{Screen, ui::Theme};

    fn fixture(marker: Marker, area: Rect) -> Canvas {
        let view = Viewport::fit(area, 1.0, 2.0).unwrap();
        let mut canvas = Canvas::new(view, marker);
        let mut background = Layer::default();
        background.push(Primitive::Points { points: vec![view.at(0.0, 1.0), Point::new(999.0, 999.0)], color: Color::Red });
        canvas.push(background);
        let mut foreground = Layer::default();
        foreground.push(Primitive::Points { points: vec![view.at(0.0, 1.0)], color: Color::Green });
        foreground.push(Primitive::Line { from: Point::new(-99.0, 0.0), to: Point::new(99.0, 0.0), color: Color::Cyan });
        foreground.push(Primitive::Circle { center: Point::new(0.0, 0.0), radius: 0.5, color: Color::White });
        foreground.push(Primitive::Label { position: view.at(0.0, 0.0), text: "LABEL".into() });
        canvas.push(foreground);
        canvas
    }

    #[test]
    fn block_snapshot_layers_clipping_and_label() -> std::io::Result<()> {
        let area = Rect::new(0, 0, 20, 10);
        let mut terminal = Terminal::new(TestBackend::new(area.width, area.height))?;
        let canvas = fixture(Marker::Block, area);
        terminal.draw(|frame| canvas.render(frame, area))?;
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer[(0, 0)].symbol(), "█");
        assert_eq!(buffer[(0, 0)].fg, Color::Green);
        assert_eq!(buffer[(19, 0)].symbol(), " ");
        assert_eq!(buffer[(0, 4)].symbol(), "█");
        assert_eq!(buffer[(19, 4)].symbol(), "█");
        let row: String = (0..5).map(|x| buffer[(x, 9)].symbol()).collect();
        assert_eq!(row, "LABEL");
        assert!((0..5).all(|x| buffer[(x, 9)].fg == Color::White && buffer[(x, 9)].bg == Color::Black));
        assert!((1..19).any(|x| (1..9).any(|y| buffer[(x, y)].fg == Color::White)));
        Ok(())
    }

    #[test]
    fn markers_use_distinct_cell_encodings() -> std::io::Result<()> {
        let area = Rect::new(0, 0, 12, 6);
        for marker in [Marker::Braille, Marker::HalfBlock, Marker::Block] {
            let view = Viewport::fit(area, 1.0, 2.0).unwrap();
            let mut canvas = Canvas::new(view, marker);
            let mut layer = Layer::default();
            layer.push(Primitive::Points { points: vec![view.at(0.0, 1.0)], color: Color::White });
            canvas.push(layer);
            let mut terminal = Terminal::new(TestBackend::new(area.width, area.height))?;
            terminal.draw(|frame| canvas.render(frame, area))?;
            let buffer = terminal.backend().buffer();
            let ch = buffer[(0, 0)].symbol().chars().next().unwrap();
            match marker {
                Marker::Braille => assert!((0x2801..=0x28ff).contains(&(ch as u32))),
                Marker::HalfBlock => assert_eq!(ch, '▀'),
                Marker::Block => assert_eq!(ch, '█'),
                _ => unreachable!(),
            }
            assert_eq!(buffer[(1, 0)].symbol(), " ");
        }
        Ok(())
    }

    #[test]
    fn panel_occludes_background_and_small_area_is_safe() -> std::io::Result<()> {
        let area = Rect::new(0, 0, 20, 10);
        let mut terminal = Terminal::new(TestBackend::new(area.width, area.height))?;
        let canvas = fixture(Marker::Block, area);
        terminal.draw(|frame| {
            let mut screen = Screen::new(frame);
            screen.canvas(area, &canvas);
            screen.panel(Rect::new(2, 2, 16, 6), "Panel", &Theme::default());
            screen.canvas(Rect::new(0, 0, 1, 1), &canvas);
        })?;
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer[(0, 0)].symbol(), "█");
        assert_eq!(buffer[(5, 4)].symbol(), " ");
        Ok(())
    }
}
