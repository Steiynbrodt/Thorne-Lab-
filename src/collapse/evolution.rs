//! Experimental short-time spherical Einstein–ghost-scalar evolution.
//! Conformal (λ=0) gauge and equations are documented before the implementation in
//! docs/collapse-formulation.md. No extrapolation beyond the reliable domain.

use super::InitialData;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, Serialize)]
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
    pub dx: f64,
    pub courant_limit: f64,
    pub stop: Stop,
    pub stop_time: f64,
    pub frames: Vec<Frame>,
}

#[derive(Serialize)]
pub struct Frame {
    pub time: f64,
    pub max_hamiltonian: f64,
    pub max_momentum: f64,
    pub points: Vec<Point>,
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
    pub theta_plus: f64,
    pub theta_minus: f64,
    pub spatial_ricci: f64,
    pub rho_scaled: f64,
    pub hamiltonian: f64,
    pub momentum: f64,
}

type Cell = [f64; 6]; // r, a, χ, r_t, a_t, χ_t
const CFL: f64 = 0.25;
const FRAME_INTERVALS: usize = 64;

pub fn solve(
    data: InitialData,
    settings: Settings,
    cancelled: &AtomicBool,
    progress: impl Fn(usize),
) -> Result<ResultSet, String> {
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
        || settings.duration / (dx * CFL) > 20_000.0
    {
        return Err("Use duration in [1e-4, 8], constraint limit in [1e-8, 0.1], and keep the bump plus its causal buffer inside the domain.".into());
    }
    let mut state: Vec<Cell> = initial
        .points
        .iter()
        .map(|p| [p.radius, 0.0, p.scalar, 0.0, 0.0, 0.0])
        .collect();
    let mut temporary = vec![[0.0; 6]; state.len()];
    let mut stages = std::array::from_fn(|_| vec![[0.0; 6]; state.len()]);
    let mut result = ResultSet {
        model_version: "spherical-einstein-ghost-scalar-conformal/pilot-v1",
        software_version: env!("CARGO_PKG_VERSION"),
        base_git_revision: option_env!("THORNE_REVISION"),
        data,
        settings,
        dx,
        courant_limit: CFL,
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
            let step = (target - time).min(CFL * dx);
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

fn slopes(grid: &[Cell], i: usize, dx: f64) -> Cell {
    std::array::from_fn(|j| (grid[i + 1][j] - grid[i - 1][j]) / (2.0 * dx))
}

fn second(grid: &[Cell], i: usize, j: usize, dx: f64) -> f64 {
    (grid[i + 1][j] - 2.0 * grid[i][j] + grid[i - 1][j]) / dx.powi(2)
}

fn rhs(grid: &[Cell], dx: f64, out: &mut [Cell]) {
    // At the fixed outer endpoints all time derivatives are zero.
    for i in 1..grid.len() - 1 {
        let [r, a, _, rt, at, ct] = grid[i];
        let [rx, _, cx, ..] = slopes(grid, i, dx);
        let area = (rx.powi(2) - rt.powi(2) - (2.0 * a).exp()) / r;
        out[i] = [
            rt,
            at,
            ct,
            second(grid, i, 0, dx) + area,
            second(grid, i, 1, dx) + ct.powi(2) - cx.powi(2) - area / r,
            second(grid, i, 2, dx) + 2.0 * (rx * cx - rt * ct) / r,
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
            let [r, a, scalar, rt, at, ct] = grid[i];
            let [rx, ax, cx, rtx, ..] = slopes(grid, i, dx);
            let rxx = second(grid, i, 0, dx);
            let em = (-a).exp();
            let hamiltonian = 2.0 * rxx + (rx.powi(2) - rt.powi(2) - (2.0 * a).exp()) / r
                - 2.0 * (at * rt + ax * rx)
                - r * (ct.powi(2) + cx.powi(2));
            let momentum = rtx - at * rx - ax * rt - r * ct * cx;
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
}
