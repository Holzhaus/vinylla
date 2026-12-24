// Copyright (c) 2026 Jan Holthuis <holthuis.jan@gmail.com> et al.
//
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy
// of the MPL was not distributed with this file, You can obtain one at
// http://mozilla.org/MPL/2.0/.
//
// SPDX-License-Identifier: MPL-2.0

//! Helper Utilities

/// Discrete-time implementation of a simple RC low-pass filter to calculate the exponential
/// weighted moving average.
#[derive(Debug, Clone, PartialEq)]
pub struct ExponentialWeightedMovingAverage {
    /// The smoothed last output.
    pub last_output: i32,

    /// The smoothing factor (commonly named α in literature). Needs to be in range 0.0 − 1.0.
    /// (inclusive).
    pub smoothing_factor: f64,
}

impl ExponentialWeightedMovingAverage {
    pub fn new(time_constant: f64, sample_rate_hz: f64) -> Self {
        let last_output = 0;
        let smoothing_factor = Self::calculate_smoothing_factor(time_constant, sample_rate_hz);
        ExponentialWeightedMovingAverage {
            last_output,
            smoothing_factor,
        }
    }

    /// Calculate the smoothing factor.
    ///
    /// Using the time constant RC and and the sample rate f_s, this calculates the
    /// smoothing factor α:
    ///
    /// Δ_T = 1/f_s
    /// α = Δ_T / (RC + Δ_T)
    ///
    /// where Δ_T is the sampling period.
    fn calculate_smoothing_factor(time_constant: f64, sample_rate_hz: f64) -> f64 {
        let sampling_period_secs = 1f64 / sample_rate_hz;
        sampling_period_secs / (time_constant + sampling_period_secs)
    }

    /// Calculate the difference between the current input and last output value.
    pub fn difference_to(&self, input: i32) -> i32 {
        input - self.last_output
    }

    /// Calculate the next smoothed value.
    ///
    /// This calculates the next smoothed value yᵢ using the previous smoothed value yᵢ₋₁, the
    /// current unsmoothed value xᵢ and the smoothing factor α:
    ///
    /// yᵢ = α ⋅ xᵢ + (1 − α) ⋅ yᵢ₋₁
    ///
    /// To avoid unnecessary floating point calculations, the above equation can be written as:
    ///
    /// yᵢ = α ⋅ xᵢ + (1 − α) ⋅ yᵢ₋₁
    /// = α ⋅ xᵢ + yᵢ₋₁ − α ⋅ yᵢ₋₁
    /// = yᵢ₋₁ + α ⋅ xᵢ − α ⋅ yᵢ₋₁
    /// = yᵢ₋₁ + alpha ⋅ (xᵢ − yᵢ₋₁)
    pub fn smoothen(&self, input: i32) -> i32 {
        self.last_output + (self.smoothing_factor * self.difference_to(input) as f64) as i32
    }

    /// Calculate the next smoothed value and store it.
    pub fn process(&mut self, input: i32) -> i32 {
        self.last_output = self.smoothen(input);
        self.last_output
    }
}

/// Calculate the sine and cosine for a position within a cycle (in range 0.0 − 1.0).
///
/// This is equivalent to `(2.0 * PI * cycle_position).sin_cos()`, which is only available in the
/// standard library. The error is far below the resolution of 16-bit samples.
pub fn sin_cos_of_cycle(cycle_position: f64) -> (f64, f64) {
    // Express the angle as the sum of a multiple of 90° and a remainder x between −45° and 45°
    let quarters = cycle_position * 4.0;
    let nearest_quarter = (quarters + 0.5) as i32;
    let x = (quarters - f64::from(nearest_quarter)) * core::f64::consts::FRAC_PI_2;

    // The Taylor series converge quickly for these small angles:
    //
    // sin(x) = x − x³/3! + x⁵/5! − …
    // cos(x) = 1 − x²/2! + x⁴/4! − …
    //
    // The nested form avoids calculating powers and factorials. Each divisor is the factor between
    // two consecutive factorials, e.g., 5!/3! = 4 ⋅ 5 = 20.
    let square = x * x;
    let sin = [110.0, 72.0, 42.0, 20.0, 6.0]
        .iter()
        .fold(1.0, |sum, divisor| 1.0 - square / divisor * sum)
        * x;
    let cos = [132.0, 90.0, 56.0, 30.0, 12.0, 2.0]
        .iter()
        .fold(1.0, |sum, divisor| 1.0 - square / divisor * sum);

    // Rotate the result by the multiple of 90°
    match nearest_quarter % 4 {
        0 => (sin, cos),
        1 => (cos, -sin),
        2 => (-sin, -cos),
        _ => (-cos, sin),
    }
}

#[cfg(test)]
mod test {
    use super::sin_cos_of_cycle;
    use core::f64::consts::PI;

    #[test]
    fn test_sin_cos_of_cycle() {
        const STEPS: u32 = 100_000;
        for i in 0..=STEPS {
            let cycle_position = f64::from(i) / f64::from(STEPS);
            let (sin, cos) = sin_cos_of_cycle(cycle_position);
            let (expected_sin, expected_cos) = (2.0 * PI * cycle_position).sin_cos();
            assert!((sin - expected_sin).abs() < 1e-10, "sin: {cycle_position}");
            assert!((cos - expected_cos).abs() < 1e-10, "cos: {cycle_position}");
        }
    }
}
