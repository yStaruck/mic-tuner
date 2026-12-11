//! Lock-free level meter shared between the audio thread and the UI thread.
//!
//! The audio callback calls [`MeterBus::publish`] with every block; the UI
//! calls [`MeterBus::take`] a few times per second to get the peak and RMS
//! since its last call. Nobody waits: the state is three atomics, so there are
//! no locks and no allocation on the audio side.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use crate::dsp::linear_to_db;
use crate::meter::Levels;

/// Level reported when nothing was published (same as `meter::measure` on an empty block).
const FLOOR_DB: f32 = -180.0;

/// Raw accumulator contents swapped out by one take.
#[derive(Debug, Clone, Copy, PartialEq)]
struct RawLevels {
    peak: f32,
    sum_sq: f64,
    count: u64,
}

impl RawLevels {
    fn to_levels(self) -> Levels {
        if self.count == 0 {
            return Levels {
                peak_db: FLOOR_DB,
                rms_db: FLOOR_DB,
            };
        }
        let rms = (self.sum_sq / self.count as f64).sqrt() as f32;
        Levels {
            peak_db: linear_to_db(self.peak),
            rms_db: linear_to_db(rms),
        }
    }
}

/// Peak and RMS accumulator: one writer (audio thread), one reader (UI thread).
/// Share it with `Arc<MeterBus>`.
#[derive(Debug)]
pub struct MeterBus {
    /// Highest `|sample|` so far, stored as `f32` bits.
    peak_bits: AtomicU32,
    /// Sum of squares so far, stored as `f64` bits.
    sum_sq_bits: AtomicU64,
    /// Number of samples in `sum_sq_bits`.
    count: AtomicU64,
}

impl Default for MeterBus {
    fn default() -> Self {
        Self {
            peak_bits: AtomicU32::new(0.0_f32.to_bits()),
            sum_sq_bits: AtomicU64::new(0.0_f64.to_bits()),
            count: AtomicU64::new(0),
        }
    }
}

impl MeterBus {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add one block to the running levels. Real-time safe: no allocation,
    /// no locks, no panics. Non-finite samples (NaN, infinity) are ignored;
    /// an empty block changes nothing.
    pub fn publish(&self, block: &[f32]) {
        let mut peak = 0.0_f32;
        let mut sum_sq = 0.0_f64;
        let mut count = 0_u64;
        for &s in block {
            if !s.is_finite() {
                continue;
            }
            let a = s.abs();
            peak = peak.max(a);
            sum_sq += f64::from(a) * f64::from(a);
            count += 1;
        }
        if count == 0 {
            return;
        }

        // `peak` is never negative (abs of a finite sample), and for
        // non-negative `f32` values the bit patterns, read as `u32`, sort in
        // the same order as the values. So an integer `fetch_max` on the bits
        // is a float max.
        self.peak_bits.fetch_max(peak.to_bits(), Ordering::Relaxed);

        // There is no atomic float add, so add with a compare-and-swap loop:
        // retry until no other thread changed the value in between.
        let mut current = self.sum_sq_bits.load(Ordering::Relaxed);
        loop {
            let new = (f64::from_bits(current) + sum_sq).to_bits();
            match self.sum_sq_bits.compare_exchange_weak(
                current,
                new,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(actual) => current = actual,
            }
        }

        // The count goes last with `Release`: a reader that sees this count
        // also sees the energy added above.
        self.count.fetch_add(count, Ordering::Release);
    }

    /// Peak and RMS (dBFS) of everything published since the last call, then
    /// start over. Returns -180 dBFS for both when nothing was published.
    ///
    /// The three values are swapped one by one, so a take that lands in the
    /// middle of a `publish` may move that block's energy into the next
    /// reading. Each reading is still finite, and nothing is lost over time.
    pub fn take(&self) -> Levels {
        self.take_raw().to_levels()
    }

