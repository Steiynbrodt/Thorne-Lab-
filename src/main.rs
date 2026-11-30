mod gui;

use clap::{Parser, Subcommand};
use std::{
    fs::File,
    io::{self, BufWriter},
    path::PathBuf,
    process::ExitCode,
};
use thorne_lab::{
    Config, replay,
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
                replay::save(&path, &metadata, &frames)
                    .map_err(|e| format!("{}: {e}", path.display()))?;
            }
            if let Some(path) = csv {
                let file =
                    File::create_new(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                research::write_evolution_csv(&epochs, BufWriter::new(file))
                    .map_err(|e| e.to_string())?;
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
                let file =
                    File::create_new(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                replay::write_csv(&mut source, BufWriter::new(file)).map_err(|e| e.to_string())?;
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
                    let file =
                        File::create_new(path).map_err(|e| format!("{}: {e}", path.display()))?;
                    run.write_csv(BufWriter::new(file))
                        .map_err(|e| format!("{}: {e}", path.display()))?;
                    println!("{}", run.summary());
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
