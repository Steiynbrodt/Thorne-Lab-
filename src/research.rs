//! Benchmarks with independently specified field equations and causal assumptions.

use crate::{C, G, Run};
use std::f64::consts::PI;
use std::io::{self, Write};

pub fn stability(run: &Run) -> Result<String, String> {
    require_ellis(run)?;
    let coarse = ground_eigenvalue(16.0, 1024);
    let fine = ground_eigenvalue(16.0, 2048);
    let wider = ground_eigenvalue(32.0, 4096);
    let rate = (-wider).sqrt() * C / run.points[run.points.len() / 2].r;
    Ok(format!(
        "Ellis linear radial stability · massless ghost scalar\n\nLowest dimensionless eigenvalue  {wider:.9e}\nGrid refinement change          {:.3e}\nBoundary displacement change    {:.3e}\nResult                          growing mode\nGrowth rate                     {rate:.6e} s⁻¹\nOne e-fold                      {:.6e} s\n\nDirichlet boundaries at ±16 and ±32 throat radii.\nRegular spherical perturbations. Small-amplitude regime.",
        (fine - coarse).abs(),
        (wider - fine).abs(),
        1.0 / rate,
    ))
}

/// Report the discrete Ellis eigenvalue on a specified symmetric Dirichlet grid.
pub fn stability_eigenvalue(extent: f64, intervals: usize) -> Result<f64, String> {
    if !(1.0..=128.0).contains(&extent) || !(64..=16384).contains(&intervals)
        || !intervals.is_multiple_of(2) || 2.0 * extent / intervals as f64 > 0.25
    {
        return Err("Use an even Ellis grid with 64–16384 intervals, extent 1–128 and spacing at most 0.25.".into());
    }
    Ok(ground_eigenvalue(extent, intervals))
}

pub(crate) fn ground_eigenvalue(extent: f64, intervals: usize) -> f64 {
    // Centered second difference for -d²/dx² - 3/(1+x²)².
    let dx = 2.0 * extent / intervals as f64;
    let off = dx.powi(-2);
    let diagonal: Vec<_> = (1..intervals)
        .map(|i| {
            let x = -extent + i as f64 * dx;
            2.0 * off - 3.0 / (1.0 + x * x).powi(2)
        })
        .collect();
    let (mut low, mut high) = (-3.0, 1.0);
    for _ in 0..44 {
        let trial = (low + high) * 0.5;
        // A nonpositive LDL pivot locates an eigenvalue at or below trial.
        let mut pivot = f64::INFINITY;
        let below = diagonal.iter().any(|&d| {
            pivot = (d - trial) - off * off / pivot;
            pivot <= 0.0
        });
        if below {
            high = trial;
        } else {
            low = trial;
        }
    }
    (low + high) * 0.5
}

fn require_ellis(run: &Run) -> Result<(), String> {
    if run.ellis_benchmark {
        Ok(())
    } else {
        Err("This matter model requires the ultrastatic Ellis benchmark (a = 0).".into())
    }
}

#[derive(Clone, Copy, Debug, clap::Args)]
pub struct Evolution {
    /// Initial Hubble rate in s^-1. Zero gives the static Ellis solution
    #[arg(long, default_value_t = 0.01)]
    pub hubble: f64,
    /// Evolution duration in seconds
    #[arg(long, default_value_t = 100.0)]
    pub duration: f64,
}

pub struct Epoch {
    pub time: f64,
    pub scale: f64,
    pub radius: f64,
    pub hubble: f64,
    pub ghost_density: f64,
    pub dust_density: f64,
}

impl Evolution {
    pub fn solve(self, run: &Run) -> Result<Vec<Epoch>, String> {
        require_ellis(run)?;
        if !(0.0..=1e8).contains(&self.hubble) || !(1e-12..=1e20).contains(&self.duration) {
            return Err("Require 0 ≤ H₀ ≤ 1e8 s⁻¹ and 1e-12 ≤ duration ≤ 1e20 s.".into());
        }
        let throat = run.points[run.points.len() / 2];
        Ok((0..=256)
            .map(|i| {
                let time = self.duration * i as f64 / 256.0;
                let expansion = 1.0 + 1.5 * self.hubble * time;
                let scale = expansion.powf(2.0 / 3.0);
                let hubble = self.hubble / expansion;
                Epoch {
                    time,
                    scale,
                    radius: throat.r * scale,
                    hubble,
                    ghost_density: throat.rho / scale.powi(2),
                    dust_density: 3.0 * C * C * hubble.powi(2) / (8.0 * PI * G),
                }
            })
            .collect())
    }
}

