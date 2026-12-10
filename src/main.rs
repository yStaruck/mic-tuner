mod biquad;
mod dsp;
mod meter;

fn main() {
    println!(
        "mic-tuner {}: placeholder (planning skeleton)",
        env!("CARGO_PKG_VERSION")
    );

    // Tiny demo of the DSP building blocks.
    let mut block = [0.1_f32; 4];
    dsp::apply_gain(&mut block, 6.0);
    let levels = meter::measure(&block);
    println!(
        "0.1 with +6 dB gain -> {:.3} (peak {:.1} dBFS, rms {:.1} dBFS)",
        block[0], levels.peak_db, levels.rms_db
    );

    // TODO(M1): list audio devices and run a passthrough with cpal.
    // TODO(M3): RNNoise (nnnoiseless) and biquad EQ.
    // TODO(M4): compressor and limiter.
    // TODO(M5): load presets from presets/*.json.
}
