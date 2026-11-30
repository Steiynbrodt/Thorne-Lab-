//! Regular gauge-invariant Ellis radial mode (linearized ghost-scalar equations).

use crate::{C, Run, research::ground_eigenvalue};

pub struct Mode {
    pub eigenvalue: f64,
    pub growth_per_s: f64,
    pub points: Vec<(f64, f64)>,
}

impl Mode {
    pub fn solve(run: &Run) -> Result<Self, String> {
        if !run.ellis_benchmark {
            return Err(
                "The radial mode requires the ultrastatic Ellis ghost-scalar benchmark (a = 0)."
                    .into(),
            );
        }
        let (extent, intervals) = (32.0, 4096);
        let dx = 2.0 * extent / intervals as f64;
        let eigenvalue = ground_eigenvalue(extent, intervals);
        let centre = intervals / 2;
        // Integrate inward from the decaying Dirichlet tail, then reflect
        // the even ground state and use its throat value as normalization.
        let mut wave = vec![0.0; intervals + 1];
        wave[intervals - 1] = 1.0;
        for i in (centre + 1..intervals).rev() {
            let x = (i - centre) as f64 * dx;
            wave[i - 1] = (2.0 + dx * dx * (potential(x) - eigenvalue)) * wave[i] - wave[i + 1];
        }
        let points = (0..=intervals)
            .map(|i| {
                let x = (i as f64 - centre as f64) * dx;
                (x, wave[centre + i.abs_diff(centre)] / wave[centre])
            })
            .collect();
        Ok(Self {
            eigenvalue,
            growth_per_s: (-eigenvalue).sqrt() * C / run.config.radius,
            points,
        })
    }

    /// Duration until the chosen amplitude cap for the linear demonstration.
    pub fn duration(&self, initial: f64, cap: f64) -> Option<f64> {
        (initial.is_finite()
            && cap.is_finite()
            && initial != 0.0
            && initial.abs() < cap
            && cap <= 0.1)
            .then(|| (cap.ln() - initial.abs().ln()) / self.growth_per_s)
    }

    pub fn amplitude(&self, initial: f64, time_s: f64) -> f64 {
        (initial.abs().ln() + self.growth_per_s * time_s)
            .exp()
            .copysign(initial)
    }
}

fn potential(x: f64) -> f64 {
    -3.0 / (1.0 + x * x).powi(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Config;

    #[test]
    fn even_mode_obeys_discrete_operator_and_exponential_law() {
        let mode = Mode::solve(&Config::default().run().unwrap()).unwrap();
        let dx = mode.points[1].0 - mode.points[0].0;
        let residual = mode
            .points
            .windows(3)
            .map(|p| {
                let (x, f) = p[1];
                (-(p[0].1 - 2.0 * f + p[2].1) / dx.powi(2) + (potential(x) - mode.eigenvalue) * f)
                    .abs()
            })
            .fold(0.0, f64::max);
        assert!(residual < 1e-8, "{residual}");
        assert_eq!(mode.points[2048].1, 1.0);
        let duration = mode.duration(-1e-6, 0.01).unwrap();
        assert!((mode.amplitude(-1e-6, duration) + 0.01).abs() < 1e-14);
    }
}
