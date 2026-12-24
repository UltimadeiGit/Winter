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

/// Finds out how long each frame is really seen for.
///
/// A screen shows frames evenly, but a program is woken up a little early or late
/// for each. Going by its own clock would make everything move in small jerks.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pacer {
    /// Seconds between one refresh of the screen and the next, as far as is known.
    refresh: Option<f64>,
    /// How far behind the clock this is.
    behind: f64,
}

impl Pacer {
    pub fn new(refresh: Option<Duration>) -> Self {
        Self {
            refresh: refresh.map(|r| r.as_secs_f64()).filter(|r| *r > 0.0),
            behind: 0.0,
        }
    }

    /// Whether it was ever told how fast the screen is. If not, it changes nothing.
    pub fn knows_screen(&self) -> bool {
        self.refresh.is_some()
    }

    /// From the time that passed on the clock to how long the frame was seen.
    pub fn even(&mut self, elapsed: Duration) -> Duration {
        let Some(refresh) = self.refresh else {
            return elapsed;
        };
        let elapsed_seconds = elapsed.as_secs_f64();
        let real = elapsed_seconds + self.behind;
        let count = (real / refresh).round().max(1.0);
        // Screens say only roughly how fast they are: 59 can mean 59.94.
        let each = (elapsed_seconds / count).clamp(refresh * 0.7, refresh * 1.4);
        self.refresh = Some(refresh + (each - refresh) * 0.02);
        let whole = count * refresh;
        self.behind = real - whole;
        if self.behind.abs() > refresh * 0.75 || elapsed_seconds > 0.25 {
            // Nothing even about that. Begin again from here.
            self.behind = 0.0;
            return elapsed;
        }
        // Catching up slowly cannot be seen.
        let part = self.behind * 0.02;
        self.behind -= part;
        Duration::from_secs_f64((whole + part).max(0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_are_evened_out_and_keep_to_the_clock() {
        // Woken up to 3 ms early or late, on a screen a little faster than it says.
        let mut pacer = Pacer::new(Some(Duration::from_micros(16_949)));
        let late = |i: u64| (i * 7919 % 6000) as f64 * 1e-6;
        let (mut shown, mut real) = (0.0, 0.0);
        for i in 0..5000 {
            let missed = if i % 1000 == 999 { 2.0 } else { 1.0 };
            let elapsed = 0.016_683 * missed + late(i + 1) - late(i);
            real += elapsed;
            let seen = pacer.even(Duration::from_secs_f64(elapsed)).as_secs_f64();
            let even = (seen - 0.016_683 * missed).abs() < 3e-4;
            assert!(even || i < 200, "{seen} at {i}");
            shown += seen;
        }
        assert!((shown - real).abs() < 0.01, "{shown} of {real}");
        assert_eq!(
            Pacer::new(None).even(Duration::from_millis(5)),
            Duration::from_millis(5)
        );
    }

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
