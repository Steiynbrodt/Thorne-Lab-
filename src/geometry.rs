//! Geometry extension interface and shared orthonormal curvature formulas.

use crate::{C, G, Point};
use std::f64::consts::PI;

/// A smooth, static, spherical geometry in the coordinate x = l/r₀.
///
/// The radial solver assumes reflection symmetry, a single minimum of the
/// areal radius at x = 0, and a redshift potential monotone on x ≥ 0.
/// Models also supply a Euclidean embedding for the equatorial slice.
/// Implementations are responsible for these conditions throughout the
/// requested domain. The solver checks sampled values and the throat.
pub trait StaticGeometry {
    fn sample(&self, x: f64) -> MetricSample;
}

/// Local metric data using the throat radius r₀ as the length unit.
/// Primes denote derivatives with respect to x = l/r₀.
#[derive(Clone, Copy, Debug)]
pub struct MetricSample {
    pub radius_ratio: f64,
    pub radius_prime: f64,
    pub radius_second: f64,
    pub embedding_ratio: f64,
    pub phi: f64,
    pub phi_prime: f64,
    pub phi_second: f64,
}

/// The built-in b(r) = r₀²/r family with Φ = a r₀/r.
#[derive(Clone, Copy, Debug)]
pub struct EllisShape {
    amplitude: f64,
}

impl EllisShape {
    pub fn new(amplitude: f64) -> Self {
        Self { amplitude }
    }
}

impl StaticGeometry for EllisShape {
    fn sample(&self, x: f64) -> MetricSample {
        let u = 1.0 / x.hypot(1.0);
        MetricSample {
            radius_ratio: 1.0 / u,
            radius_prime: x * u,
            radius_second: u.powi(3),
            embedding_ratio: x.asinh(),
            phi: self.amplitude * u,
            phi_prime: -self.amplitude * x * u.powi(3),
            phi_second: self.amplitude * (2.0 * x * x - 1.0) * u.powi(5),
        }
    }
}

pub(crate) fn diagnose(x: f64, r0: f64, sample: MetricSample) -> Result<(Point, [f64; 4]), String> {
    let MetricSample {
        radius_ratio: r,
        radius_prime: dr,
        radius_second: ddr,
        embedding_ratio,
        phi,
        phi_prime,
        phi_second,
    } = sample;
    let lapse = phi.exp();
    if ![
        r,
        dr,
        ddr,
        embedding_ratio,
        phi,
        phi_prime,
        phi_second,
        lapse,
    ]
    .iter()
    .all(|v| v.is_finite())
        || r < 1.0
        || lapse <= 0.0
    {
        return Err(format!("Invalid metric sample at l/r₀ = {x:.6e}."));
    }

    let scale = r0.powi(-2);
    // Orthonormal Riemann components 0101, 0202, 1212, 2323.
    let a = scale * (phi_second + phi_prime.powi(2));
    let b = scale * phi_prime * dr / r;
    let c = -scale * ddr / r;
    let d = scale * (1.0 - dr.powi(2)) / r.powi(2);
    let si = C.powi(4) / (8.0 * PI * G);
    let point = Point {
        l: x * r0,
        r: r0 * r,
        z: r0 * embedding_ratio,
        lapse,
        rho: si * (2.0 * c + d),
        pr: si * (2.0 * b - d),
        pt: si * (a + b - c),
        ricci: 2.0 * (-a - 2.0 * b + 2.0 * c + d),
        spatial_ricci: 2.0 * (2.0 * c + d),
        kretschmann: 4.0 * (a.powi(2) + 2.0 * b.powi(2) + 2.0 * c.powi(2) + d.powi(2)),
        light_time: 0.0,
        traveler: None,
    };
    if ![
        point.r,
        point.z,
        point.rho,
        point.pr,
        point.pt,
        point.nec(),
        point.ricci,
        point.spatial_ricci,
        point.kretschmann,
    ]
    .iter()
    .all(|v| v.is_finite())
    {
        return Err(format!("Metric diagnostics overflow at l/r₀ = {x:.6e}."));
    }
    Ok((point, [a, b, c, d]))
}
