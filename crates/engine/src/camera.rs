//! Camera controls and reversible projection in terminal-cell coordinates.

use crate::{render::{Point, Viewport}, ui::Rect};

/// Camera with bounded zoom and finite world coordinates.
/// Larger zoom values show a smaller portion of the world.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    center: Point,
    zoom: f64,
    half_height: f64,
    cell_aspect: f64,
}

impl Default for Camera {
    fn default() -> Self {
        Self { center: Point::new(0.0, 0.0), zoom: 1.0, half_height: 1.0, cell_aspect: 2.0 }
    }
}

impl Camera {
    pub const MIN_ZOOM: f64 = 0.125;
    pub const MAX_ZOOM: f64 = 64.0;
    pub const MAX_CENTER: f64 = 1.0e12;

    pub fn new(half_height: f64, cell_aspect: f64) -> Option<Self> {
        if !half_height.is_finite() || !(1.0e-3..=1.0e9).contains(&half_height)
            || !cell_aspect.is_finite() || !(0.1..=10.0).contains(&cell_aspect)
        {
            return None;
        }
        Some(Self { half_height, cell_aspect, ..Self::default() })
    }

    pub fn center(self) -> Point { self.center }
    pub fn zoom(self) -> f64 { self.zoom }

    pub fn pan(&mut self, dx: f64, dy: f64) {
        if dx.is_finite() && dy.is_finite() {
            self.center.x = (self.center.x + dx).clamp(-Self::MAX_CENTER, Self::MAX_CENTER);
            self.center.y = (self.center.y + dy).clamp(-Self::MAX_CENTER, Self::MAX_CENTER);
        }
    }

    pub fn zoom_by(&mut self, factor: f64) {
        if factor.is_finite() && factor > 0.0 {
            self.zoom = (self.zoom * factor).clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        }
    }

    pub fn viewport(self, area: Rect) -> Option<Viewport> {
        let mut view = Viewport::fit(area, self.half_height / self.zoom, self.cell_aspect)?;
        view.left += self.center.x;
        view.right += self.center.x;
        view.bottom += self.center.y;
        view.top += self.center.y;
        (view.left < view.right && view.bottom < view.top).then_some(view)
    }

    /// Convert a world point to continuous screen coordinates, with the
    /// upper-left cell at (area.x, area.y). Outside points are not projected.
    /// The endpoints match Canvas raster bounds (first and last cells).
    pub fn world_to_screen(self, area: Rect, point: Point) -> Option<Point> {
        let view = self.viewport(area)?;
        if !view.contains(point) { return None; }
        Some(Point::new(
            f64::from(area.x) + (point.x - view.left) / (view.right - view.left) * f64::from(area.width - 1),
            f64::from(area.y) + (view.top - point.y) / (view.top - view.bottom) * f64::from(area.height - 1),
        ))
    }

    /// Inverse of world_to_screen. Integer mouse coordinates identify a
    /// cell-level sample, not the precise subcell Braille dot.
    pub fn screen_to_world(self, area: Rect, point: Point) -> Option<Point> {
        let view = self.viewport(area)?;
        let x = point.x - f64::from(area.x);
        let y = point.y - f64::from(area.y);
        if !(0.0..=f64::from(area.width - 1)).contains(&x)
            || !(0.0..=f64::from(area.height - 1)).contains(&y)
        {
            return None;
        }
        Some(view.at(x / f64::from(area.width - 1), 1.0 - y / f64::from(area.height - 1)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: Point, b: Point) {
        assert!((a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9, "{a:?} != {b:?}");
    }

    #[test]
    fn projection_round_trips_with_offset_pan_zoom_and_resize() {
        let mut camera = Camera::default();
        camera.pan(3.0, -2.0);
        camera.zoom_by(2.0);
        for area in [Rect::new(5, 7, 81, 21), Rect::new(10, 4, 41, 31)] {
            let view = camera.viewport(area).unwrap();
            for point in [view.at(0.0, 0.0), view.at(1.0, 1.0), camera.center(), view.at(0.23, 0.61)] {
                let screen = camera.world_to_screen(area, point).unwrap();
                near(camera.screen_to_world(area, screen).unwrap(), point);
            }
            near(camera.world_to_screen(area, view.at(0.0, 1.0)).unwrap(),
                Point::new(f64::from(area.x), f64::from(area.y)));
            assert!(camera.screen_to_world(area, Point::new(-1.0, 0.0)).is_none());
        }
    }

    #[test]
    fn zoom_and_pan_are_bounded_and_invalid_input_is_ignored() {
        let mut camera = Camera::default();
        camera.zoom_by(10000.0);
        assert_eq!(camera.zoom(), Camera::MAX_ZOOM);
        camera.zoom_by(0.000001);
        assert_eq!(camera.zoom(), Camera::MIN_ZOOM);
        camera.zoom_by(f64::NAN);
        camera.zoom_by(-1.0);
        assert_eq!(camera.zoom(), Camera::MIN_ZOOM);
        camera.pan(1.0e20, -1.0e20);
        assert_eq!(camera.center(), Point::new(Camera::MAX_CENTER, -Camera::MAX_CENTER));
        camera.pan(f64::INFINITY, 0.0);
        assert_eq!(camera.center().x, Camera::MAX_CENTER);
        assert!(camera.viewport(Rect::new(0, 0, 1, 1)).is_none());
        assert!(Camera::new(0.0, 2.0).is_none());
    }

    #[test]
    fn zoom_reduces_visible_world_extent() {
        let mut camera = Camera::default();
        let area = Rect::new(0, 0, 80, 24);
        let before = camera.viewport(area).unwrap();
        camera.zoom_by(2.0);
        let after = camera.viewport(area).unwrap();
        assert_eq!(after.top - after.bottom, (before.top - before.bottom) / 2.0);
        assert!(camera.world_to_screen(area, Point::new(0.0, 0.75)).is_none());
    }
}
