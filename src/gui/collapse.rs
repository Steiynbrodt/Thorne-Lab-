use super::{BLUE, GOLD, GREEN, chart};
use eframe::egui;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{self, Receiver},
    },
    thread,
    time::{Duration, Instant},
};
use thorne_lab::{
    C, G, Run,
    collapse::{
        InitialData, Slice,
        evolution::{self, PositivePulse, ResultSet, Settings},
    },
    units::{DisplayMode, Quantity},
};

pub struct Workspace {
    inputs: InitialData,
    result: Option<Result<Slice, String>>,
    radius_m: f64,
    evolution: EvolutionView,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            inputs: InitialData {
                amplitude: 0.005,
                width: 2.0,
                extent: 5.0,
                intervals: 1024,
            },
            result: None,
            radius_m: 1.0,
            evolution: EvolutionView::default(),
        }
    }
}

impl Workspace {
    pub fn show(&mut self, ui: &mut egui::Ui, run: &Run, units: DisplayMode) {
        ui.heading("Collapse Laboratory · initial data");
        ui.label("Time-symmetric spherical Einstein–ghost-scalar slice. The Hamiltonian constraint determines the scalar gradient from a compact perturbation of the areal radius.");
        ui.label("The coupled conformal-gauge pilot covers short times. Published nonlinear collapse benchmarks remain pending.");
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::DragValue::new(&mut self.inputs.amplitude)
                    .speed(0.001)
                    .prefix("Amplitude "),
            );
            ui.add(
                egui::DragValue::new(&mut self.inputs.width)
                    .speed(0.05)
                    .prefix("Half-width [r₀] "),
            );
            ui.add(
                egui::DragValue::new(&mut self.inputs.extent)
                    .speed(0.2)
                    .prefix("Extent [r₀] "),
            );
            ui.add(
                egui::DragValue::new(&mut self.inputs.intervals)
                    .range(64..=8192)
                    .prefix("Intervals "),
            );
            if ui.button("Construct initial slice").clicked() {
                self.result = Some(self.inputs.solve());
                self.radius_m = run.config.radius;
            }
        });
        self.evolution
            .show(ui, self.inputs, run.config.radius, units);
        match &self.result {
            Some(Ok(slice)) => {
                let center = &slice.points[slice.points.len() / 2];
                ui.label(format!(
                    "Minimum areal radius {:.8e} m · momentum constraint identically zero",
                    self.radius_m * center.radius
                ));
                ui.label(format!(
                    "Hamiltonian check (dimensionless): max residual {:.4e} at h; {:.4e} at h/2",
                    slice.coarse_residual, slice.fine_residual
                ));
                let density = center.spatial_ricci * C.powi(4)
                    / (16.0 * std::f64::consts::PI * G * self.radius_m.powi(2));
                let (value, tip) = Quantity::EnergyDensity.present(density, units);
                ui.label(format!("Throat ghost energy density {value}"))
                    .on_hover_text(tip);
                ui.label("Both null expansions vanish at the time-symmetric minimum. Their opposite signs away from it exclude future-trapped spheres on this slice. Event-horizon status requires the developed spacetime.");
                let x = (
                    "Initial proper radial coordinate x [r₀]",
                    "Distance along the time-symmetric slice.",
                );
                chart(
                    ui,
                    x,
                    (
                        "Areal radius [r₀]",
                        "Radius determined by the area of each spherical section.",
                    ),
                    &[(
                        "Initial radius",
                        BLUE,
                        slice.points.iter().map(|p| (p.x, p.radius)).collect(),
                    )],
                );
                chart(
                    ui,
                    x,
                    (
                        "Normalized ghost scalar χ",
                        "Reconstructed from the Hamiltonian constraint with χ(0)=0.",
                    ),
                    &[(
                        "Initial scalar",
                        GREEN,
                        slice.points.iter().map(|p| (p.x, p.scalar)).collect(),
                    )],
                );
                chart(
                    ui,
                    x,
                    (
                        "Null expansions [1/r₀]",
                        "Null vectors n±s point toward opposite coordinate ends.",
                    ),
                    &[
                        (
                            "θ+",
                            BLUE,
                            slice
                                .points
                                .iter()
                                .map(|p| (p.x, p.expansion_plus))
                                .collect(),
                        ),
                        (
                            "θ−",
                            GOLD,
                            slice
                                .points
                                .iter()
                                .map(|p| (p.x, p.expansion_minus))
                                .collect(),
                        ),
                    ],
                );
            }
            Some(Err(error)) => {
                ui.colored_label(egui::Color32::LIGHT_RED, error);
            }
            None => {}
        }
    }
}

