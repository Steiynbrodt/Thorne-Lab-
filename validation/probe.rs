use serde_json::{Value, json};
use std::{fs::File, io::BufWriter, path::Path, sync::atomic::AtomicBool};
use thorne_lab::{
    C, Config, G,
    causal::Legs,
    collapse::{
        InitialData,
        evolution::{self, PositivePulse, PulseMode, Settings},
    },
    particles::{self, Integration, Kind, Launch},
    quantum_budget::{Budget, MagneticBudget},
    research::{Evolution, stability_eigenvalue},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = std::env::args_os()
        .nth(1)
        .ok_or("missing output directory")?;
    let directory = Path::new(&directory);
    std::fs::create_dir_all(directory)?;
    let extended = std::env::args_os().any(|arg| arg == "--extended");
    let config = Config {
        radius: 1000.0,
        beta: 0.8,
        ..Config::default()
    };
    let static_rows: Vec<_> = [-0.25, 0.0, 0.25].into_iter().flat_map(|redshift| {
        [64, 128, 256].into_iter().map(move |steps| {
            let run = Config { redshift, steps, ..config }.run().unwrap();
            let samples: Vec<_> = [0.0, 2.5, 5.0].into_iter().map(|x| {
                let p = run.points.iter().min_by(|a, b| {
                    (a.l/config.radius-x).abs().total_cmp(&(b.l/config.radius-x).abs())
                }).unwrap();
                let traveler = p.traveler.unwrap();
                json!([x,p.r,p.z,p.lapse,p.rho,p.pr,p.pt,p.ricci,p.spatial_ricci,p.kretschmann,
                       traveler.radial_tide,traveler.lateral_tide])
            }).collect();
            let p = run.points.last().unwrap();
            let legs = Legs::new(&run, C).unwrap();
            json!({"a":redshift,"steps":steps,"samples":samples,
                "light_s":p.light_time,"massive_s":p.traveler.unwrap().time,
                "proper_s":p.traveler.unwrap().proper_time,"anec":run.anec_segment,
                "loop_threshold":legs.threshold(),"positive_offset_margin":legs.route(0.0,1.1).margin,
                "negative_offset_margin":legs.route(0.0,-1.1).margin})
        })
    }).collect();
    let run = config.run()?;
    let epochs = Evolution {
        hubble: 0.01,
        duration: 100.0,
    }
    .solve(&run)?;
    let expansion: Vec<_> = epochs
        .iter()
        .step_by(32)
        .map(|p| {
            json!([
                p.time,
                p.scale,
                p.radius,
                p.hubble,
                p.ghost_density,
                p.dust_density
            ])
        })
        .collect();
    let stability: Vec<_> = [
        (8.0, 128),
        (8.0, 256),
        (8.0, 512),
        (8.0, 1024),
        (16.0, 2048),
        (32.0, 4096),
    ]
    .into_iter()
    .map(|(extent, intervals)| {
        json!([
            extent,
            intervals,
            stability_eigenvalue(extent, intervals).unwrap()
        ])
    })
    .collect();
    let mut rays = Vec::new();
    for extent in [5.0, 10.0, 20.0] {
        for tolerance in [1e-6, 1e-8, 1e-10, 1e-12] {
            let launches: Vec<_> = [0.75_f64, 1.5]
                .into_iter()
                .map(|impact| Launch {
                    id: impact.to_string(),
                    kind: Kind::Photon,
                    x: -extent,
                    heading_rad: (impact / extent.hypot(1.0)).asin(),
                    ..Launch::default()
                })
                .collect();
            let experiment = particles::simulate(
                Config { extent, ..config },
                &launches,
                Integration {
                    tolerance,
                    duration_in_r_over_c: 80.0,
                    output_intervals: 128,
                },
                "Independent null lens equation".into(),
                &AtomicBool::new(false),
                |_| {},
            )?;
            for trajectory in experiment.trajectories {
                rays.push(json!({"extent":extent,"tolerance":tolerance,
                    "impact":trajectory.launch.id.parse::<f64>()?,
                    "events":trajectory.events,"shell_residual":trajectory.max_normalization_residual}));
            }
        }
    }
    let casimir = Budget::calculate(1064e-9, 100e-9, Some(1.0))?;
    let magnetic = MagneticBudget::calculate(1064e-9, 0.3, 1064e-9)?;
    let budget = json!({
        "casimir":[casimir.support_energy_j,casimir.throat_nec_j_m3,casimir.casimir_nec_j_m3,casimir.matching_gap_m],
        "magnetic":[magnetic.flux_quanta,magnetic.binding_energy_j,magnetic.crossing_time_s,magnetic.pair_rest_energy_j,magnetic.photon_energy_j]
    });
    let count = 2048;
    let mut cases = Vec::new();
    for intervals in [count / 8, count / 4, count / 2, count] {
        cases.push(("static", 8.0, intervals, 0.0, 0.8, 0.25, None));
    }
    cases.push(("boundary", 12.0, count * 3 / 2, 0.0, 0.8, 0.25, None));
    for courant in [0.25, 0.125, 0.0625] {
        cases.push(("temporal", 8.0, 512, 0.005, 0.5, courant, None));
    }
    for intervals in [256, 512, 1024] {
        for mode in [PulseMode::Gradient, PulseMode::Kinetic] {
            cases.push((
                "pulse",
                8.0,
                intervals,
                0.0,
                0.8,
                0.25,
                Some((
                    PositivePulse {
                        amplitude: 0.04,
                        center: -1.5,
                        width: 0.9,
                    },
                    mode,
                )),
            ));
        }
    }
    if extended {
        cases.push(("constraint_stop", 8.0, 512, 0.005, 0.8, 0.25, None));
        cases.push(("constraint_late", 8.0, 512, 0.0, 0.8, 0.25, None));
        for amplitude in [-0.005, 0.005] {
            cases.push(("signed_compact", 10.0, 1024, amplitude, 4.0, 0.25, None));
        }
    }
    let mut files: Vec<Value> = Vec::new();
    let cancel = AtomicBool::new(false);
    for (index, (family, extent, intervals, amplitude, duration, courant, pulse)) in
        cases.into_iter().enumerate()
    {
        let data = InitialData {
            amplitude,
            width: 2.0,
            extent,
            intervals,
        };
        let settings = Settings {
            duration,
            constraint_limit: match family {
                "constraint_stop" => 1e-8,
                "constraint_late" => 2.5e-4,
                _ => 0.004,
            },
        };
        let result =
            evolution::solve_with_courant(data, settings, pulse, courant, &cancel, |_| {})?;
        let name = format!("collapse-{index}.json");
        serde_json::to_writer(
            BufWriter::new(File::create(directory.join(&name))?),
            &result,
        )?;
        files.push(json!({"file":name,"family":family,"radius_assessment":format!("{:?}", result.assess(None).radius_trend)}));
    }
    serde_json::to_writer_pretty(
        BufWriter::new(File::create(directory.join("probe.json"))?),
        &json!({
            "C":C, "G":G,"radius":config.radius,"beta":config.beta,"tidal_length":config.length,"static":static_rows,
            "stability":stability,"expansion":expansion,"particles":rays,"budget":budget,"collapse_files":files
        }),
    )?;
    Ok(())
}
