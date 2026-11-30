use crate::{
    C, Config,
    geometry::{MetricSample, StaticGeometry, diagnose},
};

#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub l: f64,
    pub r: f64,
    pub z: f64,
    pub lapse: f64,
    pub rho: f64,
    pub pr: f64,
    pub pt: f64,
    pub ricci: f64,
    pub spatial_ricci: f64,
    pub kretschmann: f64,
    pub light_time: f64,
    pub traveler: Option<Traveler>,
}

impl Point {
    pub fn nec(self) -> f64 {
        self.rho + self.pr
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Traveler {
    pub beta: f64,
    pub time: f64,
    pub proper_time: f64,
    pub radial_tide: f64,
    pub lateral_tide: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Passage {
    Crosses,
    Turns { l: f64 },
    ThroatAsymptote,
}

pub struct Run {
    pub config: Config,
    pub(crate) builtin: bool,
    pub(crate) ellis_benchmark: bool,
    pub(crate) flare_out_slope: f64,
    pub points: Vec<Point>,
    pub passage: Passage,
    pub anec_segment: f64,
    pub anec_delta: f64,
    pub light_delta: f64,
    pub time_delta: Option<f64>,
    pub proper_delta: Option<f64>,
    pub peak_tide: Option<f64>,
}

#[derive(Default, Clone, Copy)]
struct Integrals {
    light: f64,
    time: f64,
    proper: f64,
    anec: f64,
}

struct Node {
    point: Point,
    curvature: [f64; 4],
    log_gamma: f64,
    rates: Integrals,
}

struct RadialProblem<'a, M> {
    config: Config,
    geometry: &'a M,
    launch_log_gamma: f64,
    endpoint_phi: f64,
    throat_phi: f64,
}

pub(crate) fn solve(
    config: Config,
    geometry: &impl StaticGeometry,
    builtin: bool,
) -> Result<Run, String> {
    let throat = geometry.sample(0.0);
    let endpoint = geometry.sample(config.extent);
    diagnose(0.0, config.radius, throat)?;
    diagnose(config.extent, config.radius, endpoint)?;
    if throat.radius_ratio != 1.0
        || throat.radius_prime != 0.0
        || throat.radius_second <= 0.0
        || throat.phi_prime != 0.0
    {
        return Err("Require a smooth flaring throat with r/r₀ = 1 at l = 0.".into());
    }
    let problem = RadialProblem {
        config,
        geometry,
        launch_log_gamma: -0.5 * (-config.beta.powi(2)).ln_1p(),
        endpoint_phi: endpoint.phi,
        throat_phi: throat.phi,
    };
    let passage = problem.passage()?;
    let crosses = passage == Passage::Crosses;
    let coarse = problem.integrate(config.steps, crosses, |_, _| {})?;
    let mut points = Vec::with_capacity(2 * config.steps + 1);
    let mut peak = 0.0_f64;
    let fine = problem.integrate(config.steps * 2, crosses, |node, totals| {
        let mut point = node.point;
        point.light_time = totals.light;
        if crosses {
            let traveler = problem.traveler(node.log_gamma, totals, node.curvature);
            peak = peak.max(traveler.radial_tide).max(traveler.lateral_tide);
            point.traveler = Some(traveler);
        }
        points.push(point);
    })?;
    if points.iter().any(|p| {
        p.traveler.is_some_and(|t| {
            ![t.beta, t.radial_tide, t.lateral_tide]
                .iter()
                .all(|v| v.is_finite())
        })
    }) {
        return Err("Traveler diagnostics exceed numerical range.".into());
    }
    Ok(Run {
        config,
        builtin,
        ellis_benchmark: builtin && config.redshift == 0.0,
        flare_out_slope: 1.0 - 2.0 * throat.radius_second,
        points,
        passage,
        anec_segment: fine.anec,
        anec_delta: (fine.anec - coarse.anec).abs(),
        light_delta: (fine.light - coarse.light).abs(),
        time_delta: crosses.then_some((fine.time - coarse.time).abs()),
        proper_delta: crosses.then_some((fine.proper - coarse.proper).abs()),
        peak_tide: crosses.then_some(peak),
    })
}

impl<M: StaticGeometry> RadialProblem<'_, M> {
    fn log_gamma(&self, phi: f64) -> f64 {
        self.launch_log_gamma + (self.endpoint_phi - phi)
    }

    fn passage(&self) -> Result<Passage, String> {
        let throat = self.log_gamma(self.throat_phi);
        let roundoff = 8.0 * f64::EPSILON * self.throat_phi.abs().max(self.endpoint_phi.abs());
        if throat.abs() <= roundoff {
            return Ok(Passage::ThroatAsymptote);
        }
        if throat > 0.0 {
            return Ok(Passage::Crosses);
        }

        // Bracket the turning point on the incoming side. A monotone profile
        // ensures this is the launch trajectory's first barrier.
        let (mut left, mut right) = (-self.config.extent, 0.0);
        for _ in 0..64 {
            let x = left + (right - left) * 0.5;
            let phi = self.geometry.sample(x).phi;
            if !phi.is_finite() {
                return Err(format!("Invalid redshift potential at l/r₀ = {x:.6e}."));
            }
            if self.log_gamma(phi) > 0.0 {
                left = x;
            } else {
                right = x;
            }
        }
        Ok(Passage::Turns {
            l: (left + right) * 0.5 * self.config.radius,
        })
    }

    fn traveler(&self, log_gamma: f64, totals: Integrals, curvature: [f64; 4]) -> Traveler {
        let twice_log_gamma = 2.0 * log_gamma;
        let momentum_squared = twice_log_gamma.exp_m1();
        let [a, b, c, _] = curvature;
        let scale = C * C * self.config.length;
        Traveler {
            beta: (-(-twice_log_gamma).exp_m1()).sqrt(),
            time: totals.time,
            proper_time: totals.proper,
            radial_tide: scale * a.abs(),
            lateral_tide: scale * (b + momentum_squared * (b + c)).abs(),
        }
    }

    fn node(&self, x: f64, crosses: bool) -> Result<Node, String> {
        let sample = self.geometry.sample(x);
        let (point, curvature) = diagnose(x, self.config.radius, sample)?;
        let MetricSample {
            phi,
            phi_prime,
            radius_prime,
            ..
        } = sample;
        let redshift_change = self.endpoint_phi - self.throat_phi;
        if (radius_prime * x < 0.0)
            || radius_prime.abs() > 1.0
            || phi_prime * x * redshift_change < 0.0
            || (redshift_change == 0.0 && (phi != self.throat_phi || phi_prime != 0.0))
        {
            return Err(format!(
                "Sample violates radial geometry assumptions at l/r₀ = {x:.6e}."
            ));
        }
        let light = self.config.radius / (C * point.lapse);
        let mut rates = Integrals {
            light,
            anec: self.config.radius * point.nec() / point.lapse,
            ..Default::default()
        };
        let log_gamma = self.log_gamma(phi);
        if crosses {
            rates.time = light / (-(-2.0 * log_gamma).exp_m1()).sqrt();
            rates.proper = self.config.radius / (C * (2.0 * log_gamma).exp_m1().sqrt());
        }
        Ok(Node {
            point,
            curvature,
            log_gamma,
            rates,
        })
    }

    fn integrate(
        &self,
        steps: usize,
        crosses: bool,
        mut record: impl FnMut(Node, Integrals),
    ) -> Result<Integrals, String> {
        let extent = self.config.extent;
        let h = 2.0 * extent / steps as f64;
        let x_at = |i: f64| extent * (2.0 * i / steps as f64 - 1.0);
        let mut totals = Integrals::default();
        let start = self.node(-extent, crosses)?;
        let mut left = start.rates;
        record(start, totals);
        for i in 1..=steps {
            let middle = self.node(x_at(i as f64 - 0.5), crosses)?.rates;
            let node = self.node(x_at(i as f64), crosses)?;
            let right = node.rates;
            totals.light += h / 6.0 * (left.light + 4.0 * middle.light + right.light);
            totals.time += h / 6.0 * (left.time + 4.0 * middle.time + right.time);
            totals.proper += h / 6.0 * (left.proper + 4.0 * middle.proper + right.proper);
            totals.anec += h / 6.0 * (left.anec + 4.0 * middle.anec + right.anec);
            record(node, totals);
            left = right;
        }
        if ![totals.light, totals.time, totals.proper, totals.anec]
            .iter()
            .all(|v| v.is_finite())
        {
            return Err(
                "Radial quadrature exceeds numerical range or encountered a forbidden region."
                    .into(),
            );
        }
        Ok(totals)
    }
}
