/// Continuous logical-pixel rectangle; independent of any renderer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub const fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self { x, y, width, height }
    }
}

/// A two-dimensional coordinate (screen or plane, as specified by its caller).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

/// Visible world bounds in a continuous coordinate system.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    pub(crate) left: f64,
    pub(crate) right: f64,
    pub(crate) bottom: f64,
    pub(crate) top: f64,
}

impl Viewport {
    /// Fit a centered view with the specified vertical half extent.
    /// The pixel aspect ratio is normally 1.0.
    pub fn fit(area: Rect, half_height: f64, pixel_height_over_width: f64) -> Option<Self> {
        if area.width < 2 || area.height < 2 || !half_height.is_finite()
            || half_height <= 0.0 || !pixel_height_over_width.is_finite()
            || pixel_height_over_width <= 0.0
        {
            return None;
        }
        let half_width = half_height * f64::from(area.width)
            / (f64::from(area.height) * pixel_height_over_width);
        if !(2.0 * half_width).is_finite() || half_width <= 0.0 || !(2.0 * half_height).is_finite() {
            return None;
        }
        Some(Self { left: -half_width, right: half_width, bottom: -half_height, top: half_height })
    }

    /// Convert normalized coordinates in [0, 1] to world coordinates.
    pub fn at(self, x: f64, y: f64) -> Point {
        Point::new(self.left + x * (self.right - self.left), self.bottom + y * (self.top - self.bottom))
    }

    pub fn contains(self, point: Point) -> bool {
        point.x >= self.left && point.x <= self.right && point.y >= self.bottom && point.y <= self.top
    }

    pub fn intersects_circle(self, center: Point, radius: f64) -> bool {
        radius.is_finite() && radius > 0.0 && center.x.is_finite() && center.y.is_finite()
            && center.x + radius >= self.left && center.x - radius <= self.right
            && center.y + radius >= self.bottom && center.y - radius <= self.top
    }

    /// Liang-Barsky clipping preserves visible parts of crossing segments.
    pub fn clip_line(self, a: Point, b: Point) -> Option<(Point, Point)> {
        if ![a.x, a.y, b.x, b.y].iter().all(|v| v.is_finite()) { return None; }
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        if !dx.is_finite() || !dy.is_finite() { return None; }
        let mut start: f64 = 0.0;
        let mut end: f64 = 1.0;
        for (p, q) in [(-dx, a.x - self.left), (dx, self.right - a.x),
            (-dy, a.y - self.bottom), (dy, self.top - a.y)]
        {
            if p == 0.0 {
                if q < 0.0 { return None; }
            } else {
                let t = q / p;
                if p < 0.0 { start = start.max(t); }
                else { end = end.min(t); }
                if start > end { return None; }
            }
        }
        let at = |t: f64| Point::new((a.x + t * dx).clamp(self.left, self.right),
            (a.y + t * dy).clamp(self.bottom, self.top));
        Some((at(start), at(end)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_preserves_physical_aspect() {
        let view = Viewport::fit(Rect::new(0, 0, 80, 40), 1.0, 1.0).unwrap();
        assert_eq!(view.at(0.0, 0.0), Point::new(-2.0, -1.0));
        assert_eq!(view.at(1.0, 1.0), Point::new(2.0, 1.0));
        let resized = Viewport::fit(Rect::new(0, 0, 40, 40), 1.0, 1.0).unwrap();
        assert_eq!(resized.at(1.0, 1.0), Point::new(1.0, 1.0));
        assert!(Viewport::fit(Rect::new(0, 0, 1, 1), 1.0, 2.0).is_none());
        assert!(Viewport::fit(Rect::new(0, 0, 40, 20), f64::NAN, 2.0).is_none());
        assert!(Viewport::fit(Rect::new(0, 0, 40, 20), f64::MAX, 2.0).is_none());
    }

    #[test]
    fn clips_crossing_and_rejects_external_geometry() {
        let view = Viewport::fit(Rect::new(0, 0, 20, 20), 1.0, 1.0).unwrap();
        assert_eq!(view.clip_line(Point::new(-3.0, 0.0), Point::new(3.0, 0.0)),
            Some((Point::new(-1.0, 0.0), Point::new(1.0, 0.0))));
        assert!(view.clip_line(Point::new(-3.0, 2.0), Point::new(3.0, 2.0)).is_none());
        assert!(!view.contains(Point::new(f64::NAN, 0.0)));
        assert!(!view.intersects_circle(Point::new(5.0, 5.0), 0.1));
    }
}


/// Right-handed Cartesian world vector; the Atlas uses XY as the orbital plane and Z up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const fn new(x: f64, y: f64, z: f64) -> Self { Self { x, y, z } }
    pub fn finite(self) -> bool { [self.x,self.y,self.z].iter().all(|v| v.is_finite()) }
    pub fn dot(self, other: Self) -> f64 { self.x*other.x+self.y*other.y+self.z*other.z }
}
impl std::ops::Add for Vec3 {
    type Output = Self;
    fn add(self, b: Self) -> Self { Self::new(self.x+b.x,self.y+b.y,self.z+b.z) }
}
impl std::ops::Sub for Vec3 {
    type Output = Self;
    fn sub(self, b: Self) -> Self { Self::new(self.x-b.x,self.y-b.y,self.z-b.z) }
}
impl std::ops::Mul<f64> for Vec3 {
    type Output = Self;
    fn mul(self, k: f64) -> Self { Self::new(self.x*k,self.y*k,self.z*k) }
}
