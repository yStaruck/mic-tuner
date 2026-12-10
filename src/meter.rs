//! Level meter helpers (values in dBFS).

use crate::dsp::linear_to_db;

/// Peak and RMS levels of one block, in dBFS.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Levels {
    pub peak_db: f32,
    pub rms_db: f32,
}

/// Measure a block. Returns very low values for silence or an empty block.
pub fn measure(block: &[f32]) -> Levels {
    if block.is_empty() {
        return Levels {
            peak_db: -180.0,
            rms_db: -180.0,
        };
    }
    let mut peak = 0.0_f32;
    let mut sum_sq = 0.0_f32;
    for &s in block {
        peak = peak.max(s.abs());
        sum_sq += s * s;
    }
    let rms = (sum_sq / block.len() as f32).sqrt();
    Levels {
        peak_db: linear_to_db(peak),
        rms_db: linear_to_db(rms),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_scale_is_zero_dbfs() {
        let l = measure(&[1.0, -1.0, 1.0, -1.0]);
        assert!(l.peak_db.abs() < 1e-4);
        assert!(l.rms_db.abs() < 1e-4);
    }

    #[test]
    fn silence_is_very_low() {
        assert!(measure(&[0.0; 16]).peak_db < -150.0);
    }
}
