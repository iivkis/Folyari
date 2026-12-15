//! Deterministic decorative stars, sampled from real elapsed interface time.
use engine::{Screen, animation::pulse, render::{Canvas, Color, Layer, Marker, Point, Primitive, Viewport}};

const STAR_COUNT: usize = 180;

fn stars() -> Vec<(f64, f64)> {
    let mut seed = 0x464F_4C59_4152_4901_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        f64::from((seed >> 32) as u32) / f64::from(u32::MAX)
    };
    (0..STAR_COUNT).map(|_| (next(), next())).collect()
}

fn positions(view: Viewport, elapsed: f64) -> (Vec<Point>, Vec<Point>) {
    let mut faint = Vec::new();
    let mut bright = Vec::new();
    for (i, (x, y)) in stars().into_iter().enumerate() {
        // Fixed locations; staggered twinkle avoids whole-field flashing.
        let luminous = i % 7 == 0 && pulse(elapsed + x * 4.0, 3.0 + y * 2.0) > 0.45;
        let target = if luminous { &mut bright } else { &mut faint };
        target.push(view.at(x, y));
    }
    (faint, bright)
}

pub fn render(screen: &mut Screen<'_, '_>, elapsed: f64) {
    let area = screen.area();
    let Some(view) = Viewport::fit(area, 1.0, 2.0) else { return; };
    let mut canvas = Canvas::new(view, Marker::Braille);
    add_layers(&mut canvas, view, elapsed);
    screen.canvas(area, &canvas);
}

/// Shared decorative background, not part of the simulated star system.
pub fn add_layers(canvas: &mut Canvas, view: Viewport, elapsed: f64) {
    let (faint, bright) = positions(view, elapsed);
    let mut background = Layer::default();
    background.push(Primitive::Points { points: faint, color: Color::DarkGray });
    canvas.push(background);
    let mut highlights = Layer::default();
    highlights.push(Primitive::Points { points: bright, color: Color::White });
    canvas.push(highlights);
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::{time::Clock, ui::Rect};
    use std::time::Duration;

    #[test]
    fn field_is_deterministic_and_inside_view() {
        let view = Viewport::fit(Rect::new(0, 0, 80, 24), 1.0, 2.0).unwrap();
        let first = positions(view, 0.0);
        assert_eq!(first, positions(view, 0.0));
        assert_eq!(first.0.len() + first.1.len(), STAR_COUNT);
        assert!(!first.1.is_empty());
        assert!(first.0.iter().chain(&first.1).all(|p| view.contains(*p)));
        let later = positions(view, 1.25);
        assert_ne!(first, later);
        assert_eq!(later.0.len() + later.1.len(), STAR_COUNT);
        assert!(first.0.iter().chain(&first.1).all(|p| later.0.contains(p) || later.1.contains(p)));
    }

    #[test]
    fn twinkle_is_frame_independent_and_uses_interface_time() {
        let view = Viewport::fit(Rect::new(0, 0, 80, 24), 1.0, 2.0).unwrap();
        let mut fast = Clock::default();
        let mut slow = Clock::default();
        slow.set_paused(true);
        for _ in 0..100 { fast.advance(Duration::from_millis(10)); }
        for _ in 0..25 { slow.advance(Duration::from_millis(40)); }
        assert_eq!(positions(view, fast.real_elapsed().as_secs_f64()),
            positions(view, slow.real_elapsed().as_secs_f64()));
        assert_eq!(slow.simulated_seconds(), 0.0);
    }
}
