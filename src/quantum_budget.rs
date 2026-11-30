//! Static Ellis energy budget and ideal parallel-plate Casimir comparison.

use crate::{C, G};
use std::f64::consts::PI;

const PLANCK: f64 = 6.626_070_15e-34;

pub struct Budget {
    pub support_energy_j: f64,
    pub throat_nec_j_m3: f64,
    pub casimir_nec_j_m3: f64,
    pub matching_gap_m: f64,
    pub equivalent_power_w: Option<f64>,
}

impl Budget {
    pub fn calculate(diameter_m: f64, gap_m: f64, interval_s: Option<f64>) -> Result<Self, String> {
        for (value, label) in [(diameter_m, "Diameter"), (gap_m, "Plate gap")]
            .into_iter()
            .chain(interval_s.map(|value| (value, "Budget interval")))
        {
            if !value.is_finite() || value <= 0.0 {
                return Err(format!("{label} must be positive and finite."));
            }
        }

        let radius = diameter_m / 2.0;
        // Integrate rho = -c^4 r0^2 / (8 pi G (l^2+r0^2)^2) over both ends.
        let support_energy_j = -(PI * C.powi(4) / (2.0 * G)) * radius;
        let throat_nec_j_m3 = -(C.powi(4) / (4.0 * PI * G)) / radius.powi(2);
        // Ideal plates have p_normal = 3 rho. Use the normal null direction.
        let casimir_coefficient = PI * PLANCK * C / 360.0;
        let casimir_nec_j_m3 = -casimir_coefficient / gap_m.powi(4);
        let matching_gap_m = (casimir_coefficient / throat_nec_j_m3.abs()).sqrt().sqrt();
        let equivalent_power_w = interval_s.map(|interval| support_energy_j.abs() / interval);
        if [
            support_energy_j.abs(),
            throat_nec_j_m3.abs(),
            casimir_nec_j_m3.abs(),
            matching_gap_m,
        ]
        .into_iter()
        .chain(equivalent_power_w)
        .any(|value| !value.is_finite() || value <= 0.0)
        {
            return Err("Budget exceeds the representable numeric range.".into());
        }
        Ok(Self {
            support_energy_j,
            throat_nec_j_m3,
            casimir_nec_j_m3,
            matching_gap_m,
            equivalent_power_w,
        })
    }

    pub const SCOPE: &str = "Energy is the integrated matter energy on the static Ellis slice. The ideal Casimir comparison matches one local stress component and omits the plates' stress-energy. Actual source and sustaining power remain undetermined.";
}

/// Leading-order magnetic Casimir throat in the small mouth-separation regime.
pub struct MagneticBudget {
    pub flux_quanta: f64,
    pub pair_rest_energy_j: f64,
    pub binding_energy_j: f64,
    pub photon_energy_j: f64,
    pub crossing_time_s: f64,
}

impl MagneticBudget {
    pub const SCOPE: &str = "Leading-order magnetic Casimir model with a charged massless fermion. Assumes large flux and mouth separation much larger than the radius and much smaller than the throat time scale times c. Formation, beam coupling, stability under loading, and sustaining watts are undetermined.";

    /// Exterior wavelength at which a single photon has the binding energy magnitude.
    pub fn binding_energy_wavelength_m(&self) -> f64 {
        PLANCK * C / self.binding_energy_j.abs()
    }

    pub fn calculate(diameter_m: f64, coupling: f64, wavelength_m: f64) -> Result<Self, String> {
        if [diameter_m, coupling, wavelength_m]
            .into_iter()
            .any(|value| !value.is_finite() || value <= 0.0)
        {
            return Err(
                "Diameter, gauge coupling and wavelength must be positive and finite.".into(),
            );
        }
        let radius = diameter_m / 2.0;
        let hbar = PLANCK / (2.0 * PI);
        let planck_length = (hbar * G / C.powi(3)).sqrt();
        // MMP equations (2.3), (5.31) and (5.42), converted to SI.
        let flux_quanta = coupling * radius / (PI.sqrt() * planck_length);
        let throat_scale_m = 16.0 * radius.powi(3) / (flux_quanta * planck_length.powi(2));
        let binding_energy_j = -hbar * C * flux_quanta / (16.0 * throat_scale_m);
        let pair_rest_energy_j = 2.0 * radius * C.powi(4) / G;
        let crossing_time_s = PI * throat_scale_m / C;
        let photon_energy_j = PLANCK * C / wavelength_m;
        if [
            flux_quanta,
            pair_rest_energy_j,
            -binding_energy_j,
            crossing_time_s,
            photon_energy_j,
            PLANCK * C / binding_energy_j.abs(),
        ]
        .into_iter()
        .any(|value| !value.is_finite() || value <= 0.0)
        {
            return Err("Magnetic budget exceeds the representable numeric range.".into());
        }
        // Screen for large flux and room for an intermediate separation scale.
        if flux_quanta < 100.0 || throat_scale_m / radius < 100.0 {
            return Err(
                "The large-flux, separated-mouth approximation is outside its screening range."
                    .into(),
            );
        }
        Ok(Self {
            flux_quanta,
            pair_rest_energy_j,
            binding_energy_j,
            photon_energy_j,
            crossing_time_s,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optical_magnetic_budget_obeys_large_flux_scaling() {
        let optical = MagneticBudget::calculate(1064e-9, 0.3, 1064e-9).unwrap();
        let larger = MagneticBudget::calculate(2128e-9, 0.3, 1064e-9).unwrap();
        assert!((larger.crossing_time_s / optical.crossing_time_s - 4.0).abs() < 1e-12);
        assert!((larger.binding_energy_j / optical.binding_energy_j - 0.5).abs() < 1e-12);
        let equality_wavelength = optical.binding_energy_wavelength_m();
        assert!((equality_wavelength - 0.0298702).abs() < 1e-7);
        let at_equality = MagneticBudget::calculate(1064e-9, 0.3, equality_wavelength).unwrap();
        assert!((at_equality.photon_energy_j / optical.binding_energy_j.abs() - 1.0).abs() < 1e-12);
        assert!(MagneticBudget::calculate(1e-35, 0.3, 1064e-9).is_err());
    }
}
