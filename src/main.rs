mod collapse_sweep;
mod gui;

use clap::{Parser, Subcommand};
use std::{
    fs::File,
    io::{self, BufWriter},
    path::PathBuf,
    process::ExitCode,
    sync::atomic::AtomicBool,
};
use thorne_lab::{
    Config,
    collapse::{
        InitialData,
        evolution::{self, PositivePulse, PulseMode, Settings},
    },
    output_path::write_numbered, particles, quantum_budget::{Budget, MagneticBudget}, replay,
    research::{self, Chronology, Evolution},
};

#[derive(Parser)]
#[command(
    version,
    about = "Morris–Thorne wormhole geometry and radial test-particle laboratory"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Open the desktop laboratory (also the default)
    Gui {
        #[command(flatten)]
        config: Config,
    },
    /// Run a scenario and optionally export the sampled profiles
    Run {
        #[command(flatten)]
        config: Config,
        /// Write CSV to this path, or use '-' for stdout
        #[arg(long)]
        csv: Option<PathBuf>,
    },
    /// Compute the regular spherical instability of the Ellis ghost-scalar benchmark
    Stability {
        #[command(flatten)]
        config: Config,
    },
    /// Evolve an exact expanding Einstein–scalar–dust solution
    Evolve {
        #[command(flatten)]
        config: Config,
        #[command(flatten)]
        evolution: Evolution,
        /// Save the evolution history to a new CSV file
        #[arg(long)]
        csv: Option<PathBuf>,
        /// Save a complete, indexed analytical expansion recording
        #[arg(long)]
        record: Option<PathBuf>,
    },
    /// Inspect an expansion recording and optionally stream its samples as CSV
    Replay {
        recording: PathBuf,
        #[arg(long)]
        csv: Option<PathBuf>,
        #[arg(long, default_value_t = 0)]
        frame: u64,
    },
    /// Run a JSON list of independent equatorial geodesics and record their histories
    Particles {
        #[command(flatten)]
        config: Config,
        /// JSON array of Launch values; omit to use the built-in massive probe
        #[arg(long)]
        launches: Option<PathBuf>,
        #[arg(long)]
        record: PathBuf,
        #[arg(long, default_value_t = 12.0)]
        duration: f64,
        #[arg(long, default_value_t = 480)]
        output_intervals: usize,
        #[arg(long, default_value_t = 1e-9)]
        tolerance: f64,
        #[arg(
            long,
            default_value = "Which trajectories traverse the selected geometry?"
        )]
        hypothesis: String,
    },
    /// Run the coupled short-time Einstein–scalar pilot in units r0=c=1
    Collapse {
        #[arg(long, default_value_t = 0.005, allow_negative_numbers = true)]
        amplitude: f64,
        #[arg(long, default_value_t = 2.0)]
        width: f64,
        #[arg(long, default_value_t = 8.0)]
        extent: f64,
        #[arg(long, default_value_t = 1024)]
        intervals: usize,
        #[arg(long, default_value_t = 0.8)]
        duration: f64,
        #[arg(long, default_value_t = 0.004)]
        constraint_limit: f64,
        #[arg(long)]
        pulse_amplitude: Option<f64>,
        /// Initial scalar gradient energy or kinetic energy
        #[arg(long, value_enum, default_value_t = PulseMode::Gradient, requires_if("kinetic", "pulse_amplitude"))]
        pulse_mode: PulseMode,
        /// Run a matched no-pulse baseline for the outcome report
        #[arg(long, requires = "pulse_amplitude")]
        compare_control: bool,
        #[arg(long, default_value_t = -2.0, allow_negative_numbers = true)]
        pulse_center: f64,
        #[arg(long, default_value_t = 0.9)]
        pulse_width: f64,
        /// Write the dimensionless pilot state as JSON
        #[arg(long)]
        record: Option<PathBuf>,
    },
    /// Sweep localized scalar disturbances against grid-matched controls and emit CSV
    CollapseSweep(collapse_sweep::Sweep),
    /// Estimate Ellis support energy and compare with ideal quantum Casimir stress
    QuantumBudget {
        /// Throat diameter in nanometres
        #[arg(long, default_value_t = 1064.0)]
        diameter_nm: f64,
        /// Ideal parallel-plate spacing in nanometres
        #[arg(long, default_value_t = 100.0)]
        gap_nm: f64,
        /// Optional interval in seconds for the hypothetical |energy| / interval rate
        #[arg(long)]
        interval_s: Option<f64>,
    },
    /// Size the magnetic Casimir throat and compare its binding energy with a photon
    MagneticBudget {
        /// Throat diameter in nanometres
        #[arg(long, default_value_t = 1064.0)]
        diameter_nm: f64,
        /// Dimensionless gauge coupling in the MMP convention
        #[arg(long, default_value_t = 0.3)]
        coupling: f64,
        /// Incident photon wavelength in nanometres
        #[arg(long, default_value_t = 1064.0)]
        wavelength_nm: f64,
    },
    /// Test a prescribed mouth clock offset and exterior return path
    Chronology {
        #[command(flatten)]
        config: Config,
        #[command(flatten)]
        chronology: Chronology,
    },
}

