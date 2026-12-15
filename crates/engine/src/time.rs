//! Independently controlled simulation clock driven by monotonic frame deltas.

use std::time::Duration;

/// Real elapsed time always advances; simulated time advances only when
/// unpaused and is scaled by the selected speed. No wall-clock reads here.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    real: Duration,
    simulated: f64,
    speed: f64,
    paused: bool,
}

impl Default for Clock {
    fn default() -> Self {
        Self { real: Duration::ZERO, simulated: 0.0, speed: 1.0, paused: false }
    }
}

impl Clock {
    pub const MIN_SPEED: f64 = 0.125;
    pub const MAX_SPEED: f64 = 16.0;

    pub fn advance(&mut self, delta: Duration) {
        self.real = self.real.saturating_add(delta);
        if !self.paused {
            self.simulated += delta.as_secs_f64() * self.speed;
        }
    }

    pub fn real_elapsed(self) -> Duration { self.real }
    pub fn simulated_seconds(self) -> f64 { self.simulated }
    pub fn speed(self) -> f64 { self.speed }
    pub fn paused(self) -> bool { self.paused }

    pub fn set_paused(&mut self, paused: bool) { self.paused = paused; }
    pub fn toggle_pause(&mut self) { self.paused = !self.paused; }

    pub fn set_speed(&mut self, speed: f64) {
        if speed.is_finite() && speed > 0.0 {
            self.speed = speed.clamp(Self::MIN_SPEED, Self::MAX_SPEED);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_elapsed_time_is_independent_of_frame_partition() {
        let mut a = Clock::default();
        let mut b = Clock::default();
        a.set_speed(2.0);
        b.set_speed(2.0);
        for _ in 0..100 { a.advance(Duration::from_millis(10)); }
        for _ in 0..25 { b.advance(Duration::from_millis(40)); }
        assert_eq!(a.real_elapsed(), b.real_elapsed());
        assert!((a.simulated_seconds() - b.simulated_seconds()).abs() < 1e-12);
        assert!((a.simulated_seconds() - 2.0).abs() < 1e-12);
    }

    #[test]
    fn pause_and_speed_changes_do_not_rewrite_past_time() {
        let mut clock = Clock::default();
        clock.advance(Duration::from_secs(2));
        clock.toggle_pause();
        clock.advance(Duration::from_secs(3));
        assert_eq!(clock.simulated_seconds(), 2.0);
        assert_eq!(clock.real_elapsed(), Duration::from_secs(5));
        assert!(clock.paused());
        clock.set_speed(4.0);
        clock.set_paused(false);
        clock.advance(Duration::from_secs(1));
        assert_eq!(clock.simulated_seconds(), 6.0);
        assert_eq!(clock.real_elapsed(), Duration::from_secs(6));
        clock.set_speed(100.0);
        assert_eq!(clock.speed(), Clock::MAX_SPEED);
        clock.set_speed(0.01);
        assert_eq!(clock.speed(), Clock::MIN_SPEED);
        clock.set_speed(f64::NAN);
        assert_eq!(clock.speed(), Clock::MIN_SPEED);
    }
}