    fn take_raw(&self) -> RawLevels {
        // Count first (`Acquire`, pairs with `publish`), then the energy.
        let count = self.count.swap(0, Ordering::Acquire);
        let sum_sq = f64::from_bits(self.sum_sq_bits.swap(0.0_f64.to_bits(), Ordering::Relaxed));
        let peak = f32::from_bits(self.peak_bits.swap(0.0_f32.to_bits(), Ordering::Relaxed));
        RawLevels {
            peak,
            sum_sq,
            count,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testsig::sine;
    use std::sync::Arc;
    use std::thread;

    const SR: f32 = 48_000.0;

    #[test]
    fn full_scale_square_is_zero_dbfs() {
        let bus = MeterBus::new();
        bus.publish(&[1.0, -1.0, 1.0, -1.0]);
        let l = bus.take();
        assert!(l.peak_db.abs() < 1e-4, "peak {}", l.peak_db);
        assert!(l.rms_db.abs() < 1e-4, "rms {}", l.rms_db);
    }

    #[test]
    fn half_amplitude_sine_levels() {
        // 1 kHz at 48 kHz: 48 samples per cycle, 4800 samples = 100 whole cycles.
        let bus = MeterBus::new();
        bus.publish(&sine(1000.0, 0.5, SR, 4800));
        let l = bus.take();
        assert!((l.peak_db - -6.02).abs() < 0.05, "peak {}", l.peak_db);
        assert!((l.rms_db - -9.03).abs() < 0.05, "rms {}", l.rms_db);
    }

    #[test]
    fn take_resets_to_the_floor() {
        let bus = MeterBus::new();
        assert_eq!(bus.take().peak_db, FLOOR_DB);
        bus.publish(&[0.5; 64]);
        assert!(bus.take().peak_db > -7.0);
        let l = bus.take();
        assert_eq!(l.peak_db, FLOOR_DB);
        assert_eq!(l.rms_db, FLOOR_DB);
    }

    #[test]
    fn peak_is_max_across_publishes() {
        let bus = MeterBus::new();
        bus.publish(&[0.1, -0.2]);
        bus.publish(&[0.05, -0.8]);
        bus.publish(&[0.3]);
        let l = bus.take();
        assert!(
            (l.peak_db - linear_to_db(0.8)).abs() < 1e-4,
            "peak {}",
            l.peak_db
        );
    }

    #[test]
    fn empty_and_non_finite_blocks_are_harmless() {
        let bus = MeterBus::new();
        bus.publish(&[]);
        bus.publish(&[f32::NAN, f32::INFINITY, f32::NEG_INFINITY]);
        assert_eq!(bus.take().rms_db, FLOOR_DB);
        bus.publish(&[0.5, f32::NAN]);
        bus.publish(&[]);
        let l = bus.take();
        assert!((l.peak_db - linear_to_db(0.5)).abs() < 1e-4);
        assert!((l.rms_db - linear_to_db(0.5)).abs() < 1e-4);
    }

    #[test]
    fn writer_and_reader_threads_agree_on_totals() {
        // "Audio" thread publishes square-wave blocks with a rising amplitude;
        // the "UI" thread takes in a loop. Every reading must be finite, and
        // the sum of all readings must match exactly what was published.
        const BLOCKS: usize = 5_000;
        const LEN: usize = 64;
        let amp = |i: usize| 0.1 + 0.8 * (i % 10) as f32 / 9.0;

        let bus = Arc::new(MeterBus::new());
        let writer = {
            let bus = Arc::clone(&bus);
            thread::spawn(move || {
                let mut block = [0.0_f32; LEN];
                for i in 0..BLOCKS {
                    let a = amp(i);
                    for (j, s) in block.iter_mut().enumerate() {
                        *s = if j % 2 == 0 { a } else { -a };
                    }
                    bus.publish(&block);
                }
            })
        };

        let mut total_count = 0_u64;
        let mut total_sum_sq = 0.0_f64;
        let mut max_peak = 0.0_f32;
        let mut check = |raw: RawLevels| {
            let l = raw.to_levels();
            assert!(l.peak_db.is_finite() && l.peak_db >= FLOOR_DB, "{l:?}");
            assert!(l.rms_db.is_finite() && l.rms_db >= FLOOR_DB, "{l:?}");
            total_count += raw.count;
            total_sum_sq += raw.sum_sq;
            max_peak = max_peak.max(raw.peak);
        };
        while !writer.is_finished() {
            check(bus.take_raw());
        }
        writer.join().expect("writer thread panicked");
        check(bus.take_raw());

        let expected_sum_sq: f64 = (0..BLOCKS)
            .map(|i| f64::from(amp(i)) * f64::from(amp(i)) * LEN as f64)
            .sum();
        assert_eq!(total_count, (BLOCKS * LEN) as u64);
        assert!(
            (total_sum_sq - expected_sum_sq).abs() < 1e-6 * expected_sum_sq,
            "{total_sum_sq} vs {expected_sum_sq}"
        );
        assert_eq!(max_peak, amp(9));
        assert_eq!(bus.take().peak_db, FLOOR_DB);
    }
}
