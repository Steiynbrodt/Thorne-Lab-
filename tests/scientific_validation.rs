//! Fast benchmark gates with references independent of the production formulas.

use std::{f64::consts::PI, sync::atomic::AtomicBool};
use thorne_lab::{
    C, Config, G,
    causal::Legs,
    particles::{self, Integration, Kind, Launch},
    quantum_budget::MagneticBudget,
    research::{Evolution, stability_eigenvalue},
};

fn near(value: f64, expected: f64, absolute: f64) {
    assert!(
        (value - expected).abs() <= absolute,
        "value {value:e}; expected {expected:e}; abs tolerance {absolute:e}"
    );
}

#[test]
fn morris_thorne_throat_and_ultrastatic_radial_solution() {
    let radius = 1500.0;
    let extent = 5.0;
    let beta: f64 = 0.6;
    let run = Config {
        radius,
        extent,
        beta,
        ..Config::default()
    }
    .run()
    .unwrap();
    let throat = &run.points[run.points.len() / 2];
    let stress = C.powi(4) / (8.0 * PI * G * radius.powi(2));
    near(throat.rho / stress, -1.0, 1e-14);
    near(throat.pr / stress, -1.0, 1e-14);
    near(throat.pt / stress, 1.0, 1e-14);
    near(throat.kretschmann * radius.powi(4), 12.0, 1e-13);
    let light = 2.0 * extent * radius / C;
    let end = run.points.last().unwrap();
    near(end.light_time, light, 1e-12 * light);
    near(
        end.traveler.unwrap().proper_time,
        light * (1.0 - beta * beta).sqrt() / beta,
        1e-12 * light,
    );
    let legs = Legs::new(&run, C).unwrap();
    near(legs.threshold(), 1.0 + light, 1e-14);
    near(legs.route(0.0, -1.25).margin, light - 0.25, 1e-14);
}

#[test]
fn published_massless_ellis_instability_time() {
    // Gonzalez, Guzman & Sarbach I, Table I, gamma1=0. Rounded to 0.001.
    let eigenvalue = stability_eigenvalue(32.0, 4096).unwrap();
    near((-eigenvalue).sqrt().recip(), 0.846, 0.0005);
}

#[test]
fn dust_rest_energy_scales_inverse_comoving_volume() {
    let expansion = Evolution {
        hubble: 0.01,
        duration: 100.0,
    };
    let run = Config::default().run().unwrap();
    let epochs = expansion.solve(&run).unwrap();
    let start = &epochs[0];
    for epoch in &epochs {
        near(
            epoch.dust_density * epoch.scale.powi(3) / start.dust_density,
            1.0,
            3e-14,
        );
        near(
            epoch.ghost_density * epoch.scale.powi(2) / start.ghost_density,
            1.0,
            3e-14,
        );
    }
}

#[test]
fn null_turning_radius_follows_conserved_impact_parameter() {
    let extent: f64 = 5.0;
    let impact: f64 = 1.5;
    let launch = Launch {
        kind: Kind::Photon,
        x: -extent,
        heading_rad: (impact / extent.hypot(1.0)).asin(),
        ..Launch::default()
    };
    let experiment = particles::simulate(
        Config {
            extent,
            ..Config::default()
        },
        &[launch],
        Integration {
            duration_in_r_over_c: 20.0,
            tolerance: 1e-11,
            ..Integration::default()
        },
        String::new(),
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();
    let turn = experiment.trajectories[0]
        .events
        .iter()
        .find(|e| e.kind == particles::EventKind::RadialTurningPoint)
        .unwrap();
    near(turn.state.x, -(impact.powi(2) - 1.0).sqrt(), 1e-8);
}

#[test]
fn magnetic_budget_is_stationary_under_length_variation() {
    let radius: f64 = 532e-9;
    let model = MagneticBudget::calculate(2.0 * radius, 0.3, 1.064e-6).unwrap();
    let ell = model.crossing_time_s * C / PI;
    let gravitational = C.powi(4) * radius.powi(3) / G;
    let casimir = model.flux_quanta * 6.62607015e-34 * C / (16.0 * PI);
    near(casimir * ell / (2.0 * gravitational), 1.0, 5e-14);
    near(
        model.binding_energy_j / (gravitational / ell.powi(2) - casimir / ell),
        1.0,
        5e-14,
    );
}
