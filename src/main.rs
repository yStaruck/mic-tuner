mod dsp;

fn main() {
    println!("mic-tuner {}: placeholder (planning skeleton)", env!("CARGO_PKG_VERSION"));

    // Tiny demo of the DSP building blocks.
    let mut block = [0.1_f32; 4];
    dsp::apply_gain(&mut block, 6.0);
    println!("0.1 with +6 dB gain -> {:.3}", block[0]);

    // TODO(M1): list audio devices and run a passthrough with cpal.
    // TODO(M2): peak/RMS meter in dBFS.
    // TODO(M3): RNNoise (nnnoiseless) and biquad EQ.
    // TODO(M4): compressor and limiter.
    // TODO(M5): load presets from presets/*.json.
}
