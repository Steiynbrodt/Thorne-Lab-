//! Matched-time observables and profile errors on common grid locations.

use super::{
    evolution::{Frame, Point, ResultSet},
    null_signal,
};

pub struct Row {
    pub time: f64,
    pub minimum_radius: [f64; 3],
    pub hamiltonian: [f64; 3],
    pub momentum: [f64; 3],
    pub radius_difference: [f64; 2],
    pub radius_order: Option<f64>,
}

/// Compare three recordings at common accepted slices on the first run's grid.
/// Require nested sample locations so interpolation cannot set the observed order.
pub fn compare(runs: [&ResultSet; 3], half_width: f64) -> Result<Vec<Row>, String> {
    let base = runs[0];
    if !half_width.is_finite() || half_width <= 0.0 {
        return Err("Comparison half-width must be positive and finite.".into());
    }
    for run in runs {
        null_signal::validate_grid(run)?;
        if run.settings.duration != base.settings.duration
            || run.output_intervals != base.output_intervals
            || run.data.amplitude != base.data.amplitude
            || run.data.width != base.data.width
            || run.initial_profile != base.initial_profile
            || run.positive_pulse != base.positive_pulse
            || run.pulse_mode != base.pulse_mode
        {
            return Err("Use matched initial data, pulse, duration and output schedule.".into());
        }
        let points = &run.frames[0].points;
        if points[0].x > -half_width || points.last().unwrap().x < half_width {
            return Err("Comparison window is outside the trusted grid.".into());
        }
    }

    let locations = base.frames[0]
        .points
        .iter()
        .enumerate()
        .filter(|(_, point)| point.x.abs() <= half_width)
        .map(|(i, point)| {
            let neighbor = |run: &ResultSet| {
                let points = &run.frames[0].points;
                let index = points.partition_point(|p| p.x < point.x);
                let found = [index.checked_sub(1), Some(index)]
                    .into_iter()
                    .flatten()
                    .find(|&j| {
                        points.get(j).is_some_and(|candidate| {
                            (candidate.x - point.x).abs() <= 1e-10 * run.dx
                        })
                    });
                found.ok_or_else(|| "Grids do not share the requested sample locations.".to_owned())
            };
            Ok([i, neighbor(runs[1])?, neighbor(runs[2])?])
        })
        .collect::<Result<Vec<_>, String>>()?;
    if locations.len() < 3 {
        return Err("Comparison window needs at least three common grid points.".into());
    }

    let frames = runs.iter().map(|run| run.frames.len()).min().unwrap();
    let ratio = runs[0].dx / runs[1].dx;
    let refining = ratio > 1.0 && (ratio - runs[1].dx / runs[2].dx).abs() < 1e-10;
    (0..frames)
        .map(|i| {
            let slices = runs.map(|run| &run.frames[i]);
            if slices.iter().any(|frame| frame.time != slices[0].time) {
                return Err("Recording time grids do not match.".into());
            }
            let mut radius_difference = [0.0_f64; 2];
            for indices in &locations {
                let radius =
                    std::array::from_fn::<_, 3, _>(|j| slices[j].points[indices[j]].radius);
                for j in 0..2 {
                    radius_difference[j] =
                        radius_difference[j].max((radius[j] - radius[j + 1]).abs());
                }
            }
            let extrema =
                |frame: &Frame, measure: fn(&Point) -> f64, combine: fn(f64, f64) -> f64, start| {
                    frame
                        .points
                        .iter()
                        .filter(|point| point.x.abs() <= half_width)
                        .map(measure)
                        .fold(start, combine)
                };
            let order = (refining && radius_difference.iter().all(|&d| d > 1e-14))
                .then(|| (radius_difference[0] / radius_difference[1]).ln() / ratio.ln());
            Ok(Row {
                time: slices[0].time,
                minimum_radius: slices.map(|f| extrema(f, |p| p.radius, f64::min, f64::INFINITY)),
                hamiltonian: slices.map(|f| extrema(f, |p| p.hamiltonian.abs(), f64::max, 0.0)),
                momentum: slices.map(|f| extrema(f, |p| p.momentum.abs(), f64::max, 0.0)),
                radius_difference,
                radius_order: order,
            })
        })
        .collect()
}
