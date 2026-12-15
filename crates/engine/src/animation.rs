//! Stateless animation sampling, independent of frame rate.

/// A repeating phase in [0, 1), sampled from elapsed seconds.
/// Invalid parameters return zero rather than propagating NaN.
pub fn phase(seconds: f64, period: f64) -> f64 {
    if !seconds.is_finite() || !period.is_finite() || period <= 0.0 {
        return 0.0;
    }
    seconds.rem_euclid(period) / period
}

/// Smooth periodic value in [0, 1].
pub fn pulse(seconds: f64, period: f64) -> f64 {
    (1.0 - (phase(seconds, period) * std::f64::consts::TAU).cos()) * 0.5
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::Clock;
    use std::time::Duration;

    #[test]
    fn animation_is_periodic_and_bounded() {
        assert_eq!(phase(2.0, 2.0), 0.0);
        assert_eq!(phase(-0.5, 2.0), 0.75);
        assert_eq!(phase(f64::NAN, 1.0), 0.0);
        assert_eq!(pulse(0.0, 2.0), 0.0);
        assert_eq!(pulse(1.0, 2.0), 1.0);
        assert!((pulse(0.25, 2.0) - pulse(2.25, 2.0)).abs() < 1e-12);
    }

    #[test]
    fn controlled_clock_produces_same_animation_at_different_fps() {
        let mut fast = Clock::default();
        let mut slow = Clock::default();
        for _ in 0..120 { fast.advance(Duration::from_millis(10)); }
        for _ in 0..30 { slow.advance(Duration::from_millis(40)); }
        assert!((pulse(fast.simulated_seconds(), 3.0) - pulse(slow.simulated_seconds(), 3.0)).abs() < 1e-12);
        let frozen = pulse(fast.simulated_seconds(), 3.0);
        fast.set_paused(true);
        fast.advance(Duration::from_secs(4));
        assert_eq!(pulse(fast.simulated_seconds(), 3.0), frozen);
    }
}
