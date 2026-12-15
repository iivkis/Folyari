//! Static, deterministic star field for the Login scene.
use engine::{Screen, render::{Canvas, Color, Layer, Marker, Point, Primitive, Viewport}};

const STAR_COUNT: usize = 180;

/// A fixed seed and integer arithmetic give a reproducible visual fixture.
/// These points are decorative, not canonical celestial objects.
fn stars() -> Vec<(f64, f64)> {
    let mut seed = 0x464F_4C59_4152_4901_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        f64::from((seed >> 32) as u32) / f64::from(u32::MAX)
    };
    (0..STAR_COUNT).map(|_| (next(), next())).collect()
}

fn positions(view: Viewport) -> (Vec<Point>, Vec<Point>) {
    let mut faint = Vec::new();
    let mut bright = Vec::new();
    for (i, (x, y)) in stars().into_iter().enumerate() {
        let target = if i % 7 == 0 { &mut bright } else { &mut faint };
        target.push(view.at(x, y));
    }
    (faint, bright)
}

pub fn render(screen: &mut Screen<'_, '_>) {
    let area = screen.area();
    let Some(view) = Viewport::fit(area, 1.0, 2.0) else { return; };
    let (faint, bright) = positions(view);
    let mut canvas = Canvas::new(view, Marker::Braille);
    let mut background = Layer::default();
    background.push(Primitive::Points { points: faint, color: Color::DarkGray });
    canvas.push(background);
    let mut highlights = Layer::default();
    highlights.push(Primitive::Points { points: bright, color: Color::White });
    canvas.push(highlights);
    screen.canvas(area, &canvas);
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::ui::Rect;

    #[test]
    fn field_is_deterministic_and_inside_view() {
        let view = Viewport::fit(Rect::new(0, 0, 80, 24), 1.0, 2.0).unwrap();
        let first = positions(view);
        assert_eq!(first, positions(view));
        assert_eq!(first.0.len() + first.1.len(), STAR_COUNT);
        assert!(!first.1.is_empty());
        assert!(first.0.iter().chain(&first.1).all(|p| view.contains(*p)));
    }
}
