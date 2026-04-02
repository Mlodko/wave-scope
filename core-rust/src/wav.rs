use std::fs::File;
use std::path::Path;

use anyhow::Result;
use hound::{SampleFormat, WavSpec, WavWriter};

/// Convert a normalized `f32` sample in the range [-1.0, 1.0] to a 16-bit PCM value.
fn float_to_i16(sample: f32) -> i16 {
    let clamped = sample.clamp(-1.0, 1.0);
    (clamped * i16::MAX as f32) as i16
}

/// Write a stereo WAV file from two normalized floating-point channels.
///
/// - `path`: output file path
/// - `sample_rate`: sample rate in Hz (e.g., 44100)
/// - `left`: left channel samples, expected in [-1.0, 1.0]
/// - `right`: right channel samples, expected in [-1.0, 1.0]
///
/// The channels must be the same length. Samples are written as 16-bit
/// signed integers in interleaved LRLRLR... order.
pub fn write_stereo_wav(path: &Path, sample_rate: u32, left: &[f32], right: &[f32]) -> Result<()> {
    if left.len() != right.len() {
        anyhow::bail!(
            "Left and right channel lengths differ: left={}, right={}",
            left.len(),
            right.len()
        );
    }

    let spec = WavSpec {
        channels: 2,
        sample_rate,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };

    let file = File::create(path)?;
    let mut writer = WavWriter::new(file, spec)?;

    for (&l, &r) in left.iter().zip(right.iter()) {
        writer.write_sample(float_to_i16(l))?;
        writer.write_sample(float_to_i16(r))?;
    }

    writer.finalize()?;
    Ok(())
}

/// Normalize both channels so the maximum absolute amplitude is <= target.
///
/// For example, target = 0.9 will scale everything so the loudest
/// sample is 0.9 in magnitude (leaving some headroom before clipping).
pub fn normalize_stereo(left: &mut [f32], right: &mut [f32], target: f32) {
    let mut max_amp = 0.0f32;
    for &v in left.iter().chain(right.iter()) {
        let a = v.abs();
        if a > max_amp {
            max_amp = a;
        }
    }

    if max_amp > 0.0 {
        let scale = target / max_amp;
        for v in left.iter_mut().chain(right.iter_mut()) {
            *v *= scale;
        }
    }
}
