//! Scientific diagnostics for static, reflection-symmetric wormhole geometries.

pub mod causal;
pub mod collapse;
mod config;
pub mod geometry;
pub mod linear_mode;
pub mod output_path;
pub mod particles;
pub mod quantum_budget;
mod radial;
pub mod replay;
mod report;
pub mod research;
pub mod timeline;
pub mod units;

pub use config::Config;
pub use radial::{Passage, Point, Run, Traveler};

pub const C: f64 = 299_792_458.0;
pub const G: f64 = 6.67430e-11;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{EllisShape, StaticGeometry};
    use std::f64::consts::PI;

    fn close(actual: f64, expected: f64) {
        assert!(
            (actual / expected - 1.0).abs() < 1e-10,
            "{actual} vs {expected}"
        );
    }

    #[test]
    fn pdf_ultrastatic_benchmark_and_radial_crossing() {
        let cfg = Config {
            extent: 3.0,
            radius: 1000.0,
            ..Config::default()
        };
        let run = cfg.run().unwrap();
        let throat = run.points[run.points.len() / 2];
        let end = run.points.last().unwrap();
        let traveler = end.traveler.unwrap();
        close(end.r, 10.0_f64.sqrt() * cfg.radius);
        close(end.z, 3.0_f64.asinh() * cfg.radius);
        close(
            throat.nec(),
            -C.powi(4) / (4.0 * PI * G * cfg.radius.powi(2)),
        );
        close(throat.kretschmann, 12.0 / cfg.radius.powi(4));
        close(throat.spatial_ricci, -2.0 / cfg.radius.powi(2));
        close(end.light_time, 2.0 * end.l / C);
        close(traveler.time, end.light_time / cfg.beta);
        close(
            traveler.proper_time,
            traveler.time * (1.0 - cfg.beta.powi(2)).sqrt(),
        );
    }

    #[test]
    fn redshift_barrier_turns_slow_massive_probes_but_passes_light() {
        let cfg = Config {
            redshift: 0.25,
            ..Config::default()
        };
        let run = cfg.run().unwrap();
        let Passage::Turns { l } = run.passage else {
            panic!("expected a turn");
        };
        assert!((-cfg.extent * cfg.radius..0.0).contains(&l));
        let shape = EllisShape::new(cfg.redshift);
        let launch = -0.5 * (-cfg.beta.powi(2)).ln_1p();
        let endpoint_phi = shape.sample(cfg.extent).phi;
        let turning_phi = shape.sample(l / cfg.radius).phi;
        assert!((launch + (endpoint_phi - turning_phi)).abs() < 1e-12);
        assert!(run.points.last().unwrap().light_time > 0.0);
    }
    #[test]
    fn alternative_shape_reuses_radial_diagnostics_and_preserves_benchmark_scope() {
        use crate::geometry::MetricSample;

        struct BroaderThroat;

        impl StaticGeometry for BroaderThroat {
            fn sample(&self, x: f64) -> MetricSample {
                let h = x.hypot(2.0);
                MetricSample {
                    radius_ratio: h - 1.0,
                    radius_prime: x / h,
                    radius_second: 4.0 / h.powi(3),
                    embedding_ratio: 2.0 * (x / 2.0).asinh(),
                    phi: 0.0,
                    phi_prime: 0.0,
                    phi_second: 0.0,
                }
            }
        }

        let cfg = Config::default();
        let run = cfg.run_with_geometry(&BroaderThroat).unwrap();
        let throat = run.points[run.points.len() / 2];
        close(throat.r, cfg.radius);
        close(
            throat.nec(),
            -C.powi(4) / (8.0 * PI * G * cfg.radius.powi(2)),
        );
        assert_eq!(run.flare_out_slope, 0.0);
        assert_eq!(run.passage, Passage::Crosses);
        assert!(run.summary().contains("Custom geometry"));
        assert!(research::stability(&run).is_err());
    }
}
