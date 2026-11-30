//! Time-symmetric Einstein–ghost-scalar initial data in proper radial gauge.
//! See docs/collapse-formulation.md for the evolution formulation.

pub mod comparison;
pub mod evolution;
pub mod null_signal;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct InitialData {
    pub amplitude: f64,
    pub width: f64,
    pub extent: f64,
    pub intervals: usize,
}

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    clap::ValueEnum,
)]
#[serde(rename_all = "snake_case")]
pub enum InitialProfile {
    #[default]
    Compact,
    GaussianLogRadius,
}

pub struct SlicePoint {
    pub x: f64,
    pub radius: f64,
    pub scalar: f64,
    pub spatial_ricci: f64,
    pub expansion_plus: f64,
    pub expansion_minus: f64,
    pub hamiltonian_residual: f64,
}

pub struct Slice {
    pub points: Vec<SlicePoint>,
    pub fine_residual: f64,
    pub coarse_residual: f64,
}

impl InitialData {
    fn shape(self, x: f64, profile: InitialProfile) -> (f64, f64, f64) {
        let root = x.hypot(1.0);
        let s = x / self.width;
        if profile == InitialProfile::GaussianLogRadius {
            // González–Guzmán–Sarbach Eq. (19), centered, zero-mass background.
            let q = self.amplitude * (-s * s).exp();
            let qx = -2.0 * s * q / self.width;
            let qxx = (4.0 * s * s - 2.0) * q / self.width.powi(2);
            let scale = q.exp();
            return (
                root * scale,
                (x / root + root * qx) * scale,
                (root.powi(-3) + 2.0 * x / root * qx + root * (qxx + qx.powi(2))) * scale,
            );
        }
        let d = 1.0 - s * s;
        if d <= 0.0 {
            return (root, x / root, root.powi(-3));
        }
        (
            root + self.amplitude * d.powi(4),
            x / root - 8.0 * self.amplitude * s * d.powi(3) / self.width,
            root.powi(-3)
                + 8.0 * self.amplitude * d.powi(2) * (7.0 * s * s - 1.0) / self.width.powi(2),
        )
    }

    fn fields(self, x: f64, profile: InitialProfile) -> Result<(f64, f64, f64), String> {
        let (r, dr, ddr) = self.shape(x, profile);
        let ricci = -4.0 * ddr / r + 2.0 * (1.0 - dr.powi(2)) / r.powi(2);
        if r <= 0.0 || !ricci.is_finite() || ricci > 0.0 || x * dr < 0.0 {
            return Err(format!(
                "This bump does not admit the specified single-throat real ghost scalar at x={x:.5e}."
            ));
        }
        Ok((r, dr, ricci))
    }

    pub fn solve(self) -> Result<Slice, String> {
        self.solve_profile(InitialProfile::Compact)
    }

    pub fn solve_profile(self, profile: InitialProfile) -> Result<Slice, String> {
        if !(-0.25..=0.25).contains(&self.amplitude)
            || !(0.1..=32.0).contains(&self.width)
            || !(self.width..=100.0).contains(&self.extent)
            || !(64..=16384).contains(&self.intervals)
            || !self.intervals.is_multiple_of(2)
            || self.width < 16.0 * self.extent / self.intervals as f64
        {
            return Err("Use |amplitude| ≤ 0.25, width 0.1–32, width ≤ extent ≤ 100, and 64–16384 even intervals with at least eight intervals inside the half-width.".into());
        }
        let scan_width = if profile == InitialProfile::Compact {
            self.width
        } else {
            self.extent.min(8.0 * self.width)
        };
        // Scan independently of the output grid so narrow bumps get comparable validation.
        for i in 0..=4096 {
            self.fields(scan_width * i as f64 / 4096.0, profile)?;
        }
        if self.shape(0.0, profile).2 <= 0.0 {
            return Err("Initial data lack a strictly flaring throat.".into());
        }
        let h = 2.0 * self.extent / self.intervals as f64;
        let gradient = |x| {
            self.fields(x, profile)
                .map(|(_, _, ricci)| (-ricci / 2.0).sqrt())
        };
        let mut points = Vec::with_capacity(self.intervals + 1);
        let mut scalar = 0.0;
        let mut left = gradient(0.0)?;
        for i in 0..=self.intervals / 2 {
            let x = h * i as f64;
            let (radius, dr, spatial_ricci) = self.fields(x, profile)?;
            let right = gradient(x)?;
            if i > 0 {
                scalar += h * (left + 4.0 * gradient(x - h / 2.0)? + right) / 6.0;
            }
            left = right;
            let residual = |step: f64| {
                let l = self.shape(x - step, profile).0;
                let rr = self.shape(x + step, profile).0;
                let slope = (rr - l) / (2.0 * step);
                let second = (rr - 2.0 * radius + l) / step.powi(2);
                (-4.0 * second / radius
                    + 2.0 * (1.0 - slope.powi(2)) / radius.powi(2)
                    + 2.0 * right.powi(2))
                .abs()
            };
            points.push((
                SlicePoint {
                    x,
                    radius,
                    scalar,
                    spatial_ricci,
                    expansion_plus: 2.0 * dr / radius,
                    expansion_minus: -2.0 * dr / radius,
                    hamiltonian_residual: residual(h / 2.0),
                },
                residual(h),
            ));
        }
        let fine_residual = points
            .iter()
            .map(|(p, _)| p.hamiltonian_residual)
            .fold(0.0, f64::max);
        let coarse_residual = points.iter().map(|(_, r)| *r).fold(0.0, f64::max);
        let mirror = points
            .iter()
            .skip(1)
            .rev()
            .map(|(p, _)| SlicePoint {
                x: -p.x,
                radius: p.radius,
                scalar: -p.scalar,
                spatial_ricci: p.spatial_ricci,
                expansion_plus: p.expansion_minus,
                expansion_minus: p.expansion_plus,
                hamiltonian_residual: p.hamiltonian_residual,
            })
            .collect::<Vec<_>>();
        Ok(Slice {
            points: mirror
                .into_iter()
                .chain(points.into_iter().map(|(p, _)| p))
                .collect(),
            fine_residual,
            coarse_residual,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ellis_initial_slice_and_constraint_refinement() {
        for amplitude in [0.0, 0.005, -0.005] {
            let slice = InitialData {
                amplitude,
                width: 2.0,
                extent: 5.0,
                intervals: 1024,
            }
            .solve()
            .unwrap();
            let throat = &slice.points[512];
            assert_eq!(throat.radius, 1.0 + amplitude);
            assert_eq!(throat.expansion_plus, 0.0);
            assert!(slice.coarse_residual / slice.fine_residual > 3.7);
            assert!(
                slice
                    .points
                    .iter()
                    .all(|p| p.expansion_plus == -p.expansion_minus)
            );
            if amplitude == 0.0 {
                assert!((slice.points[1024].scalar - 5.0_f64.atan()).abs() < 1e-10);
                assert_eq!(throat.spatial_ricci, -2.0);
            }
        }
    }

    #[test]
    fn incompatible_geometry_is_rejected() {
        assert!(
            InitialData {
                amplitude: 0.25,
                width: 0.5,
                extent: 5.0,
                intervals: 1024
            }
            .solve()
            .is_err()
        );
    }
}
