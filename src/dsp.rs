//! Basic DSP building blocks. Real-time safe: no allocation, no locks.

/// Convert decibels to a linear amplitude factor.
pub fn db_to_linear(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

/// Convert a linear amplitude to decibels (floored to avoid -inf).
pub fn linear_to_db(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}

/// Apply gain (in dB) to a block of samples in place.
pub fn apply_gain(block: &mut [f32], gain_db: f32) {
    let g = db_to_linear(gain_db);
    for s in block.iter_mut() {
        *s *= g;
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
