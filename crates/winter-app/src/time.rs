//! Turns uneven frame times into evenly sized ticks.

use std::time::Duration;

/// Longest stretch of time to catch up on after a stall.
const MOST_TICKS: u32 = 8;

#[derive(Clone, Copy, Debug)]
pub struct FixedStep {
    step: Duration,
    waiting: Duration,
}

impl FixedStep {
    pub fn new(ticks_per_second: u32) -> Self {
        Self {
            step: Duration::from_secs(1) / ticks_per_second,
            waiting: Duration::ZERO,
        }
    }

    /// Seconds per tick.
    pub fn seconds(&self) -> f32 {
        self.step.as_secs_f32()
    }

    /// Adds the time since the last frame and says how many ticks are now due.
    pub fn advance(&mut self, elapsed: Duration) -> u32 {
        self.waiting = (self.waiting + elapsed).min(self.step * MOST_TICKS);
        let mut due = 0;
        while self.waiting >= self.step {
            self.waiting -= self.step;
            due += 1;
        }
        due
    }

    /// How far the present is from the last tick to the next, from 0 to 1.
    pub fn blend(&self) -> f32 {
        self.waiting.as_secs_f32() / self.step.as_secs_f32()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uneven_frames_give_an_even_tick_rate() {
        let mut clock = FixedStep::new(100);
        let ticks: u32 = (0..100)
            .map(|i| clock.advance(Duration::from_millis(5 + i % 11)))
            .sum();
        // 100 frames averaging just under 10 ms.
        let total: u64 = (0..100).map(|i| 5 + i % 11).sum();
        assert_eq!(u64::from(ticks), total / 10);
        assert!((0.0..1.0).contains(&clock.blend()));
    }

    #[test]
    fn a_long_stall_is_not_caught_up_in_full() {
        assert_eq!(
            FixedStep::new(60).advance(Duration::from_secs(30)),
            MOST_TICKS
        );
    }
}
