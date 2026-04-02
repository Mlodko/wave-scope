use std::f32::{self, consts::TAU};

use num_complex::Complex32;
use rustfft::{FftPlanner, num_traits::Zero};
use usvg::tiny_skia_path::Point;

struct BoundingBox {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32
}

impl BoundingBox {
    pub fn new() -> Self {
        Self {
            min_x: f32::INFINITY,
            min_y: f32::INFINITY,
            max_x: f32::NEG_INFINITY,
            max_y: f32::NEG_INFINITY
        }
    }
    
    pub fn width(&self) -> f32 {
        (self.max_x - self.min_x).max(1e-6)
    }
    
    pub fn height(&self) -> f32 {
        (self.max_y - self.min_y).max(1e-6)
    }
    
    pub fn max_extent(&self) -> f32 {
        self.height().max(self.width())
    }
    
    pub fn center(&self) -> (f32, f32) {
        (0.5 * (self.min_x + self.max_x), 0.5 * (self.min_y + self.max_y))
    }
}

impl From<&[Point]> for BoundingBox {
    fn from(value: &[Point]) -> Self {
        let mut bound = Self::new();
        for p in value {
            let x = p.x;
            let y = p.y;
            
            if x < bound.min_x {
                bound.min_x = x;
            } 
            if x > bound.max_x {
                bound.max_x = x;
            }
            
            if y < bound.min_y {
                bound.min_y = y;
            } 
            if y > bound.max_y {
                bound.max_y = y;
            }
        }
        bound
    }
}

#[derive(Debug, Clone, Copy)]
struct NormalizedPoint {
    pub x: f32,
    pub y: f32
}

impl NormalizedPoint {
    pub fn normalize_points(points: &[Point]) -> Vec<Self> {
        let bounds = BoundingBox::from(points);
        
        let scale = 2.0 / bounds.max_extent();
        let (center_x, center_y) = bounds.center();
        
        let out = points.iter()
            .map(|p| {
                let new_x = (p.x - center_x) * scale;
                let new_y = (p.y - center_y) * scale;
                
                NormalizedPoint {
                    x: new_x,
                    y: new_y
                }
            }).collect();
        out
    }
}

/// Convert (x, y) points into a complex-valued series z_k = x_k + i y_k.
///
/// Assumes `points` represent one period of the drawing (a closed
/// loop or near-closed path). The order of points determines the
/// ordering of samples over the period.
pub fn points_to_complex(points: &[Point]) -> Vec<Complex32> {
    let points = NormalizedPoint::normalize_points(points);
    points.iter().map(|p| Complex32::new(p.x, p.y)).collect()
}

/// Compute the forward FFT of a complex series.
///
/// Returns a vector of length N with frequency bins 0..N-1.
///
/// Panics if `series` is empty.
pub fn compute_fft(series: &[Complex32]) -> Vec<Complex32> {
    let n = series.len();
    assert!(n > 0, "compute_fft: series must not be empty");

    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(n);

    let mut buffer = series.to_vec();
    fft.process(&mut buffer);
    buffer
}

/// Select the K largest-magnitude Fourier components from the spectrum.
///
/// - `spectrum`: output of `compute_fft`.
/// - `k`: number of components to keep.
///
/// Returns a vector of `(frequency_index, coefficient)` where:
/// - `frequency_index` is in the signed range `[-N/2, N/2)`
/// - `coefficient` is already scaled by `1/N` for direct synthesis via:
///
///   z(t) ≈ Σ C_n * exp(i 2π n t),  t ∈ [0, 1)
///
/// Panics if `spectrum` is empty.
pub fn select_top_components(spectrum: &[Complex32], k: usize) -> Vec<(isize, Complex32)> {
    let n = spectrum.len() as isize;
    assert!(n > 0, "select_top_components: spectrum must not be empty");

    // Map FFT bin index [0..N-1] to signed frequency index.
    let to_freq = |bin: isize| -> isize { if bin <= n / 2 { bin } else { bin - n } };

    let mut comps: Vec<(isize, Complex32)> = spectrum
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let freq = to_freq(i as isize);
            // Scale by N so that z(t) ≈ Σ C_n * e^{i 2π n t}
            (freq, c / (n as f32))
        })
        .collect();

    // Sort by descending magnitude
    comps.sort_by(|a, b| {
        b.1.norm()
            .partial_cmp(&a.1.norm())
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    if comps.len() > k {
        comps.truncate(k);
    }
    comps
}

/// Synthesize time-domain (x(t), y(t)) from selected Fourier components.
///
/// - `components`: (frequency_index, coefficient) from `select_top_components`.
/// - `total_samples`: how many samples to generate for one full period.
/// - `loops`: how many full drawing loops to fit into the signal duration.
///
/// Returns `(left, right)` as `f32` arrays. Values may exceed [-1, 1]
/// depending on the coefficients; caller may want to normalize.
pub fn synthesize_from_components(
    components: &[(isize, Complex32)],
    total_samples: usize,
    loops: u32,
) -> (Vec<f32>, Vec<f32>) {
    let mut left = vec![0.0f32; total_samples];
    let mut right = vec![0.0f32; total_samples];

    let loops_f = loops as f32;

    for j in 0..total_samples {
        // Overall phase goes from 0..loops over the entire buffer.
        // We then wrap it into [0, 1) for the Fourier series.
        let phase = (j as f32 / total_samples as f32) * loops_f;
        let t = phase.fract();

        let mut z = Complex32::zero();
        for &(freq, c) in components {
            let angle = TAU * freq as f32 * t;
            let e = Complex32::new(angle.cos(), angle.sin());
            z += c * e;
        }

        left[j] = z.re;
        right[j] = z.im;
    }

    (left, right)
}

/// High-level helper: from spatial points to epicycle-based stereo signal.
///
/// - `points`: spatial samples of the curve over one loop.
/// - `k_components`: how many Fourier components to keep.
/// - `total_samples`: number of audio samples to generate.
/// - `loops`: how many full drawing loops to fit into the signal duration.
///
/// Returns `(left, right)` as `f32` arrays.
/// Panics if `points` is empty.
pub fn generate_epicycle_signal(
    points: &[Point],
    k_components: usize,
    total_samples: usize,
    loops: u32,
) -> (Vec<f32>, Vec<f32>) {
    assert!(
        !points.is_empty(),
        "generate_epicycle_signal: points must not be empty"
    );

    let complex_series = points_to_complex(points);
    let spectrum = compute_fft(&complex_series);
    let components = select_top_components(&spectrum, k_components);

    synthesize_from_components(&components, total_samples, loops)
}
