//! Noncanonical kinematic fixture for the offline technical Atlas.
//! All radii, periods, sizes, colors and initial phases are illustrative.

use engine::{animation::phase, render::{Color, Point}};

#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub name: &'static str,
    pub kind: &'static str,
    pub orbit: f64,
    pub period: f64,
    pub radius: f64,
    pub color: Color,
    initial_phase: f64,
}

pub const BODIES: [Body; 3] = [
    Body { name: "Fol", kind: "Star", orbit: 2.4, period: 24.0, radius: 0.65,
        color: Color::Yellow, initial_phase: 0.0 },
    Body { name: "Yari", kind: "Star", orbit: 3.6, period: 24.0, radius: 0.45,
        color: Color::LightRed, initial_phase: 0.5 },
    Body { name: "Hano-Folyari", kind: "Planet", orbit: 7.5, period: 75.0, radius: 0.28,
        color: Color::LightBlue, initial_phase: 0.25 },
];

impl Body {
    pub fn position(self, seconds: f64) -> Point {
        let angle = (phase(seconds, self.period) + self.initial_phase) * std::f64::consts::TAU;
        Point::new(self.orbit * angle.cos(), self.orbit * angle.sin())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::time::Clock;
    use std::time::Duration;

    #[test]
    fn circular_paths_and_binary_center_are_consistent() {
        for t in [0.0, 3.25, 12.0, 24.0, 77.0] {
            for body in BODIES {
                let p = body.position(t);
                assert!((p.x.hypot(p.y) - body.orbit).abs() < 1e-10);
            }
            let a = BODIES[0].position(t);
            let b = BODIES[1].position(t);
            // Illustrative 3:2 mass ratio, not a canonical mass assignment.
            assert!((3.0 * a.x + 2.0 * b.x).abs() < 1e-10);
            assert!((3.0 * a.y + 2.0 * b.y).abs() < 1e-10);
        }
    }

    #[test]
    fn equal_elapsed_time_produces_equal_orbits() {
        let mut fast = Clock::default();
        let mut slow = Clock::default();
        for _ in 0..100 { fast.advance(Duration::from_millis(10)); }
        for _ in 0..25 { slow.advance(Duration::from_millis(40)); }
        for body in BODIES {
            let a = body.position(fast.simulated_seconds());
            let b = body.position(slow.simulated_seconds());
            assert!((a.x - b.x).hypot(a.y - b.y) < 1e-10);
            assert_ne!(a, body.position(0.0));
        }
    }
}