struct Job {
    receiver: Receiver<Result<ResultSet, String>>,
    cancelled: Arc<AtomicBool>,
    count: Arc<AtomicUsize>,
    radius_m: f64,
}

struct EvolutionView {
    settings: Settings,
    use_pulse: bool,
    pulse: PositivePulse,
    job: Option<Job>,
    data: Option<(ResultSet, f64)>,
    clock: thorne_lab::timeline::Timeline,
    wall: Instant,
    status: String,
}

impl Default for EvolutionView {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            use_pulse: false,
            pulse: PositivePulse {
                amplitude: 0.04,
                center: -1.5,
                width: 0.9,
            },
            job: None,
            data: None,
            clock: thorne_lab::timeline::Timeline::new(),
            wall: Instant::now(),
            status: String::new(),
        }
    }
}

impl Workspace {
    pub fn pause(&mut self) {
        self.evolution.clock.playing = false;
    }
}

impl EvolutionView {
    fn show(&mut self, ui: &mut egui::Ui, data: InitialData, radius_m: f64, units: DisplayMode) {
        ui.separator();
        ui.heading("Coupled short-time evolution");
        if let Some(job) = &self.job
            && let Ok(result) = job.receiver.try_recv()
        {
            match result {
                Ok(result) => {
                    self.data = Some((result, job.radius_m));
                    self.clock = thorne_lab::timeline::Timeline::new();
                }
                Err(error) => self.status = error,
            }
            self.job = None;
        }
        ui.checkbox(
            &mut self.use_pulse,
            "Add a positive-energy ordinary scalar pulse",
        );
        if self.use_pulse {
            ui.label("Time-symmetric pulse: positive gradient energy, with inward and outward components. The initial metric is reconstructed with the pulse included.");
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::DragValue::new(&mut self.pulse.amplitude)
                        .speed(0.001)
                        .prefix("Pulse amplitude "),
                );
                ui.add(
                    egui::DragValue::new(&mut self.pulse.center)
                        .speed(0.05)
                        .prefix("Pulse center x [r₀] "),
                );
                ui.add(
                    egui::DragValue::new(&mut self.pulse.width)
                        .speed(0.05)
                        .prefix("Pulse half-width [r₀] "),
                );
            });
        }
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::DragValue::new(&mut self.settings.duration)
                    .speed(0.01)
                    .prefix("Duration [r₀/c] "),
            );
            ui.add(
                egui::DragValue::new(&mut self.settings.constraint_limit)
                    .speed(0.0001)
                    .prefix("Constraint limit "),
            );
            if ui
                .add_enabled(
                    self.job.is_none(),
                    egui::Button::new("Evolve coupled fields"),
                )
                .clicked()
            {
                let settings = self.settings;
                let pulse = self.use_pulse.then_some(self.pulse);
                let (sender, receiver) = mpsc::channel();
                let cancelled = Arc::new(AtomicBool::new(false));
                let count = Arc::new(AtomicUsize::new(0));
                let (worker_cancel, worker_count) = (cancelled.clone(), count.clone());
                let ctx = ui.ctx().clone();
                thread::spawn(move || {
                    let result =
                        evolution::solve_with_pulse(data, settings, pulse, &worker_cancel, |n| {
                            worker_count.store(n, Ordering::Relaxed);
                            ctx.request_repaint();
                        });
                    let _ = sender.send(result);
                    ctx.request_repaint();
                });
                self.status.clear();
                self.job = Some(Job {
                    receiver,
                    cancelled,
                    count,
                    radius_m,
                });
            }
            if let Some(job) = &self.job {
                ui.label(format!(
                    "{} / 65 output slices",
                    job.count.load(Ordering::Relaxed)
                ));
                if ui.button("Cancel").clicked() {
                    job.cancelled.store(true, Ordering::Relaxed);
                }
            }
        });
        if !self.status.is_empty() {
            ui.colored_label(egui::Color32::LIGHT_RED, &self.status);
        }
        let Some((result, radius_m)) = &self.data else {
            return;
        };
        let radius_m = *radius_m;
        ui.label(format!("Status {:?} at conformal t = {:.6e} r₀/c. Displayed region excludes the boundary's continuum causal influence.", result.stop, result.stop_time));
        if result.frames.is_empty() {
            ui.label("No frames passed the requested constraint limit.");
            return;
        }
        let now = Instant::now();
        let count = result.frames.len() as u64;
        self.clock
            .advance(now.duration_since(self.wall).as_secs_f64(), count);
        self.wall = now;
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    count > 1,
                    egui::Button::new(if self.clock.playing { "Pause" } else { "Play" }),
                )
                .clicked()
            {
                self.clock.playing = !self.clock.playing;
                if self.clock.playing && self.clock.selected == count - 1 {
                    self.clock.seek(0, count);
                }
            }
            let mut index = self.clock.selected;
            if ui
                .add(egui::Slider::new(&mut index, 0..=count - 1).text("Calculated slice"))
                .changed()
            {
                self.clock.seek(index, count);
                self.clock.playing = false;
            }
        });
        if self.clock.playing {
            ui.ctx().request_repaint_after(Duration::from_millis(33));
        }
        let frame = &result.frames[self.clock.selected as usize];
        let center = frame.points[frame.points.len() / 2];
        let minimum = frame
            .points
            .iter()
            .min_by(|a, b| a.radius.total_cmp(&b.radius))
            .unwrap();
        let trapped = frame
            .points
            .iter()
            .filter(|p| p.theta_plus < 0.0 && p.theta_minus < 0.0)
            .count();
        ui.label(format!("Conformal coordinate time {:.8e} s · minimum sampled areal radius {:.6e} m at x={:.3e} · r₀ dx={:.3e} m", frame.time * radius_m / C, minimum.radius * radius_m, minimum.x, result.dx * radius_m));
        ui.label(format!("Local θ+ = {:.4e}, θ− = {:.4e} [1/r₀] at x=0 · {trapped} grid samples have raw negative signs for both expansions", center.theta_plus, center.theta_minus));
        ui.label("A negative pair identifies a candidate future-trapped sphere on this slice. A static control can also exhibit small negative signs at finite resolution. Compare against a control and refine before interpreting the signal. Event-horizon status is unresolved.");
        let marginal = frame.marginal_future_radii(1e-5);
        for (x, radius) in marginal.iter().take(8) {
            ui.label(format!("Bracketed marginal future sphere at x={x:+.5e}, r={:.5e} m. Inspect resolution dependence.", radius * radius_m));
        }
        let (val, help) = Quantity::EnergyDensity.present(
            center.rho_scaled * C.powi(4) / (8.0 * std::f64::consts::PI * G * radius_m.powi(2)),
            units,
        );
        ui.label(format!("Normal-observer energy density at x=0 · {val}"))
            .on_hover_text(help);
        let x = (
            "Conformal coordinate x [r₀]",
            "A radial coordinate on the chosen slice. Proper distance is obtained by integrating the metric factor.",
        );
        chart(
            ui,
            x,
            (
                "Areal radius [m]",
                "Cross section in conformal coordinates, valid independently of Euclidean embeddability.",
            ),
            &[(
                "Areal radius",
                BLUE,
                frame
                    .points
                    .iter()
                    .map(|p| (p.x, p.radius * radius_m))
                    .collect(),
            )],
        );
        chart(
            ui,
            x,
            (
                "Null expansions [1/r₀]",
                "The null directions are normalized as n±s.",
            ),
            &[
                (
                    "θ+",
                    BLUE,
                    frame.points.iter().map(|p| (p.x, p.theta_plus)).collect(),
                ),
                (
                    "θ−",
                    GOLD,
                    frame.points.iter().map(|p| (p.x, p.theta_minus)).collect(),
                ),
            ],
        );
        chart(
            ui,
            x,
            (
                "Ghost scalar χ",
                "Dimensionless field in the normalization of the evolution equations.",
            ),
            &[(
                "Ghost scalar",
                GREEN,
                frame.points.iter().map(|p| (p.x, p.scalar)).collect(),
            )],
        );
        if let Some(pulse) = result.positive_pulse {
            ui.label(format!("Ordinary pulse included · amplitude {:.4e} · center {:.3} r₀ · half-width {:.3} r₀", pulse.amplitude, pulse.center, pulse.width));
            chart(
                ui,
                x,
                (
                    "Ordinary scalar ψ",
                    "Massless ordinary scalar with positive kinetic energy.",
                ),
                &[(
                    "Positive-energy scalar",
                    GOLD,
                    frame
                        .points
                        .iter()
                        .map(|p| (p.x, p.ordinary_scalar))
                        .collect(),
                )],
            );
            let density_unit = C.powi(4) / (8.0 * std::f64::consts::PI * G * radius_m.powi(2));
            let (density, tooltip) = Quantity::EnergyDensity.present(
                frame
                    .points
                    .iter()
                    .map(|p| p.positive_rho_scaled)
                    .fold(0.0, f64::max)
                    * density_unit,
                units,
            );
            ui.label(format!("Peak positive scalar energy density {density}"))
                .on_hover_text(tooltip);
            let energy_scale = C.powi(4) * radius_m / (2.0 * G);
            let (energy, tooltip) =
                Quantity::Energy.present(frame.positive_energy_integral() * energy_scale, units);
            ui.label(format!(
                "Positive scalar energy integrated over the displayed spatial slice · {energy}"
            ))
            .on_hover_text(tooltip);
        }
        let t = (
            "Conformal time [s]",
            "Elapsed coordinate time of the conformal gauge, rescaled by r₀/c.",
        );
        super::chart_marked(
            ui,
            t,
            (
                "Minimum areal radius [m]",
                "Minimum over the causally buffered set of spatial grid points.",
            ),
            &[(
                "Minimum radius",
                GREEN,
                result
                    .frames
                    .iter()
                    .map(|f| {
                        (
                            f.time * radius_m / C,
                            f.points
                                .iter()
                                .map(|p| p.radius)
                                .fold(f64::INFINITY, f64::min)
                                * radius_m,
                        )
                    })
                    .collect(),
            )],
            Some(frame.time * radius_m / C),
        );
        super::chart_marked(
            ui,
            (
                "Conformal time [s]",
                "Coordinate time in the zero-shift conformal gauge.",
            ),
            (
                "Constraint maxima",
                "Dimensionless max norms over the displayed region. These diagnostics are evaluated at output times.",
            ),
            &[
                (
                    "Hamiltonian",
                    BLUE,
                    result
                        .frames
                        .iter()
                        .map(|f| (f.time * radius_m / C, f.max_hamiltonian))
                        .collect(),
                ),
                (
                    "Momentum",
                    GOLD,
                    result
                        .frames
                        .iter()
                        .map(|f| (f.time * radius_m / C, f.max_momentum))
                        .collect(),
                ),
            ],
            Some(frame.time * radius_m / C),
        );
        ui.separator();
    }
}
