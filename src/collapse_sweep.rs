use clap::Args;
use std::{
    io::{self, Write},
    sync::atomic::AtomicBool,
};
use thorne_lab::collapse::{
    InitialData,
    evolution::{
        self, BoundaryTreatment, Numerics, PositivePulse, PulseMode, Settings, SpatialOrder,
    },
    null_signal,
};

#[derive(Args)]
pub struct Sweep {
    /// Comma-separated field amplitudes
    #[arg(long, value_delimiter = ',', default_value = "0.001,0.004")]
    amplitudes: Vec<f64>,
    /// Comma-separated half-widths in throat radii
    #[arg(long, value_delimiter = ',', default_value = "0.6,1.2")]
    widths: Vec<f64>,
    /// Comma-separated signed centers in throat radii
    #[arg(
        long,
        value_delimiter = ',',
        default_value = "0,-1.5",
        allow_hyphen_values = true
    )]
    centers: Vec<f64>,
    /// Comma-separated initial energy modes
    #[arg(long, value_delimiter = ',', default_value = "gradient,kinetic")]
    modes: Vec<PulseMode>,
    /// Comma-separated grid interval counts
    #[arg(long, value_delimiter = ',', default_value = "256,512,1024")]
    intervals: Vec<usize>,
    /// Comma-separated outer half-domain sizes in throat radii
    #[arg(long, value_delimiter = ',', default_value = "8")]
    extent: Vec<f64>,
    /// Interior spatial differencing order
    #[arg(long, value_enum, default_value_t = SpatialOrder::Second)]
    spatial_order: SpatialOrder,
    #[arg(long, default_value_t = 64)]
    output_intervals: usize,
    #[arg(long, value_enum, default_value_t = BoundaryTreatment::Fixed)]
    boundary: BoundaryTreatment,
    /// Also trace a radial light signal on every accepted evolution
    #[arg(long)]
    trace: bool,
    #[arg(long, allow_negative_numbers = true, default_value_t = -1.0)]
    emitter: f64,
    #[arg(long, allow_negative_numbers = true, default_value_t = 1.0)]
    receiver: f64,
    #[arg(long, default_value_t = 0.25)]
    launch: f64,
    /// Duration in throat radii divided by c
    #[arg(long, default_value_t = 2.5)]
    duration: f64,
    #[arg(long, default_value_t = 0.004)]
    constraint_limit: f64,
}

impl Sweep {
    pub fn run(self) -> Result<(), String> {
        let cancelled = AtomicBool::new(false);
        let settings = Settings {
            duration: self.duration,
            constraint_limit: self.constraint_limit,
        };
        let mut writer = io::BufWriter::new(io::stdout().lock());
        write_report(&mut writer, &self, settings, &cancelled)?;
        writer.flush().map_err(|error| error.to_string())
    }
}

fn write_report(
    out: &mut impl Write,
    sweep: &Sweep,
    settings: Settings,
    cancelled: &AtomicBool,
) -> Result<(), String> {
    let numerics = Numerics {
        spatial_order: sweep.spatial_order,
        output_intervals: sweep.output_intervals,
        boundary: sweep.boundary,
        ..Numerics::default()
    };
    let signal = sweep
        .trace
        .then_some((sweep.emitter, sweep.receiver, sweep.launch));
    writeln!(out, "intervals,mode,amplitude,half_width_r0,center_r0,stop,stop_time_r0_over_c,radius_trend,first_trapped_candidate_r0_over_c,initial_scaled_positive_energy,final_min_radius_r0,final_min_location_r0,final_control_delta_r0,peak_hamiltonian_residual,peak_momentum_residual,half_domain_r0,dx_r0,spatial_order,boundary,radial_reception,receiver_frequency_ratio")
        .map_err(|error| error.to_string())?;
    for (&extent, &intervals) in sweep
        .extent
        .iter()
        .flat_map(|extent| sweep.intervals.iter().map(move |n| (extent, n)))
    {
        let data = InitialData {
            amplitude: 0.0,
            width: 2.0,
            extent,
            intervals,
        };
        let control =
            evolution::solve_configured(data, settings, None, numerics, cancelled, |_| {})?;
        write_row(out, &control, Some(&control), None, signal)?;
        if control.stop != evolution::Stop::Completed {
            return Err(format!(
                "The no-pulse control at {intervals} intervals stopped before the requested time."
            ));
        }
        for &mode in &sweep.modes {
            for &amplitude in &sweep.amplitudes {
                for &width in &sweep.widths {
                    for &center in &sweep.centers {
                        let pulse = PositivePulse {
                            amplitude,
                            width,
                            center,
                        };
                        let result = evolution::solve_configured(
                            data,
                            settings,
                            Some((pulse, mode)),
                            numerics,
                            cancelled,
                            |_| {},
                        )?;
                        write_row(out, &result, Some(&control), Some((pulse, mode)), signal)?;
                    }
                }
            }
        }
        out.flush().map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn write_row(
    out: &mut impl Write,
    run: &evolution::ResultSet,
    control: Option<&evolution::ResultSet>,
    disturbance: Option<(PositivePulse, PulseMode)>,
    signal: Option<(f64, f64, f64)>,
) -> Result<(), String> {
    let report = run.assess(control);
    let intervals = run.data.intervals;
    let trace = signal
        .map(|(emitter, receiver, launch)| null_signal::trace(run, emitter, receiver, launch));
    let reception = match &trace {
        Some(Ok(trace)) => format!("{:?}", trace.reception),
        Some(Err(_)) => "NoTrustedTrace".to_owned(),
        None => String::new(),
    };
    let frequency = trace
        .and_then(Result::ok)
        .filter(|trace| trace.reception == null_signal::Reception::Received)
        .and_then(|trace| trace.samples.last().map(|sample| sample.frequency_ratio));
    let initial = run
        .frames
        .first()
        .map(|frame| frame.positive_energy_integral());
    let last = run.frames.last();
    let minimum = last.and_then(evolution::Frame::minimum);
    let baseline = control
        .zip(run.frames.len().checked_sub(1))
        .and_then(|(control, index)| control.frames.get(index))
        .and_then(evolution::Frame::minimum);
    let delta = minimum
        .zip(baseline)
        .map(|(point, reference)| point.radius - reference.radius);
    let peak =
        |residual: fn(&evolution::Frame) -> f64| run.frames.iter().map(residual).reduce(f64::max);
    let number =
        |value: Option<f64>| value.map_or_else(String::new, |value| format!("{value:.12e}"));
    writeln!(
        out,
        "{intervals},{},{},{},{},{:?},{:.12e},{:?},{},{},{},{},{},{},{},{:.12e},{:.12e},{:?},{:?},{},{}",
        disturbance.map_or("control", |(_, mode)| mode.label()),
        number(disturbance.map(|(pulse, _)| pulse.amplitude)),
        number(disturbance.map(|(pulse, _)| pulse.width)),
        number(disturbance.map(|(pulse, _)| pulse.center)),
        run.stop,
        run.stop_time,
        report.radius_trend,
        number(report.first_trapped_candidate_time),
        number(initial),
        number(minimum.map(|point| point.radius)),
        number(minimum.map(|point| point.x)),
        number(delta),
        number(peak(|frame| frame.max_hamiltonian)),
        number(peak(|frame| frame.max_momentum)),
        run.data.extent,
        run.dx,
        run.spatial_order,
        run.boundary,
        reception,
        number(frequency),
    )
    .map_err(|error| error.to_string())
}
