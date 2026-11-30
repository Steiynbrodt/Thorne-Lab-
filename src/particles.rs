//! Equatorial test geodesics in the static, spherical Morris–Thorne family.

use crate::{
    C, Config,
    geometry::{EllisShape, StaticGeometry},
};
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{BufReader, BufWriter, Read, Write},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

const MAX_STEPS: usize = 200_000;
pub const COORDINATE_TIME: &str = "Static coordinate time t at infinity [s]";

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    Massive,
    Photon,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Launch {
    pub id: String,
    pub kind: Kind,
    pub mass_kg: f64,
    pub x: f64,
    pub azimuth_rad: f64,
    pub beta: f64,
    pub heading_rad: f64,
    pub start_s: f64,
    pub color_rgb: [u8; 3],
}

impl Default for Launch {
    fn default() -> Self {
        Self {
            id: "Probe 1".into(),
            kind: Kind::Massive,
            mass_kg: 1.0,
            x: -2.0,
            azimuth_rad: 0.0,
            beta: 0.6,
            heading_rad: 0.0,
            start_s: 0.0,
            color_rgb: [112, 203, 255],
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Integration {
    pub duration_in_r_over_c: f64,
    pub output_intervals: usize,
    pub tolerance: f64,
}

impl Default for Integration {
    fn default() -> Self {
        Self {
            duration_in_r_over_c: 12.0,
            output_intervals: 480,
            tolerance: 1e-9,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct State {
    pub t_s: f64,
    pub proper_s: Option<f64>,
    pub x: f64,
    pub azimuth_rad: f64,
    pub radial_momentum: f64,
    pub tangential_momentum: f64,
    pub normalization_residual: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum EventKind {
    ThroatCrossing,
    RadialTurningPoint,
    DomainBoundary,
    TimeLimit,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Event {
    pub kind: EventKind,
    pub state: State,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Trajectory {
    pub launch: Launch,
    pub killing_energy: f64,
    pub angular_momentum: f64,
    pub max_normalization_residual: f64,
    pub max_accepted_local_error: f64,
    pub accepted_steps: usize,
    pub rejected_steps: usize,
    pub states: Vec<State>,
    pub events: Vec<Event>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Experiment {
    pub format_version: u32,
    pub software_version: String,
    pub base_git_revision: Option<String>,
    pub hypothesis: String,
    pub model: String,
    pub time_convention: String,
    pub assumptions: String,
    pub numerical_method: String,
    pub radius_m: f64,
    pub extent: f64,
    pub redshift: f64,
    pub integration: Integration,
    pub trajectories: Vec<Trajectory>,
}

impl Experiment {
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let file = File::create_new(path).map_err(|e| e.to_string())?;
        let mut writer = BufWriter::new(file);
        serde_json::to_writer(&mut writer, self).map_err(|e| e.to_string())?;
        writer.flush().map_err(|e| e.to_string())
    }

    pub fn save_numbered(&self, path: &Path) -> Result<std::path::PathBuf, String> {
        crate::output_path::write_numbered(path, |writer| {
            serde_json::to_writer(writer, self).map_err(std::io::Error::from)
        }).map_err(|error| error.to_string())
    }

    pub fn open(path: &Path) -> Result<Self, String> {
        const MAX_LEN: u64 = 128 * 1024 * 1024;
        let file = File::open(path).map_err(|e| e.to_string())?;
        if file.metadata().map_err(|e| e.to_string())?.len() > MAX_LEN {
            return Err("Particle experiment exceeds the bounded JSON reader limit.".into());
        }
        let result: Self = serde_json::from_reader(BufReader::new(file).take(MAX_LEN + 1))
            .map_err(|e| e.to_string())?;
        if result.format_version != 1
            || result.time_convention != COORDINATE_TIME
            || !(1e-12..=1e20).contains(&result.radius_m)
            || !(0.01..=100.0).contains(&result.extent)
            || !(-5.0..=5.0).contains(&result.redshift)
            || !(2..=4096).contains(&result.integration.output_intervals)
            || result.trajectories.is_empty()
            || result.trajectories.len() > 64
        {
            return Err("Incompatible particle experiment metadata.".into());
        }
        for tr in &result.trajectories {
            let states = &tr.states;
            if states.is_empty()
                || states.len() > result.integration.output_intervals + 1
                || states.windows(2).any(|p| p[0].t_s >= p[1].t_s)
                || tr
                    .events
                    .windows(2)
                    .any(|p| p[0].state.t_s > p[1].state.t_s)
                || !tr.killing_energy.is_finite()
                || tr.killing_energy <= 0.0
                || !tr.angular_momentum.is_finite()
            {
                return Err("Invalid trajectory sampling or conserved quantities.".into());
            }
            let span = states[0].t_s..=states[states.len() - 1].t_s;
            for state in states.iter().chain(tr.events.iter().map(|e| &e.state)) {
                if !span.contains(&state.t_s)
                    || !(-result.extent..=result.extent).contains(&state.x)
                    || ![
                        state.azimuth_rad,
                        state.radial_momentum,
                        state.tangential_momentum,
                        state.normalization_residual,
                    ]
                    .iter()
                    .all(|v| v.is_finite())
                    || state.normalization_residual < 0.0
                    || match tr.launch.kind {
                        Kind::Massive => !state.proper_s.is_some_and(|v| v.is_finite() && v >= 0.0),
                        Kind::Photon => state.proper_s.is_some(),
                    }
                {
                    return Err("Invalid particle sample or event clock.".into());
                }
            }
        }
        Ok(result)
    }
}

pub fn simulate(
    config: Config,
    launches: &[Launch],
    integration: Integration,
    hypothesis: String,
    cancelled: &AtomicBool,
    progress: impl Fn(usize),
) -> Result<Experiment, String> {
    if launches.is_empty() || launches.len() > 64 {
        return Err("Provide between 1 and 64 particles.".into());
    }
    if !(1e-12..=1e20).contains(&config.radius)
        || !(0.01..=100.0).contains(&config.extent)
        || !(-5.0..=5.0).contains(&config.redshift)
        || !(1e-5..=1e4).contains(&integration.duration_in_r_over_c)
        || !(2..=4096).contains(&integration.output_intervals)
        || !(1e-13..=1e-4).contains(&integration.tolerance)
    {
        return Err("Invalid geometry or integration controls.".into());
    }
    let geometry = EllisShape::new(config.redshift);
    let mut trajectories = Vec::with_capacity(launches.len());
    for launch in launches {
        trajectories.push(
            integrate(config, &geometry, launch, integration, cancelled)
                .map_err(|error| format!("{}: {error}", launch.id))?,
        );
        progress(trajectories.len());
    }
    Ok(Experiment {
        format_version: 1, software_version: env!("CARGO_PKG_VERSION").into(),
        base_git_revision: option_env!("THORNE_REVISION").map(str::to_owned), hypothesis,
        model: "Static Morris–Thorne Ellis spatial shape with Φ=a/r_ratio.".into(),
        time_convention: COORDINATE_TIME.into(),
        assumptions: "Equatorial independent test bodies; no charge, self-gravity, or mutual interactions. Stop at either selected domain boundary. Specific energy and angular momentum for massive bodies; photons use unit local launch energy, with no rest mass or proper clock.".into(),
        numerical_method: "Coordinate-time RK4 with step doubling; maximum scaled local error, then independent mass-shell residual. Events bracketed with RK4 substeps. x=l/r₀, azimuth in radians, momenta normalized by mc for massive bodies and launch photon energy/c for photons; angular momentum also divided by r₀.".into(),
        radius_m: config.radius, extent: config.extent, redshift: config.redshift,
        integration, trajectories,
    })
}

type Y = [f64; 4]; // x, unwrapped azimuth, affine radial momentum, elapsed proper time/(r0/c)

struct Dynamics<'a> {
    geometry: &'a EllisShape,
    energy: f64,
    angular: f64,
    mass_shell: f64,
    start_s: f64,
    time_unit: f64,
}

impl Dynamics<'_> {
    fn derivative(&self, [x, _, u, _]: Y) -> Y {
        let m = self.geometry.sample(x);
        let inverse_t_rate = (2.0 * m.phi).exp() / self.energy;
        [
            u * inverse_t_rate,
            self.angular / m.radius_ratio.powi(2) * inverse_t_rate,
            -self.energy * m.phi_prime
                + self.angular.powi(2) * m.radius_prime / m.radius_ratio.powi(3) * inverse_t_rate,
            self.mass_shell * inverse_t_rate,
        ]
    }

    fn state(&self, q: f64, y: Y) -> State {
        let m = self.geometry.sample(y[0]);
        let temporal = self.energy * (-m.phi).exp();
        let tangential = self.angular / m.radius_ratio;
        State {
            t_s: self.start_s + q * self.time_unit,
            proper_s: (self.mass_shell == 1.0).then_some(y[3] * self.time_unit),
            x: y[0],
            azimuth_rad: y[1],
            radial_momentum: y[2],
            tangential_momentum: tangential,
            normalization_residual: ((-temporal.powi(2)
                + y[2].powi(2)
                + tangential.powi(2)
                + self.mass_shell)
                / temporal.powi(2))
            .abs(),
        }
    }

    fn step(&self, y: Y, h: f64) -> Y {
        let shift = |v: Y, k: Y, dt: f64| std::array::from_fn(|i| v[i] + dt * k[i]);
        let a = self.derivative(y);
        let b = self.derivative(shift(y, a, h / 2.0));
        let c = self.derivative(shift(y, b, h / 2.0));
        let d = self.derivative(shift(y, c, h));
        std::array::from_fn(|i| y[i] + h / 6.0 * (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i]))
    }

    fn locate(&self, y: Y, h: f64, component: usize, level: f64) -> (f64, Y) {
        let sign = (y[component] - level).is_sign_negative();
        let (mut lo, mut hi) = (0.0, h);
        for _ in 0..42 {
            let mid = (lo + hi) / 2.0;
            let sample = self.step(self.step(y, mid / 2.0), mid / 2.0);
            if (sample[component] - level).is_sign_negative() == sign {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let time = (lo + hi) / 2.0;
        let mut sample = self.step(self.step(y, time / 2.0), time / 2.0);
        sample[component] = level;
        (time, sample)
    }
}

fn integrate(
    config: Config,
    geometry: &EllisShape,
    launch: &Launch,
    settings: Integration,
    cancelled: &AtomicBool,
) -> Result<Trajectory, String> {
    let photon = launch.kind == Kind::Photon;
    let time_unit = config.radius / C;
    let duration = settings.duration_in_r_over_c * time_unit;
    let output_seconds = duration / settings.output_intervals as f64;
    if !(-config.extent..=config.extent).contains(&launch.x)
        || !launch.azimuth_rad.is_finite()
        || !launch.heading_rad.is_finite()
        || ![launch.start_s, launch.start_s + duration]
            .iter()
            .all(|v| v.is_finite())
        || launch.start_s.abs().max((launch.start_s + duration).abs()) * 8.0 * f64::EPSILON
            >= output_seconds
        || (!photon
            && (!(0.0..=0.999999).contains(&launch.beta)
                || !launch.mass_kg.is_finite()
                || launch.mass_kg <= 0.0))
    {
        return Err("Invalid launch or timestamps too close to resolve.".into());
    }
    let speed = if photon { 1.0 } else { launch.beta };
    let gamma = if photon {
        1.0
    } else {
        1.0 / (1.0 - speed.powi(2)).sqrt()
    };
    let start = geometry.sample(launch.x);
    let dynamics = Dynamics {
        geometry,
        energy: gamma * start.phi.exp(),
        angular: gamma * speed * launch.heading_rad.sin() * start.radius_ratio,
        mass_shell: if photon { 0.0 } else { 1.0 },
        start_s: launch.start_s,
        time_unit,
    };
    let mut y = [
        launch.x,
        launch.azimuth_rad.rem_euclid(std::f64::consts::TAU),
        gamma * speed * launch.heading_rad.cos(),
        0.0,
    ];
    let mut result = Trajectory {
        launch: launch.clone(),
        killing_energy: dynamics.energy,
        angular_momentum: dynamics.angular,
        max_normalization_residual: dynamics.state(0.0, y).normalization_residual,
        max_accepted_local_error: 0.0,
        accepted_steps: 0,
        rejected_steps: 0,
        states: vec![dynamics.state(0.0, y)],
        events: vec![],
    };
    if y[0].abs() == config.extent && y[0] * y[2] > 0.0 {
        result.events.push(Event {
            kind: EventKind::DomainBoundary,
            state: result.states[0],
        });
        return Ok(result);
    }
    let (mut q, mut h) = (0.0, 0.025_f64);
    for i in 1..=settings.output_intervals {
        let target = settings.duration_in_r_over_c * i as f64 / settings.output_intervals as f64;
        while q < target {
            if cancelled.load(Ordering::Relaxed) {
                return Err("Experiment cancelled.".into());
            }
            if result.accepted_steps + result.rejected_steps >= MAX_STEPS {
                return Err("Numerical step budget exceeded.".into());
            }
            let coordinate_rate = dynamics.derivative(y);
            let local_cap = 0.05
                / coordinate_rate[0]
                    .abs()
                    .max(coordinate_rate[1].abs())
                    .max(1.0);
            let step = h.min(target - q).min(local_cap);
            if q + step == q {
                return Err("Time step underflow.".into());
            }
            let full = dynamics.step(y, step);
            let fine = dynamics.step(dynamics.step(y, step / 2.0), step / 2.0);
            if !fine.iter().chain(&full).all(|v| v.is_finite()) {
                return Err("Non-finite geodesic state.".into());
            }
            let error = (0..4)
                .map(|j| {
                    (fine[j] - full[j]).abs() / (15.0 * fine[j].abs().max(y[j].abs()).max(1.0))
                })
                .fold(0.0, f64::max);
            h = step * (0.9 * (settings.tolerance / error).powf(0.2)).clamp(0.2, 4.0);
            if error > settings.tolerance {
                result.rejected_steps += 1;
                continue;
            }
            result.accepted_steps += 1;
            result.max_accepted_local_error = result.max_accepted_local_error.max(error);
            let mut events = Vec::with_capacity(3);
            for (component, kind) in [
                (0, EventKind::ThroatCrossing),
                (2, EventKind::RadialTurningPoint),
            ] {
                if y[component] != 0.0
                    && (fine[component] == 0.0
                        || y[component].is_sign_negative() != fine[component].is_sign_negative())
                {
                    let (dt, state) = dynamics.locate(y, step, component, 0.0);
                    events.push((dt, kind, state));
                }
            }
            if fine[0].abs() >= config.extent && fine[0].abs() > y[0].abs() {
                let (dt, state) = dynamics.locate(y, step, 0, config.extent.copysign(fine[0]));
                events.push((dt, EventKind::DomainBoundary, state));
            }
            events.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (dt, kind, event) in events {
                let state = dynamics.state(q + dt, event);
                result.events.push(Event { kind, state });
                if kind == EventKind::DomainBoundary {
                    result.max_normalization_residual = result
                        .max_normalization_residual
                        .max(state.normalization_residual);
                    if state.t_s > result.states.last().unwrap().t_s {
                        result.states.push(state);
                    }
                    return Ok(result);
                }
            }
            q += step;
            y = fine;
            let state = dynamics.state(q, y);
            result.max_normalization_residual = result
                .max_normalization_residual
                .max(state.normalization_residual);
        }
        result.states.push(dynamics.state(target, y));
    }
    result.events.push(Event {
        kind: EventKind::TimeLimit,
        state: *result.states.last().unwrap(),
    });
    Ok(result)
}

pub fn effective_potential(config: Config, trajectory: &Trajectory, x: f64) -> f64 {
    let metric = EllisShape::new(config.redshift).sample(x);
    let norm = if trajectory.launch.kind == Kind::Photon {
        0.0
    } else {
        1.0
    };
    (2.0 * metric.phi).exp() * (norm + (trajectory.angular_momentum / metric.radius_ratio).powi(2))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example(launch: Launch, tolerance: f64) -> Trajectory {
        simulate(
            Config::default(),
            &[launch],
            Integration {
                tolerance,
                ..Integration::default()
            },
            String::new(),
            &AtomicBool::new(false),
            |_| {},
        )
        .unwrap()
        .trajectories
        .pop()
        .unwrap()
    }

    #[test]
    fn flat_radial_time_law_and_proper_clock() {
        let tr = example(Launch::default(), 1e-9);
        let crossing = tr
            .events
            .iter()
            .find(|e| e.kind == EventKind::ThroatCrossing)
            .unwrap()
            .state;
        let expected = 2.0 * Config::default().radius / (0.6 * C);
        assert!((crossing.t_s / expected - 1.0).abs() < 1e-11);
        assert!((crossing.proper_s.unwrap() / expected - 0.8).abs() < 1e-11);
        assert!(tr.max_normalization_residual < 1e-12);
    }

    #[test]
    fn ellis_photon_turns_at_the_analytic_impact_parameter_radius() {
        let tr = example(
            Launch {
                x: -3.0,
                kind: Kind::Photon,
                heading_rad: 0.6,
                ..Launch::default()
            },
            1e-11,
        );
        let turn = tr
            .events
            .iter()
            .find(|e| e.kind == EventKind::RadialTurningPoint)
            .unwrap()
            .state;
        let b = tr.angular_momentum / tr.killing_energy;
        assert!((turn.x + (b * b - 1.0).sqrt()).abs() < 1e-7);
        assert!(turn.proper_s.is_none());
        assert!(tr.max_normalization_residual < 1e-7);
        assert!(
            tr.events
                .windows(2)
                .all(|p| p[0].state.t_s <= p[1].state.t_s)
        );
    }
    #[test]
    fn adaptive_refinement_improves_a_photon_turn_and_recording_round_trips() {
        let cfg = Config::default();
        let launch = Launch {
            x: -3.0,
            kind: Kind::Photon,
            heading_rad: 0.6,
            ..Launch::default()
        };
        let run = |tolerance| {
            simulate(
                cfg,
                std::slice::from_ref(&launch),
                Integration {
                    duration_in_r_over_c: 12.0,
                    output_intervals: 4,
                    tolerance,
                },
                "Analytical turning radius comparison".into(),
                &AtomicBool::new(false),
                |_| {},
            )
            .unwrap()
        };
        let coarse = run(1e-5);
        let fine = run(1e-13);
        let error = |experiment: &Experiment| {
            let tr = &experiment.trajectories[0];
            let b = tr.angular_momentum / tr.killing_energy;
            let sample = tr
                .events
                .iter()
                .find(|e| e.kind == EventKind::RadialTurningPoint)
                .unwrap()
                .state;
            (sample.x + (b * b - 1.0).sqrt()).abs()
        };
        assert!(error(&fine) < error(&coarse));
        let path =
            std::env::temp_dir().join(format!("thorne-test-particle-{}", std::process::id()));
        fine.save(&path).unwrap();
        let loaded = Experiment::open(&path).unwrap();
        assert_eq!(
            serde_json::to_vec(&loaded).unwrap(),
            serde_json::to_vec(&fine).unwrap()
        );
        std::fs::remove_file(path).unwrap();
    }
}
