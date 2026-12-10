#![allow(dead_code)] // Used by tests now; the audio pipeline (M1) will call these.
//! Basic DSP building blocks. Real-time safe: no allocation, no locks.

/// Convert decibels to a linear amplitude factor.
pub fn db_to_linear(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

/// Convert a linear amplitude to decibels (floored to avoid -inf).
pub fn linear_to_db(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}

/// Lowest input gain the app allows, in dB.
pub const MIN_GAIN_DB: f32 = -20.0;
/// Highest input gain the app allows, in dB.
pub const MAX_GAIN_DB: f32 = 40.0;

/// Keep a user-provided gain inside the safe range
/// [`MIN_GAIN_DB`, `MAX_GAIN_DB`]. `NaN` becomes 0 dB (no change).
pub fn clamp_gain_db(gain_db: f32) -> f32 {
    if gain_db.is_nan() {
        return 0.0;
    }
    gain_db.clamp(MIN_GAIN_DB, MAX_GAIN_DB)
}

/// Apply gain (in dB) to a block of samples in place.
pub fn apply_gain(block: &mut [f32], gain_db: f32) {
    let g = db_to_linear(gain_db);
    for s in block.iter_mut() {
        *s *= g;
    }
}

/// Smoothly ramps the gain toward a target, so changing the gain
/// while audio is running does not cause clicks.
///
/// The gain moves in a straight line (in linear amplitude) and reaches
/// the target after `ramp_ms` milliseconds.
pub struct GainSmoother {
    current: f32,
    target: f32,
    step: f32,
    ramp_samples: u32,
    remaining: u32,
}

impl GainSmoother {
    /// Create a smoother that starts at `initial_db`.
    pub fn new(initial_db: f32, ramp_ms: f32, sample_rate: f32) -> Self {
        let g = db_to_linear(initial_db);
        let ramp_samples = (ramp_ms.max(0.0) * 0.001 * sample_rate).round().max(1.0) as u32;
        Self {
            current: g,
            target: g,
            step: 0.0,
            ramp_samples,
            remaining: 0,
        }
    }

    /// Set a new target gain in dB. The ramp restarts from the current value.
    pub fn set_target_db(&mut self, gain_db: f32) {
        self.target = db_to_linear(gain_db);
        self.remaining = self.ramp_samples;
        self.step = (self.target - self.current) / self.ramp_samples as f32;
    }

    /// Current linear gain.
    pub fn current(&self) -> f32 {
        self.current
    }

    /// Apply the (ramping) gain to a block in place.
    pub fn process(&mut self, block: &mut [f32]) {
        for s in block.iter_mut() {
            if self.remaining > 0 {
                self.current += self.step;
                self.remaining -= 1;
                if self.remaining == 0 {
                    self.current = self.target;
                }
            }
            *s *= self.current;
        }
    }
}

/// Simple noise gate with hysteresis and one-pole smoothing.
pub struct NoiseGate {
    open_db: f32,
    close_db: f32,
    attack_coef: f32,
    release_coef: f32,
    gain: f32,
    is_open: bool,
}

impl NoiseGate {
    pub fn new(
        threshold_db: f32,
        hysteresis_db: f32,
        attack_ms: f32,
        release_ms: f32,
        sample_rate: f32,
    ) -> Self {
        let coef = |ms: f32| 1.0 - (-1.0 / (ms.max(0.1) * 0.001 * sample_rate)).exp();
        Self {
            open_db: threshold_db,
            close_db: threshold_db - hysteresis_db,
            attack_coef: coef(attack_ms),
            release_coef: coef(release_ms),
            gain: 0.0,
            is_open: false,
        }
    }

    /// Process a block in place.
    pub fn process(&mut self, block: &mut [f32]) {
        for s in block.iter_mut() {
            let level = linear_to_db(s.abs());
            if self.is_open {
                if level < self.close_db {
                    self.is_open = false;
                }
            } else if level > self.open_db {
                self.is_open = true;
            }
            let target = if self.is_open { 1.0 } else { 0.0 };
            let coef = if target > self.gain {
                self.attack_coef
            } else {
                self.release_coef
            };
            self.gain += (target - self.gain) * coef;
            *s *= self.gain;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_db_is_about_double() {
        assert!((db_to_linear(6.0) - 1.9953).abs() < 1e-3);
    }

    #[test]
    fn gain_scales_samples() {
        let mut b = [0.5, -0.5];
        apply_gain(&mut b, 0.0);
        assert_eq!(b, [0.5, -0.5]);
    }

    #[test]
    fn clamp_keeps_values_in_range() {
        assert_eq!(clamp_gain_db(-50.0), MIN_GAIN_DB);
        assert_eq!(clamp_gain_db(100.0), MAX_GAIN_DB);
        assert_eq!(clamp_gain_db(12.5), 12.5);
        assert_eq!(clamp_gain_db(f32::NAN), 0.0);
        assert_eq!(clamp_gain_db(f32::INFINITY), MAX_GAIN_DB);
    }

    #[test]
    fn smoother_reaches_target_after_ramp() {
        // 10 ms at 48 kHz = 480 samples.
        let mut sm = GainSmoother::new(0.0, 10.0, 48_000.0);
        sm.set_target_db(-6.0206); // half amplitude
        let mut block = vec![1.0_f32; 480];
        sm.process(&mut block);
        assert!((sm.current() - 0.5).abs() < 1e-4);
        assert!((block[479] - 0.5).abs() < 1e-4);
    }

    #[test]
    fn smoother_has_no_jumps() {
        let mut sm = GainSmoother::new(0.0, 10.0, 48_000.0);
        sm.set_target_db(-40.0);
        let mut block = vec![1.0_f32; 600];
        sm.process(&mut block);
        // Each step is tiny: no click.
        let max_jump = block
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0_f32, f32::max);
        assert!(max_jump < 0.01, "max jump {max_jump}");
    }

    #[test]
    fn gate_silences_quiet_signal() {
        let mut gate = NoiseGate::new(-40.0, 4.0, 5.0, 50.0, 48_000.0);
        let mut quiet = vec![0.001_f32; 4800]; // about -60 dBFS
        gate.process(&mut quiet);
        assert!(quiet.iter().all(|s| s.abs() < 1e-3));
    }

    #[test]
    fn gate_passes_loud_signal() {
        let mut gate = NoiseGate::new(-40.0, 4.0, 5.0, 50.0, 48_000.0);
        let mut loud = vec![0.5_f32; 4800];
        gate.process(&mut loud);
        assert!(loud[4799] > 0.45);
    }
}
