use std::time::{Duration, Instant};

const MIN_UPLOADS: usize = 2;
/// A terminal has no per-host connection limit, unlike a browser.
const MAX_UPLOADS: usize = 32;
const FIRST_UPLOADS: usize = 4;
/// Every part in flight is held in memory until it's uploaded.
const MEMORY_BUDGET: u64 = 256 * 1024 * 1024;
/// Shorter windows measure noise more than throughput.
const MIN_WINDOW: Duration = Duration::from_secs(1);
/// How much faster uploads must get to be worth more parts at once.
const MIN_GAIN: f64 = 1.1;
/// How many windows to wait before trying more parts at once again.
const HOLD_WINDOWS: u32 = 10;

/// How many parts to upload at once: more while throughput keeps rising, back to the last good
/// number when it doesn't, and half as many when the bucket struggles. The web client does the same.
#[derive(Debug)]
pub struct Concurrency {
    limit: usize,
    max: usize,
    last: Option<Measure>,
    windows: u32,
    hold_until: u32,
    window_start: Instant,
    window_bytes: u64,
    window_parts: usize,
}

#[derive(Clone, Copy, Debug)]
struct Measure {
    limit: usize,
    /// Bytes per second.
    rate: f64,
}

impl Concurrency {
    pub fn new(part_size: u64, now: Instant) -> Self {
        let fits = usize::try_from(MEMORY_BUDGET / part_size.max(1)).unwrap_or(MAX_UPLOADS);
        let max = fits.clamp(MIN_UPLOADS, MAX_UPLOADS);

        Self {
            limit: FIRST_UPLOADS.min(max),
            max,
            last: None,
            windows: 0,
            hold_until: 0,
            window_start: now,
            window_bytes: 0,
            window_parts: 0,
        }
    }

    pub fn limit(&self) -> usize {
        self.limit
    }

    /// Call when a part is uploaded.
    pub fn uploaded(&mut self, bytes: u64, now: Instant) {
        self.window_bytes += bytes;
        self.window_parts += 1;
        let elapsed = now.duration_since(self.window_start);
        // A window covers a round of parts, so that parts started before a change don't count for it.
        if self.window_parts < self.limit || elapsed < MIN_WINDOW {
            return;
        }
        #[expect(clippy::cast_precision_loss, reason = "a rate needs no exact byte count")]
        let rate = self.window_bytes as f64 / elapsed.as_secs_f64();
        self.adjust(rate);
        self.start_window(now);
    }

    /// Call when an upload has to be retried: the network or the bucket is overwhelmed.
    pub fn struggled(&mut self, now: Instant) {
        self.limit = self.limit.div_ceil(2).max(MIN_UPLOADS);
        self.last = None;
        self.hold_until = self.windows + HOLD_WINDOWS;
        self.start_window(now);
    }

    fn adjust(&mut self, rate: f64) {
        self.windows += 1;
        if let Some(last) = self.last
            && self.limit > last.limit
            && rate < last.rate * MIN_GAIN
        {
            self.limit = last.limit;
            self.hold_until = self.windows + HOLD_WINDOWS;
            return;
        }
        self.last = Some(Measure {
            limit: self.limit,
            rate,
        });
        if self.windows >= self.hold_until {
            self.limit = (self.limit + self.limit.div_ceil(2)).min(self.max);
        }
    }

    fn start_window(&mut self, now: Instant) {
        self.window_start = now;
        self.window_bytes = 0;
        self.window_parts = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIB: u64 = 1024 * 1024;
    const PART: u64 = 8 * MIB;

    /// Uploads parts for one window, at a throughput in MiB/s that depends on the parts in flight.
    fn window(concurrency: &mut Concurrency, clock: &mut Instant, throughput: impl Fn(usize) -> u64) {
        let limit = concurrency.limit();
        let parts = u64::try_from(limit).unwrap();
        let round = Duration::from_secs_f64((parts * PART) as f64 / (throughput(limit) * MIB) as f64);
        for _ in 0..limit {
            *clock += round / u32::try_from(limit).unwrap();
            concurrency.uploaded(PART, *clock);
        }
    }

    #[test]
    fn adds_parts_while_throughput_keeps_rising() {
        let mut clock = Instant::now();
        let mut concurrency = Concurrency::new(PART, clock);
        assert_eq!(concurrency.limit(), 4);
        for _ in 0..12 {
            window(&mut concurrency, &mut clock, |limit| 5 * limit as u64);
        }
        assert_eq!(concurrency.limit(), 32);
    }

    #[test]
    fn goes_back_to_the_last_good_number_when_more_parts_stop_helping() {
        let mut clock = Instant::now();
        let mut concurrency = Concurrency::new(PART, clock);
        for _ in 0..6 {
            window(&mut concurrency, &mut clock, |limit| 5 * limit.min(6) as u64);
        }
        assert_eq!(concurrency.limit(), 6);
    }

    #[test]
    fn halves_when_the_bucket_struggles() {
        let now = Instant::now();
        let mut concurrency = Concurrency::new(PART, now);
        concurrency.struggled(now);
        assert_eq!(concurrency.limit(), 2);
        concurrency.struggled(now);
        assert_eq!(concurrency.limit(), 2);
    }

    #[test]
    fn holds_no_more_parts_than_its_memory_allows() {
        let concurrency = Concurrency::new(128 * MIB, Instant::now());
        assert_eq!(concurrency.limit(), 2);
    }
}