fn execute() -> Result<(), String> {
    match Cli::parse().command {
        None => gui::launch(Config::default()),
        Some(Command::Gui { config }) => gui::launch(config),
        Some(Command::CollapseSweep(sweep)) => sweep.run(),
        Some(Command::QuantumBudget {
            diameter_nm,
            gap_nm,
            interval_s,
        }) => {
            let budget = Budget::calculate(diameter_nm * 1e-9, gap_nm * 1e-9, interval_s)?;
            println!("Ellis support energy (both ends)  {:.6e} J", budget.support_energy_j);
            println!("Throat radial NEC                 {:.6e} J/m³", budget.throat_nec_j_m3);
            println!("Ideal Casimir normal NEC          {:.6e} J/m³", budget.casimir_nec_j_m3);
            println!("Formal stress-matching plate gap  {:.6e} m", budget.matching_gap_m);
            if let Some(power) = budget.equivalent_power_w {
                println!("Hypothetical energy budget rate   {power:.6e} W");
            }
            println!("{}", Budget::SCOPE);
            Ok(())
        }
        Some(Command::MagneticBudget {
            diameter_nm,
            coupling,
            wavelength_nm,
        }) => {
            let budget = MagneticBudget::calculate(diameter_nm * 1e-9, coupling, wavelength_nm * 1e-9)?;
            println!("Magnetic flux number           {:.6e}", budget.flux_quanta);
            println!("Pair reference rest energy     {:.6e} J", budget.pair_rest_energy_j);
            println!("Throat binding energy          {:.6e} J", budget.binding_energy_j);
            println!("Incident photon energy         {:.6e} J", budget.photon_energy_j);
            println!("Interior light-travel time     {:.6e} s", budget.crossing_time_s);
            println!(
                "Wavelength at binding energy   {:.6e} m",
                budget.binding_energy_wavelength_m()
            );
            println!("{}", MagneticBudget::SCOPE);
            Ok(())
        }
        Some(Command::Stability { config }) => {
            println!("{}", research::stability(&config.run()?)?);
            Ok(())
        }
        Some(Command::Chronology { config, chronology }) => {
            println!("{}", chronology.report(&config.run()?)?);
            Ok(())
        }
        Some(Command::Evolve {
            config,
            evolution,
            csv,
            record,
        }) => {
            let run = config.run()?;
            let epochs = evolution.solve(&run)?;
            if let Some(path) = record {
                let (metadata, frames) = replay::generate(&run, evolution)?;
                let actual = replay::save_numbered(&path, &metadata, &frames)
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                println!("Saved {}", actual.display());
            }
            if let Some(path) = csv {
                let actual = write_numbered(&path, |writer| research::write_evolution_csv(&epochs, writer))
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                println!("Saved {}", actual.display());
            }
            println!("{}", research::evolution_summary(&epochs));
            Ok(())
        }
        Some(Command::Replay {
            recording,
            csv,
            frame,
        }) => {
            let mut source = replay::Recording::open(&recording).map_err(|e| e.to_string())?;
            let snapshot = source.frame(frame).map_err(|e| e.to_string())?;
            println!(
                "{} · {}",
                source.metadata().model,
                source.metadata().time_convention
            );
            println!("{snapshot:#?}");
            if let Some(path) = csv {
                let actual = write_numbered(&path, |writer| replay::write_csv(&mut source, writer))
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                println!("Saved {}", actual.display());
            }
            Ok(())
        }
        Some(Command::Particles {
            config,
            launches,
            record,
            duration,
            output_intervals,
            tolerance,
            hypothesis,
        }) => {
            let launches = if let Some(path) = launches {
                let file = File::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                if file.metadata().map_err(|e| e.to_string())?.len() > 1_048_576 {
                    return Err("Launch list exceeds 1 MiB.".into());
                }
                serde_json::from_reader(std::io::BufReader::new(file)).map_err(|e| e.to_string())?
            } else {
                vec![particles::Launch::default()]
            };
            let experiment = particles::simulate(
                config,
                &launches,
                particles::Integration {
                    duration_in_r_over_c: duration,
                    output_intervals,
                    tolerance,
                },
                hypothesis,
                &AtomicBool::new(false),
                |_| {},
            )?;
            let actual = experiment.save_numbered(&record)?;
            println!(
                "Recorded {} trajectories · {} · {}",
                experiment.trajectories.len(),
                experiment.time_convention,
                actual.display()
            );
            Ok(())
        }
        Some(Command::Collapse {
            amplitude,
            width,
            extent,
            intervals,
            duration,
            constraint_limit,
            pulse_amplitude,
            pulse_mode,
            compare_control,
            pulse_center,
            pulse_width,
            record,
        }) => {
            let pulse = pulse_amplitude.map(|amplitude| PositivePulse {
                amplitude,
                center: pulse_center,
                width: pulse_width,
            });
            let data = InitialData { amplitude, width, extent, intervals };
            let settings = Settings { duration, constraint_limit };
            let cancelled = AtomicBool::new(false);
            let result = evolution::solve_with_disturbance(
                data, settings, pulse.map(|pulse| (pulse, pulse_mode)), &cancelled, |_| {},
            )?;
            let control = compare_control
                .then(|| evolution::solve(data, settings, &cancelled, |_| {}))
                .transpose()?;
            let assessment = result.assess(control.as_ref());
            println!(
                "Radius trend {:?} · reference {}",
                assessment.radius_trend,
                if assessment.paired { "matched control" } else { "initial slice" },
            );
            if let Some(time) = assessment.first_trapped_candidate_time {
                println!("Future-trapped surface candidate at t = {time:.6e} r₀/c · check refinement");
            }
            println!(
                "{:?} at conformal t = {:.6e} r₀/c · {} trusted frames",
                result.stop,
                result.stop_time,
                result.frames.len()
            );
            if let Some(frame) = result.frames.last() {
                let center = frame.points[frame.points.len() / 2];
                if let Some(minimum) = frame.minimum() {
                    println!("Minimum sampled areal radius {:.8e} r₀ at x = {:.6e} r₀", minimum.radius, minimum.x);
                }
                println!(
                    "r(x=0) = {:.8e} r₀ · θ± = {:.6e}, {:.6e} /r₀ · max |H| = {:.4e} · max |M| = {:.4e}",
                    center.radius,
                    center.theta_plus,
                    center.theta_minus,
                    frame.max_hamiltonian,
                    frame.max_momentum
                );
            }
            if let Some(path) = record {
                let actual = write_numbered(&path, |writer| {
                    serde_json::to_writer(writer, &result).map_err(io::Error::from)
                }).map_err(|e| format!("{}: {e}", path.display()))?;
                println!("Saved {}", actual.display());
            }
            if result.stop != evolution::Stop::Completed {
                return Err("Evolution ended before the requested interval. Inspect the stop reason and last accepted diagnostics.".into());
            }
            Ok(())
        }
        Some(Command::Run { config, csv }) => {
            let run = config.run()?;
            match csv.as_deref() {
                Some(path) if path.as_os_str() == "-" => {
                    eprintln!("{}", run.summary());
                    run.write_csv(BufWriter::new(io::stdout().lock()))
                        .map_err(|e| e.to_string())?;
                }
                Some(path) => {
                    let actual = write_numbered(path, |writer| run.write_csv(writer))
                        .map_err(|e| format!("{}: {e}", path.display()))?;
                    println!("{}", run.summary());
                    println!("Saved {}", actual.display());
                }
                None => println!("{}", run.summary()),
            }
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("thorne-lab: {error}");
            ExitCode::FAILURE
        }
    }
}