pub fn evolution_summary(epochs: &[Epoch]) -> String {
    let first = &epochs[0];
    let last = &epochs[epochs.len() - 1];
    format!(
        "Exact spherical Einstein–scalar–dust solution\n\nExpanding Ellis spatial geometry with a massless ghost scalar\nand homogeneous, comoving pressureless dust (Λ = 0).\n\nCosmic time               {:.6e} s\nScale factor              {:.6e}\nAreal throat radius       {:.6e} → {:.6e} m\nHubble rate               {:.6e} → {:.6e} s⁻¹\nThroat ghost density      {:.6e} J/m³\nDust density              {:.6e} J/m³\n\nExpansion is homogeneous. Collapse and spatially varying backreaction require a different evolution solver.",
        last.time,
        last.scale,
        first.radius,
        last.radius,
        first.hubble,
        last.hubble,
        last.ghost_density,
        last.dust_density,
    )
}

pub fn write_evolution_csv(epochs: &[Epoch], mut out: impl Write) -> io::Result<()> {
    writeln!(
        out,
        "time_s,scale_factor,throat_radius_m,hubble_per_s,ghost_throat_J_per_m3,dust_J_per_m3"
    )?;
    for e in epochs {
        writeln!(
            out,
            "{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e}",
            e.time, e.scale, e.radius, e.hubble, e.ghost_density, e.dust_density
        )?;
    }
    out.flush()
}

#[derive(Clone, Copy, Debug, clap::Args)]
#[group(id = "ChronologyArgs")]
pub struct Chronology {
    /// Shortest external path in metres in the flat, synchronized exterior model
    #[arg(long, default_value_t = 299_792_458.0)]
    pub separation: f64,
    /// Signed mouth clock shift in seconds, measured on the exterior clock scale
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    pub offset: f64,
}

impl Chronology {
    pub fn report(self, run: &Run) -> Result<String, String> {
        if !(0.0..=1e30).contains(&self.separation) || !(-1e30..=1e30).contains(&self.offset) {
            return Err(
                "Require finite separation in [0, 1e30] m and offset in [−1e30, 1e30] s.".into(),
            );
        }
        // At both cut surfaces dt_ext = lapse * dt for matched stationary clocks.
        let legs = crate::causal::Legs::new(run, self.separation)?;
        let internal = legs.interior_s;
        let external = legs.exterior_s;
        let threshold = legs.threshold();
        let margin = threshold - self.offset.abs();
        let comparison_band =
            legs.resolution_s + f64::EPSILON * 8.0 * threshold.max(self.offset.abs());
        let result = if margin.abs() <= comparison_band {
            "Near the closed causal threshold at this resolution"
        } else if margin < 0.0 {
            "Modeled route allows a closed timelike curve"
        } else {
            "Modeled route has positive round-trip time"
        };
        Ok(format!(
            "Chronology diagnostic · idealized exterior return path\n\nInterior light leg       {internal:.6e} s\nExterior light leg       {external:.6e} s\nCritical clock shift     {threshold:.6e} s\nShortest loop margin     {margin:.6e} s\nResolution band          {comparison_band:.3e} s\n             {result}.\n\nThe standalone static interior has a global time function. This route model\nprescribes a clock shift and matches clock rates at the cut surfaces.\n\nHawking chronology protection remains unresolved by this test.\nA self-consistent exterior junction, formation history, compactly\ngenerated Cauchy horizon, quantum state, and backreaction are unevaluated.",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Config;

    #[test]
    fn symmetric_ghost_scalar_has_growing_eigenmode() {
        let coarse = ground_eigenvalue(16.0, 1024);
        let fine = ground_eigenvalue(16.0, 2048);
        assert!((-1.41..-1.39).contains(&fine));
        assert!((fine - coarse).abs() < 0.001);
    }

    #[test]
    fn dust_solution_obeys_friedmann_and_reaches_static_limit() {
        let run = Config::default().run().unwrap();
        let epochs = Evolution {
            hubble: 0.01,
            duration: 100.0,
        }
        .solve(&run)
        .unwrap();
        let initial = &epochs[0];
        let final_epoch = &epochs[256];
        assert!(
            (final_epoch.hubble.powi(2) * final_epoch.scale.powi(3) / initial.hubble.powi(2) - 1.0)
                .abs()
                < 1e-12
        );
        let static_epochs = Evolution {
            hubble: 0.0,
            duration: 1.0,
        }
        .solve(&run)
        .unwrap();
        assert_eq!(static_epochs[256].radius, run.config.radius);
        assert_eq!(static_epochs[256].dust_density, 0.0);
    }

    #[test]
    fn chronology_distinguishes_route_margins_and_threshold() {
        let run = Config::default().run().unwrap();
        for (offset, expected) in [
            (0.0, "positive round-trip"),
            (
                2.0 * run.config.extent * run.config.radius / C,
                "closed causal threshold",
            ),
            (-1.0, "closed timelike curve"),
        ] {
            let report = Chronology {
                separation: 0.0,
                offset,
            }
            .report(&run)
            .unwrap();
            assert!(report.contains(expected), "{report}");
        }
    }
}
