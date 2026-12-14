//! Spots input that keeps resetting the sleep timer while nobody is there.
//!
//! A "blip" is a short burst of input with at least two quiet minutes on both sides, like a
//! jittery mouse or a bumped desk. Someone actually using the PC keeps going for longer.
//! Input that never pauses can't be told apart from a person, so it isn't reported.

/// Quiet time needed before and after a burst.
const QUIET_MS: u64 = 120_000;
/// Bursts longer than this count as someone using the PC.
const BURST_MS: u64 = 45_000;
const MIN_BLIPS: u32 = 3;

enum State {
    InUse,
    Quiet,
    Burst { start: u64 },
}

#[derive(Debug, PartialEq)]
pub struct Report {
    pub count: u32,
    /// Tick times of the first and last blip.
    pub first: u64,
    pub last: u64,
}

pub struct Blips {
    state: State,
    prev_input: u64,
    count: u32,
    first: u64,
    last: u64,
}

impl Blips {
    pub const fn new() -> Blips {
        Blips { state: State::InUse, prev_input: 0, count: 0, first: 0, last: 0 }
    }

    /// Call regularly with the current and last-input tick times. Returns a report when a
    /// run of blips ends because someone came back, if it lasted at least `min_span` ms.
    pub fn tick(&mut self, now: u64, last_input: u64, min_span: u64) -> Option<Report> {
        let changed = last_input != self.prev_input;
        self.prev_input = last_input;
        let quiet = now.saturating_sub(last_input) >= QUIET_MS;
        match self.state {
            State::InUse if quiet => self.state = State::Quiet,
            State::Quiet if changed => self.state = State::Burst { start: last_input },
            State::Burst { start } if last_input.saturating_sub(start) > BURST_MS => {
                self.state = State::InUse;
                return self.take(min_span);
            }
            State::Burst { start } if quiet => {
                if self.count == 0 {
                    self.first = start;
                }
                self.last = start;
                self.count += 1;
                self.state = State::Quiet;
            }
            _ => {}
        }
        None
    }

    /// Ends the current run, for example when the PC goes to sleep.
    pub fn take(&mut self, min_span: u64) -> Option<Report> {
        let report = Report { count: self.count, first: self.first, last: self.last };
        self.count = 0;
        self.state = State::InUse;
        (report.count >= MIN_BLIPS && report.last - report.first >= min_span).then_some(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Polls every 30 s until `end`, given the times at which input happened.
    fn run(blips: &mut Blips, inputs: &[u64], end: u64) -> Option<Report> {
        let mut now = 0;
        while now <= end {
            let last = inputs.iter().copied().filter(|&t| t <= now).max().unwrap_or(0);
            if let Some(report) = blips.tick(now, last, 600_000) {
                return Some(report);
            }
            now += 30_000;
        }
        None
    }

    #[test]
    fn reports_isolated_input() {
        let mut blips = Blips::new();
        let inputs = [400_000, 800_000, 1_200_000];
        assert_eq!(run(&mut blips, &inputs, 1_500_000), None);
        let report = blips.take(600_000).unwrap();
        assert_eq!(report, Report { count: 3, first: 400_000, last: 1_200_000 });
        assert_eq!(blips.take(0), None);
    }

    #[test]
    fn reports_when_someone_returns() {
        let mut blips = Blips::new();
        let mut inputs = vec![400_000, 800_000, 1_200_000];
        inputs.extend((0..10).map(|i| 1_600_000 + i * 20_000));
        assert_eq!(run(&mut blips, &inputs, 2_000_000).unwrap().count, 3);
    }

    #[test]
    fn ignores_normal_use() {
        let mut blips = Blips::new();
        let inputs: Vec<u64> = (0..200).map(|i| i * 10_000).collect();
        assert_eq!(run(&mut blips, &inputs, 2_000_000), None);
        assert_eq!(blips.take(0), None);
    }
}
