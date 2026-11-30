//! Experimental short-time spherical Einstein–ghost-scalar evolution.
//! Conformal (λ=0) gauge and equations are documented before the implementation in
//! docs/collapse-formulation.md. No extrapolation beyond the reliable domain.

use super::InitialData;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Settings {
    /// Dimensionless coordinate time t c/r₀.
    pub duration: f64,
    /// Maximum dimensionless Hamiltonian or momentum residual.
    pub constraint_limit: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            duration: 0.8,
            constraint_limit: 0.004,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct PositivePulse {
    /// Peak dimensionless field displacement or coordinate velocity, depending on mode.
    pub amplitude: f64,
    pub center: f64,
    pub width: f64,
}

impl PositivePulse {
    fn field(self, x: f64) -> (f64, f64) {
        let s = (x - self.center) / self.width;
        let d = 1.0 - s * s;
        if d <= 0.0 {
            return (0.0, 0.0);
        }
        (
            self.amplitude * d.powi(4),
            -8.0 * self.amplitude * s * d.powi(3) / self.width,
        )
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
pub enum PulseMode {
    #[default]
    Gradient,
    Kinetic,
}

impl PulseMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Gradient => "Gradient",
            Self::Kinetic => "Kinetic",
        }
    }

    fn initial_fields(self, pulse: PositivePulse, x: f64) -> (f64, f64, f64) {
        let (value, gradient) = pulse.field(x);
        match self {
            Self::Gradient => (value, gradient, 0.0),
            Self::Kinetic => (0.0, 0.0, value),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub enum Stop {
    Completed,
    Cancelled,
    ConstraintLimit,
    CoordinateOrNumericalBreakdown,
}

#[derive(Serialize)]
pub struct ResultSet {
    pub model_version: &'static str,
    pub software_version: &'static str,
    pub base_git_revision: Option<&'static str>,
    pub data: InitialData,
    pub settings: Settings,
    pub positive_pulse: Option<PositivePulse>,
    pub pulse_mode: Option<PulseMode>,
    pub dx: f64,
    pub courant_limit: f64,
    pub stop: Stop,
    pub stop_time: f64,
    pub frames: Vec<Frame>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadiusTrend {
    NoResolvedChange,
    TemporaryContraction,
    PersistentContraction,
    Expansion,
    Unresolved,
}

pub struct Assessment {
    pub radius_trend: RadiusTrend,
    pub first_trapped_candidate_time: Option<f64>,
    pub paired: bool,
}

impl ResultSet {
    pub fn assess(&self, control: Option<&Self>) -> Assessment {
        const RADIUS_FLOOR: f64 = 1e-5;
        const EXPANSION_FLOOR: f64 = 1e-4;

        let control = control.filter(|other| {
            other.stop == Stop::Completed
                && other.positive_pulse.is_none()
                && self.data == other.data
                && self.settings == other.settings
                && self.courant_limit == other.courant_limit
                && self.frames.len() <= other.frames.len()
                && self
                    .frames
                    .iter()
                    .zip(&other.frames)
                    .all(|(a, b)| a.time == b.time)
        });
        let Some(initial) = self.frames.first().and_then(Frame::minimum) else {
            return Assessment {
                radius_trend: RadiusTrend::Unresolved,
                first_trapped_candidate_time: None,
                paired: control.is_some(),
            };
        };

        let exact_static_reference = control.is_none()
            && self.data.amplitude == 0.0
            && self
                .positive_pulse
                .is_none_or(|pulse| pulse.amplitude == 0.0);

        let mut changes = Vec::with_capacity(self.frames.len());
        let mut first_trapped_candidate_time = None;
        for (index, frame) in self.frames.iter().enumerate() {
            let comparison = control.map(|run| &run.frames[index]);
            let reference = comparison.and_then(Frame::minimum).unwrap_or(initial);
            if let Some(minimum) = frame.minimum() {
                changes.push(minimum.radius - reference.radius);
            }
            let noise = comparison.map_or(0.0, |baseline| {
                baseline
                    .points
                    .iter()
                    .map(trapping_strength)
                    .fold(0.0_f64, f64::max)
            });
            let floor = EXPANSION_FLOOR.max(4.0 * noise);
            if !exact_static_reference
                && first_trapped_candidate_time.is_none()
                && frame
                    .points
                    .windows(2)
                    .any(|p| p.iter().all(|p| trapping_strength(p) > floor))
            {
                first_trapped_candidate_time = Some(frame.time);
            }
        }
        let radius_trend = if self.stop != Stop::Completed || changes.len() < 3 {
            RadiusTrend::Unresolved
        } else {
            let tail = &changes[changes.len() - 3..];
            let contracted = changes.iter().any(|change| *change < -RADIUS_FLOOR);
            if exact_static_reference && changes.iter().any(|change| change.abs() > RADIUS_FLOOR) {
                RadiusTrend::Unresolved
            } else if tail.iter().all(|change| *change < -RADIUS_FLOOR) {
                RadiusTrend::PersistentContraction
            } else if tail.iter().all(|change| *change > RADIUS_FLOOR) {
                RadiusTrend::Expansion
            } else if tail.iter().all(|change| change.abs() <= RADIUS_FLOOR) {
                if contracted {
                    RadiusTrend::TemporaryContraction
                } else {
                    RadiusTrend::NoResolvedChange
                }
            } else {
                RadiusTrend::Unresolved
            }
        };
        Assessment {
            radius_trend,
            first_trapped_candidate_time,
            paired: control.is_some(),
        }
    }
}

fn trapping_strength(point: &Point) -> f64 {
    -point.theta_plus.max(point.theta_minus)
}

#[derive(Serialize)]
pub struct Frame {
    pub time: f64,
    pub max_hamiltonian: f64,
    pub max_momentum: f64,
    pub points: Vec<Point>,
}

impl Frame {
    pub fn minimum(&self) -> Option<&Point> {
        self.points
            .iter()
            .min_by(|a, b| a.radius.total_cmp(&b.radius))
    }

    /// Integral over the displayed, causally buffered portion of the slice.
    /// The scale is c⁴r₀/(2G) joules; this is a slice diagnostic, not an ADM energy.
    pub fn positive_energy_integral(&self) -> f64 {
        let density = |p: Point| p.positive_rho_scaled * p.metric_a.exp() * p.radius.powi(2);
        self.points
            .windows(2)
            .map(|p| (p[1].x - p[0].x) * (density(p[0]) + density(p[1])) / 2.0)
            .sum()
    }

    /// Bracket local marginal future spheres on this slice. A zero of one
    /// future null expansion with the other strictly negative is required.
    pub fn marginal_future_radii(&self, sign_tolerance: f64) -> Vec<(f64, f64)> {
        let mut roots = Vec::new();
        for pair in self.points.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            for (left, right, other_left, other_right) in [
                (a.theta_plus, b.theta_plus, a.theta_minus, b.theta_minus),
                (a.theta_minus, b.theta_minus, a.theta_plus, b.theta_plus),
            ] {
                if left == right || left * right > 0.0 || left == 0.0 {
                    continue;
                }
                let fraction = left / (left - right);
                if other_left + fraction * (other_right - other_left) < -sign_tolerance {
                    roots.push((
                        a.x + fraction * (b.x - a.x),
                        a.radius + fraction * (b.radius - a.radius),
                    ));
                }
            }
        }
        roots
    }
}

#[derive(Clone, Copy, Serialize)]
pub struct Point {
    pub x: f64,
    pub radius: f64,
    pub metric_a: f64,
    pub scalar: f64,
    pub radius_t: f64,
    pub metric_a_t: f64,
    pub scalar_t: f64,
    pub ordinary_scalar: f64,
    pub ordinary_scalar_t: f64,
    pub positive_rho_scaled: f64,
    pub theta_plus: f64,
    pub theta_minus: f64,
    pub spatial_ricci: f64,
    pub rho_scaled: f64,
    pub hamiltonian: f64,
    pub momentum: f64,
}

type Cell = [f64; 8]; // r, a, χ, r_t, a_t, χ_t, ψ, ψ_t
const CFL: f64 = 0.25;
const FRAME_INTERVALS: usize = 64;

pub fn solve(
    data: InitialData,
    settings: Settings,
    cancelled: &AtomicBool,
    progress: impl Fn(usize),
) -> Result<ResultSet, String> {
    solve_with_pulse(data, settings, None, cancelled, progress)
}

pub fn solve_with_pulse(
    data: InitialData,
    settings: Settings,
    pulse: Option<PositivePulse>,
    cancelled: &AtomicBool,
    progress: impl Fn(usize),
) -> Result<ResultSet, String> {
    solve_with_disturbance(
        data,
        settings,
        pulse.map(|p| (p, PulseMode::Gradient)),
        cancelled,
        progress,
    )
}

pub fn solve_with_disturbance(
    data: InitialData,
    settings: Settings,
    disturbance: Option<(PositivePulse, PulseMode)>,
    cancelled: &AtomicBool,
    progress: impl Fn(usize),
) -> Result<ResultSet, String> {
    solve_with_courant(data, settings, disturbance, CFL, cancelled, progress)
}

/// Run the same evolution with an independently controlled time step.
pub fn solve_with_courant(
    data: InitialData,
    settings: Settings,
    disturbance: Option<(PositivePulse, PulseMode)>,
    courant: f64,
    cancelled: &AtomicBool,
    progress: impl Fn(usize),
) -> Result<ResultSet, String> {
    if !(0.01..=CFL).contains(&courant) {
        return Err("Courant limit must be in [0.01, 0.25].".into());
    }
    let pulse = disturbance.map(|(pulse, _)| pulse);
    if !(64..=4096).contains(&data.intervals) {
        return Err("Evolution requires 64–4096 spatial intervals.".into());
    }
    let initial = data.solve()?;
    let dx = 2.0 * data.extent / data.intervals as f64;
    // All displayed points remain outside the continuum causal influence of
    // the fixed outer endpoints on the requested interval. A stencil buffer
    // is retained as well; finite-difference leakage is a refinement concern.
    let causal_cut = data.extent - settings.duration - 3.0 * dx;
    if !(1e-4..=8.0).contains(&settings.duration)
        || !(1e-8..=0.1).contains(&settings.constraint_limit)
        || causal_cut <= data.width
        || settings.duration / (dx * courant) > 20_000.0
    {
        return Err("Use duration in [1e-4, 8], constraint limit in [1e-8, 0.1], and keep the bump plus its causal buffer inside the domain.".into());
    }
    if let Some(pulse) = pulse
        && (!(0.0..=0.1).contains(&pulse.amplitude)
            || !(8.0 * dx..=causal_cut).contains(&pulse.width)
            || !pulse.center.is_finite()
            || pulse.center.abs() + pulse.width >= causal_cut)
    {
        return Err("The positive scalar pulse needs 0–0.1 amplitude, at least eight grid intervals across its half-width, and support within the buffered domain.".into());
    }
    let mut state: Vec<Cell> = initial
        .points
        .iter()
        .map(|p| {
            let (field, _, field_t) = disturbance.map_or((0.0, 0.0, 0.0), |(pulse, mode)| {
                mode.initial_fields(pulse, p.x)
            });
            [p.radius, 0.0, p.scalar, 0.0, 0.0, 0.0, field, field_t]
        })
        .collect();
    if let Some((pulse, mode)) = disturbance.filter(|(pulse, _)| pulse.amplitude != 0.0) {
        reconstruct_metric(data, pulse, mode, dx, &mut state)?;
    }
    let mut temporary = vec![[0.0; 8]; state.len()];
    let mut stages = std::array::from_fn(|_| vec![[0.0; 8]; state.len()]);
    let mut result = ResultSet {
        model_version: "spherical-einstein-ghost-scalar-conformal/pilot-v1",
        software_version: env!("CARGO_PKG_VERSION"),
        base_git_revision: option_env!("THORNE_REVISION"),
        data,
        settings,
        positive_pulse: pulse,
        pulse_mode: disturbance.map(|(_, mode)| mode),
        dx,
        courant_limit: courant,
        stop: Stop::Completed,
        stop_time: 0.0,
        frames: vec![],
    };

    let mut time = 0.0;
    for frame in 0..=FRAME_INTERVALS {
        let target = settings.duration * frame as f64 / FRAME_INTERVALS as f64;
        while time < target {
            if cancelled.load(Ordering::Relaxed) {
                result.stop = Stop::Cancelled;
                result.stop_time = time;
                return Ok(result);
            }
            let step = (target - time).min(courant * dx);
            rk4(&mut state, &mut temporary, &mut stages, dx, step);
            time += step;
            if state
                .iter()
                .any(|v| !v.iter().all(|x| x.is_finite()) || v[0] <= 1e-3 || v[1].abs() > 12.0)
            {
                result.stop = Stop::CoordinateOrNumericalBreakdown;
                result.stop_time = time;
                return Ok(result);
            }
        }
        let snapshot = diagnostics(&state, dx, target, causal_cut);
        if snapshot.points.iter().any(|p| {
            ![
                p.theta_plus,
                p.theta_minus,
                p.rho_scaled,
                p.positive_rho_scaled,
                p.spatial_ricci,
                p.hamiltonian,
                p.momentum,
            ]
            .iter()
            .all(|v| v.is_finite())
        }) {
            result.stop = Stop::CoordinateOrNumericalBreakdown;
            result.stop_time = time;
            return Ok(result);
        }
        if !snapshot.max_hamiltonian.is_finite()
            || !snapshot.max_momentum.is_finite()
            || snapshot.max_hamiltonian.max(snapshot.max_momentum) > settings.constraint_limit
        {
            result.stop = Stop::ConstraintLimit;
            result.stop_time = time;
            return Ok(result);
        }
        result.frames.push(snapshot);
        progress(frame + 1);
    }
    result.stop_time = time;
    Ok(result)
}

fn reconstruct_metric(
    data: InitialData,
    pulse: PositivePulse,
    mode: PulseMode,
    dx: f64,
    state: &mut [Cell],
) -> Result<(), String> {
    let center = state.len() / 2;
    let rhs = |x: f64, [r, dr]: [f64; 2]| -> Result<[f64; 2], String> {
        let (_, _, ricci) = data.fields(x)?;
        let (_, gradient, velocity) = mode.initial_fields(pulse, x);
        let ordinary_energy = gradient.powi(2) + velocity.powi(2);
        Ok([
            dr,
            (1.0 - dr.powi(2)) / (2.0 * r) + r / 2.0 * (-ricci / 2.0 - ordinary_energy),
        ])
    };
    for direction in [-1.0, 1.0] {
        let h = direction * dx;
        let mut y = [state[center][0], 0.0];
        for j in 1..=center {
            let x = h * (j - 1) as f64;
            let shift = |k: [f64; 2], dt: f64| [y[0] + dt * k[0], y[1] + dt * k[1]];
            let a = rhs(x, y)?;
            let b = rhs(x + h / 2.0, shift(a, h / 2.0))?;
            let c = rhs(x + h / 2.0, shift(b, h / 2.0))?;
            let d = rhs(x + h, shift(c, h))?;
            for i in 0..2 {
                y[i] += h / 6.0 * (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i]);
            }
            if !y.iter().all(|v| v.is_finite()) || y[0] <= 1e-3 {
                return Err("Positive pulse has no regular reconstructed radial slice in the selected domain.".into());
            }
            let index = if direction < 0.0 {
                center - j
            } else {
                center + j
            };
            state[index][0] = y[0];
        }
    }
    Ok(())
}

fn slopes(grid: &[Cell], i: usize, dx: f64) -> Cell {
    std::array::from_fn(|j| (grid[i + 1][j] - grid[i - 1][j]) / (2.0 * dx))
}

fn second(grid: &[Cell], i: usize, j: usize, dx: f64) -> f64 {
    (grid[i + 1][j] - 2.0 * grid[i][j] + grid[i - 1][j]) / dx.powi(2)
}

fn rhs(grid: &[Cell], dx: f64, out: &mut [Cell]) {
    // At the fixed outer endpoints all time derivatives are zero.
    for i in 1..grid.len() - 1 {
        let [r, a, _, rt, at, ct, _, pt] = grid[i];
        let [rx, _, cx, _, _, _, px, _] = slopes(grid, i, dx);
        let area = (rx.powi(2) - rt.powi(2) - (2.0 * a).exp()) / r;
        out[i] = [
            rt,
            at,
            ct,
            second(grid, i, 0, dx) + area,
            second(grid, i, 1, dx) + ct.powi(2) - cx.powi(2) - area / r - pt.powi(2) + px.powi(2),
            second(grid, i, 2, dx) + 2.0 * (rx * cx - rt * ct) / r,
            pt,
            second(grid, i, 6, dx) + 2.0 * (rx * px - rt * pt) / r,
        ];
    }
}

fn rk4(grid: &mut [Cell], temporary: &mut [Cell], k: &mut [Vec<Cell>; 4], dx: f64, dt: f64) {
    rhs(grid, dx, &mut k[0]);
    for stage in 1..4 {
        let scale = if stage == 3 { dt } else { dt / 2.0 };
        for ((value, base), slope) in temporary.iter_mut().zip(grid.iter()).zip(&k[stage - 1]) {
            *value = std::array::from_fn(|j| base[j] + scale * slope[j]);
        }
        rhs(temporary, dx, &mut k[stage]);
    }
    for (i, value) in grid.iter_mut().enumerate() {
        for (j, v) in value.iter_mut().enumerate() {
            *v += dt / 6.0 * (k[0][i][j] + 2.0 * k[1][i][j] + 2.0 * k[2][i][j] + k[3][i][j]);
        }
    }
}

fn diagnostics(grid: &[Cell], dx: f64, time: f64, causal_cut: f64) -> Frame {
    let mut max_hamiltonian = 0.0_f64;
    let mut max_momentum = 0.0_f64;
    let points = (1..grid.len() - 1)
        .filter_map(|i| {
            let x = (i as f64 - (grid.len() / 2) as f64) * dx;
            if x.abs() > causal_cut {
                return None;
            }
            let [r, a, scalar, rt, at, ct, ordinary_scalar, pt] = grid[i];
            let [rx, ax, cx, rtx, _, _, px, _] = slopes(grid, i, dx);
            let rxx = second(grid, i, 0, dx);
            let em = (-a).exp();
            let hamiltonian = 2.0 * rxx + (rx.powi(2) - rt.powi(2) - (2.0 * a).exp()) / r
                - 2.0 * (at * rt + ax * rx)
                - r * (ct.powi(2) + cx.powi(2))
                + r * (pt.powi(2) + px.powi(2));
            let momentum = rtx - at * rx - ax * rt - r * ct * cx + r * pt * px;
            max_hamiltonian = max_hamiltonian.max(hamiltonian.abs());
            max_momentum = max_momentum.max(momentum.abs());
            Some(Point {
                x,
                radius: r,
                metric_a: a,
                scalar,
                radius_t: rt,
                metric_a_t: at,
                scalar_t: ct,
                ordinary_scalar,
                ordinary_scalar_t: pt,
                positive_rho_scaled: em.powi(2) * (pt.powi(2) + px.powi(2)),
                theta_plus: 2.0 * em * (rt + rx) / r,
                theta_minus: 2.0 * em * (rt - rx) / r,
                spatial_ricci: -4.0 * em.powi(2) * (rxx - ax * rx) / r
                    + 2.0 * (1.0 - (em * rx).powi(2)) / r.powi(2),
                rho_scaled: -em.powi(2) * (ct.powi(2) + cx.powi(2)),
                hamiltonian,
                momentum,
            })
        })
        .collect();
    Frame {
        time,
        max_hamiltonian,
        max_momentum,
        points,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(amplitude: f64, intervals: usize) -> ResultSet {
        let data = InitialData {
            amplitude,
            intervals,
            extent: 8.0,
            width: 2.0,
        };
        solve(data, Settings::default(), &AtomicBool::new(false), |_| {}).unwrap()
    }

    fn last(result: &ResultSet) -> (&Frame, Point) {
        assert_eq!(result.stop, Stop::Completed);
        let frame = result.frames.last().unwrap();
        (frame, frame.points[frame.points.len() / 2])
    }

    #[test]
    fn exact_static_solution_is_not_classified_as_physical_contraction() {
        let control = run(0.0, 1024);
        let final_radius = control.frames.last().unwrap().minimum().unwrap().radius;
        assert!(1.0 - final_radius > 1e-5);
        let assessment = control.assess(None);
        assert_eq!(assessment.radius_trend, RadiusTrend::Unresolved);
        assert_eq!(assessment.first_trapped_candidate_time, None);
    }

    #[test]
    fn static_solution_converges_at_second_order() {
        let a = run(0.0, 256);
        let b = run(0.0, 512);
        let c = run(0.0, 1024);
        let (aa, pa) = last(&a);
        let (bb, pb) = last(&b);
        let (cc, pc) = last(&c);
        assert!((3.5..4.5).contains(&((pa.radius - pb.radius) / (pb.radius - pc.radius))));
        assert!(aa.max_hamiltonian / bb.max_hamiltonian > 3.6);
        assert!(bb.max_hamiltonian / cc.max_hamiltonian > 3.6);
        assert!((pc.radius - 1.0).abs() < 1e-4);
    }

    #[test]
    fn small_perturbations_respond_to_sign_and_converge() {
        let coarse = run(0.005, 256);
        let medium = run(0.005, 512);
        let fine = run(0.005, 1024);
        let (_, a) = last(&coarse);
        let (_, b) = last(&medium);
        let (_, c) = last(&fine);
        assert!((3.5..4.5).contains(&((a.radius - b.radius) / (b.radius - c.radius))));
        let expanding = run(-0.005, 1024);
        let (_, d) = last(&expanding);
        assert!(fine.frames[0].marginal_future_radii(1e-5).is_empty());
        assert!(
            fine.frames
                .last()
                .unwrap()
                .marginal_future_radii(1e-5)
                .len()
                >= 2
        );
        assert!(c.radius_t < -1e-4 && c.theta_plus < 0.0 && c.theta_minus < 0.0);
        assert!(d.radius_t > 1e-4 && d.theta_plus > 0.0 && d.theta_minus > 0.0);
    }

    #[test]
    fn constraint_guard_stops_before_publishing_unvalidated_frames() {
        let data = InitialData {
            amplitude: 0.0,
            intervals: 256,
            extent: 8.0,
            width: 2.0,
        };
        let result = solve(
            data,
            Settings {
                constraint_limit: 1e-8,
                ..Settings::default()
            },
            &AtomicBool::new(false),
            |_| {},
        )
        .unwrap();
        assert_eq!(result.stop, Stop::ConstraintLimit);
        assert!(result.frames.is_empty());
    }
    #[test]
    fn positive_pulse_reconstructs_the_constraint_and_evolves_separately() {
        let pulse = PositivePulse {
            amplitude: 0.04,
            center: -2.0,
            width: 0.9,
        };
        let make = |intervals| {
            solve_with_pulse(
                InitialData {
                    amplitude: 0.0,
                    intervals,
                    extent: 8.0,
                    width: 2.0,
                },
                Settings::default(),
                Some(pulse),
                &AtomicBool::new(false),
                |_| {},
            )
            .unwrap()
        };
        let coarse = make(512);
        let fine = make(1024);
        assert_eq!(coarse.stop, Stop::Completed);
        assert_eq!(fine.stop, Stop::Completed);
        assert!(fine.frames[0].positive_energy_integral() > 0.0);
        assert!(coarse.frames[0].max_hamiltonian / fine.frames[0].max_hamiltonian > 3.5);
        assert!(
            fine.frames[0]
                .points
                .iter()
                .all(|p| p.positive_rho_scaled >= 0.0 && p.ordinary_scalar_t == 0.0)
        );
        assert!(
            fine.frames[0]
                .points
                .iter()
                .any(|p| p.x < 0.0 && p.positive_rho_scaled > 0.0)
        );
        assert!(
            fine.frames
                .last()
                .unwrap()
                .points
                .iter()
                .any(|p| p.ordinary_scalar_t.abs() > 1e-5)
        );
    }
    #[test]
    fn kinetic_disturbance_is_localized_and_preserves_the_initial_momentum_constraint() {
        let pulse = PositivePulse {
            amplitude: 0.02,
            center: 1.5,
            width: 0.9,
        };
        let calculate = |intervals| {
            solve_with_disturbance(
                InitialData {
                    amplitude: 0.0,
                    intervals,
                    extent: 8.0,
                    width: 2.0,
                },
                Settings::default(),
                Some((pulse, PulseMode::Kinetic)),
                &AtomicBool::new(false),
                |_| {},
            )
            .unwrap()
        };
        let coarse = calculate(512);
        let fine = calculate(1024);
        let initial = &fine.frames[0];
        assert_eq!(fine.stop, Stop::Completed);
        assert!(initial.positive_energy_integral() > 0.0);
        assert_eq!(initial.max_momentum, 0.0);
        assert!(coarse.frames[0].max_hamiltonian > 3.5 * initial.max_hamiltonian);
        assert!(initial.points.iter().all(|point| {
            point.ordinary_scalar == 0.0
                && ((point.x - pulse.center).abs() < pulse.width || point.ordinary_scalar_t == 0.0)
        }));
        assert!(
            fine.frames
                .last()
                .unwrap()
                .points
                .iter()
                .any(|point| point.ordinary_scalar != 0.0)
        );
    }

    #[test]
    fn assessment_distinguishes_radius_history_from_trapping_and_solver_stop() {
        let control = run(0.0, 512);
        let mut experiment = run(0.0, 512);
        for point in &mut experiment.frames[10].points {
            point.radius -= 1e-3;
        }
        let length = experiment.frames.len();
        let initial = experiment.assess(Some(&control));
        assert!(initial.paired);
        assert_eq!(initial.radius_trend, RadiusTrend::TemporaryContraction);
        assert_eq!(initial.first_trapped_candidate_time, None);
        for frame in &mut experiment.frames[length - 3..] {
            for point in &mut frame.points {
                point.radius -= 1e-3;
            }
        }
        let frame = &mut experiment.frames[10];
        for point in &mut frame.points[..2] {
            point.theta_plus = -1.0;
            point.theta_minus = -1.0;
        }
        let trapped_time = frame.time;
        let final_state = experiment.assess(Some(&control));
        assert_eq!(final_state.radius_trend, RadiusTrend::PersistentContraction);
        assert_eq!(final_state.first_trapped_candidate_time, Some(trapped_time));
        for frame in &mut experiment.frames[length - 3..] {
            for point in &mut frame.points {
                point.radius += 2e-3;
            }
        }
        assert_eq!(
            experiment.assess(Some(&control)).radius_trend,
            RadiusTrend::Expansion
        );
        experiment.stop = Stop::CoordinateOrNumericalBreakdown;
        assert_eq!(
            experiment.assess(Some(&control)).radius_trend,
            RadiusTrend::Unresolved
        );
    }

    #[test]
    fn moving_the_fixed_boundary_keeps_central_results_consistent() {
        let nominal = run(0.005, 512);
        let widened = solve(
            InitialData {
                amplitude: 0.005,
                width: 2.0,
                extent: 10.0,
                intervals: 640,
            },
            Settings::default(),
            &AtomicBool::new(false),
            |_| {},
        )
        .unwrap();
        let (_, a) = last(&nominal);
        let (_, b) = last(&widened);
        assert!((a.radius - b.radius).abs() < 1e-12);
        assert!((a.radius_t - b.radius_t).abs() < 1e-12);
    }
}
