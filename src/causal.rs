//! Prescribed chronology kinematics on the exterior clock, independent of expansion.

use crate::{C, Run};

#[derive(Clone, Copy)]
pub struct Legs {
    pub interior_s: f64,
    pub exterior_s: f64,
    pub resolution_s: f64,
}

impl Legs {
    pub fn new(run: &Run, separation_m: f64) -> Result<Self, String> {
        if !(0.0..=1e30).contains(&separation_m) {
            return Err("Exterior separation must be in [0, 1e30] m.".into());
        }
        let endpoint = run.points.last().ok_or("Missing endpoint.")?;
        Ok(Self {
            interior_s: endpoint.light_time * endpoint.lapse,
            exterior_s: separation_m / C,
            resolution_s: run.light_delta * endpoint.lapse
                + f64::EPSILON * run.points.len() as f64 * endpoint.light_time * endpoint.lapse,
        })
    }

    pub fn threshold(self) -> f64 {
        self.interior_s + self.exterior_s
    }

    /// Route in the direction that gains time. Exterior coordinates are in light-seconds.
    pub fn route(self, launch: f64, offset: f64) -> Path {
        let from_x = if offset.is_sign_negative() {
            self.exterior_s
        } else {
            0.0
        };
        let to_x = self.exterior_s - from_x;
        let receive = launch + self.interior_s - offset.abs();
        let close = receive + self.exterior_s;
        Path {
            launch,
            receive,
            close,
            from_x,
            to_x,
            margin: self.threshold() - offset.abs(),
        }
    }
}

pub struct Path {
    pub launch: f64,
    pub receive: f64,
    pub close: f64,
    pub from_x: f64,
    pub to_x: f64,
    pub margin: f64,
}

pub struct Sweep {
    pub from: f64,
    pub to: f64,
    pub duration: f64,
}

impl Sweep {
    pub fn validate(&self) -> Result<(), String> {
        if !(-1e30..=1e30).contains(&self.from)
            || !(-1e30..=1e30).contains(&self.to)
            || !(1e-12..=1e30).contains(&self.duration)
        {
            return Err(
                "Use finite offsets within ±1e30 s and a positive duration in [1e-12, 1e30] s."
                    .into(),
            );
        }
        Ok(())
    }

    pub fn offset(&self, t: f64) -> f64 {
        self.from + (self.to - self.from) * (t / self.duration)
    }

    pub fn threshold_times(&self, legs: Legs) -> Vec<f64> {
        if self.from == self.to {
            return vec![];
        }
        let mut events: Vec<_> = [-legs.threshold(), legs.threshold()]
            .into_iter()
            .filter_map(|offset| {
                let fraction = (offset - self.from) / (self.to - self.from);
                (0.0..=1.0)
                    .contains(&fraction)
                    .then_some(self.duration * fraction)
            })
            .collect();
        events.sort_by(f64::total_cmp);
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn causal_sweep_events_have_zero_margin_in_the_prescribed_clock() {
        let legs = Legs {
            interior_s: 0.1,
            exterior_s: 1.0,
            resolution_s: 0.0,
        };
        let sweep = Sweep {
            from: -2.0,
            to: 2.0,
            duration: 4.0,
        };
        let events = sweep.threshold_times(legs);
        assert_eq!(events.len(), 2);
        assert!(events[0] < events[1]);
        for t in events {
            let route = legs.route(t, sweep.offset(t));
            assert!(route.margin.abs() < 1e-14);
            assert!((route.close - route.launch).abs() < 1e-14);
        }
    }
}
