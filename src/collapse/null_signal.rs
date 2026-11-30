//! Test light rays on accepted slices of the spherical conformal evolution.

use super::evolution::{Frame, Point, ResultSet, Stop};
use serde::Serialize;
use std::{
    fs::File,
    io::{BufReader, Read},
    path::Path,
};

const RECORD_LIMIT: u64 = 512 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Reception {
    Received,
    BeyondRecordedTime,
    EvolutionStopped,
}

#[derive(Clone, Copy, Serialize)]
pub struct Sample {
    pub time: f64,
    pub x: f64,
    pub areal_radius: f64,
    pub theta_plus: f64,
    pub theta_minus: f64,
    pub mass_aspect: f64,
    pub frequency_ratio: f64,
}

pub struct Trace {
    pub reception: Reception,
    pub expected_arrival: f64,
    pub samples: Vec<Sample>,
}

pub fn read_record(path: &Path) -> Result<ResultSet, String> {
    let file = File::open(path).map_err(|error| error.to_string())?;
    if file.metadata().map_err(|error| error.to_string())?.len() > RECORD_LIMIT {
        return Err("Collapse recording exceeds the 512 MiB input limit.".into());
    }
    let record: ResultSet = serde_json::from_reader(BufReader::new(file).take(RECORD_LIMIT + 1))
        .map_err(|error| error.to_string())?;
    Ok(record)
}

pub fn trace(
    run: &ResultSet,
    emitting_x: f64,
    receiving_x: f64,
    launch: f64,
) -> Result<Trace, String> {
    validate_grid(run)?;
    let first = &run.frames[0];
    let last = run.frames.last().unwrap();
    let left = first.points.first().unwrap().x;
    let right = first.points.last().unwrap().x;
    if !(left..=right).contains(&emitting_x)
        || !(left..=right).contains(&receiving_x)
        || emitting_x == receiving_x
        || !(first.time..=last.time).contains(&launch)
    {
        return Err(
            "Choose distinct endpoints and a launch time inside the trusted space-time recording."
                .into(),
        );
    }
    let expected_arrival = launch + (receiving_x - emitting_x).abs();
    let direction = (receiving_x - emitting_x).signum();
    let end = last.time.min(expected_arrival);
    let initial_lapse = interpolate(run, launch, emitting_x, |p| p.metric_a);
    let mut samples = Vec::new();
    for time in std::iter::once(launch)
        .chain(
            run.frames
                .iter()
                .map(|frame| frame.time)
                .filter(|time| launch < *time && *time < end),
        )
        .chain((end > launch).then_some(end))
    {
        // The conformally flat radial metric gives dx/dt = ±1 exactly.
        let x = if time == expected_arrival {
            receiving_x
        } else {
            (emitting_x + direction * (time - launch)).clamp(left, right)
        };
        let radius = interpolate(run, time, x, |p| p.radius);
        let plus = interpolate(run, time, x, |p| p.theta_plus);
        let minus = interpolate(run, time, x, |p| p.theta_minus);
        let log_lapse = interpolate(run, time, x, |p| p.metric_a);
        samples.push(Sample {
            time,
            x,
            areal_radius: radius,
            theta_plus: plus,
            theta_minus: minus,
            mass_aspect: misner_sharp_mass(radius, plus, minus),
            frequency_ratio: (initial_lapse - log_lapse).exp(),
        });
    }
    let reception = if end == expected_arrival {
        Reception::Received
    } else if run.stop == Stop::Completed {
        Reception::BeyondRecordedTime
    } else {
        Reception::EvolutionStopped
    };
    Ok(Trace {
        reception,
        expected_arrival,
        samples,
    })
}

pub fn misner_sharp_mass(radius: f64, theta_plus: f64, theta_minus: f64) -> f64 {
    radius / 2.0 * (1.0 + radius.powi(2) * theta_plus * theta_minus / 4.0)
}

pub(super) fn validate_grid(run: &ResultSet) -> Result<(), String> {
    let invalid = || "Collapse recording has no valid, shared conformal grid.".to_owned();
    let first = run.frames.first().ok_or_else(invalid)?;
    if run.model_version != "spherical-einstein-ghost-scalar-conformal/pilot-v1"
        || first.points.len() < 2
        || first.points.len() > 16385
        || !(2..=512).contains(&run.output_intervals)
        || run.frames.len() > run.output_intervals + 1
        || !first.points.windows(2).all(|p| p[0].x < p[1].x)
        || !run.frames.windows(2).all(|f| f[0].time < f[1].time)
    {
        return Err(invalid());
    }
    for frame in &run.frames {
        if !frame.time.is_finite()
            || frame.points.len() != first.points.len()
            || !frame
                .points
                .iter()
                .zip(&first.points)
                .all(|(p, reference)| {
                    p.x == reference.x
                        && p.x.is_finite()
                        && p.radius > 0.0
                        && [p.radius, p.metric_a, p.theta_plus, p.theta_minus]
                            .into_iter()
                            .all(f64::is_finite)
                        && p.metric_a.abs() <= 12.0
                })
        {
            return Err(invalid());
        }
    }
    Ok(())
}

fn interpolate(run: &ResultSet, time: f64, x: f64, field: impl Fn(&Point) -> f64) -> f64 {
    let spatial = |frame: &Frame| {
        let hi = frame
            .points
            .partition_point(|point| point.x < x)
            .clamp(1, frame.points.len() - 1);
        let (a, b) = (&frame.points[hi - 1], &frame.points[hi]);
        lerp(field(a), field(b), (x - a.x) / (b.x - a.x))
    };
    let hi = run.frames.partition_point(|frame| frame.time < time);
    if hi == 0 {
        return spatial(&run.frames[0]);
    }
    let (a, b) = (&run.frames[hi - 1], &run.frames[hi]);
    lerp(spatial(a), spatial(b), (time - a.time) / (b.time - a.time))
}

fn lerp(a: f64, b: f64, amount: f64) -> f64 {
    a + amount * (b - a)
}
