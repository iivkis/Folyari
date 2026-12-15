//! Local technical demonstration model, independent of the desktop host.
pub mod world;
pub mod atlas;
pub mod session;

use engine::time::Clock;
use std::time::Duration;

#[derive(Default)]
pub struct Foundation {
    clock: Clock,
}

impl Foundation {
    pub fn advance(&mut self, elapsed: Duration) {
        self.clock.advance(elapsed);
    }

    pub fn elapsed_millis(&self) -> u64 {
        u64::try_from(self.clock.real_elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn foundation_uses_engine_clock() {
        let mut foundation = Foundation::default();
        foundation.advance(Duration::from_millis(125));
        foundation.advance(Duration::from_millis(875));
        assert_eq!(foundation.elapsed_millis(), 1000);
    }
}
