use super::viewport::{Canvas, Scene};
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
        InitialData, InitialProfile, Slice, comparison,
        evolution::{
            self, BoundaryTreatment, Numerics, PositivePulse, PulseMode, ResultSet, Settings,
            SpatialOrder,
        },
        null_signal,
    },
    units::{DisplayMode, Quantity},
};

pub struct Workspace {
    inputs: InitialData,
    result: Option<Result<Slice, String>>,
    radius_m: f64,
    profile: InitialProfile,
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
            profile: InitialProfile::Compact,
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
                    .range(64..=16384)
                    .prefix("Intervals "),
            );
            ui.selectable_value(&mut self.profile, InitialProfile::Compact, "Compact");
            ui.selectable_value(
                &mut self.profile,
                InitialProfile::GaussianLogRadius,
                "Gaussian log radius",
            );
            if ui.button("Construct initial slice").clicked() {
                self.result = Some(self.inputs.solve_profile(self.profile));
                self.radius_m = run.config.radius;
            }
        });
        self.evolution
            .show(ui, self.inputs, self.profile, run.config.radius, units);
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

struct ComparedRun {
    result: ResultSet,
    control: Option<ResultSet>,
    assessment: evolution::Assessment,
    refinement: Option<Result<Vec<comparison::Row>, String>>,
}

struct Job {
    receiver: Receiver<Result<ComparedRun, String>>,
    cancelled: Arc<AtomicBool>,
    count: Arc<AtomicUsize>,
    radius_m: f64,
}

struct EvolutionView {
    settings: Settings,
    use_pulse: bool,
    pulse: PositivePulse,
    pulse_mode: PulseMode,
    spatial_order: SpatialOrder,
    output_intervals: usize,
    boundary: BoundaryTreatment,
    refinement: bool,
    emitter: f64,
    receiver: f64,
    launch_time: f64,
    signal: Option<Result<null_signal::Trace, String>>,
    job: Option<Job>,
    data: Option<(ComparedRun, f64)>,
    canvas: Canvas,
    viewport_control: bool,
    clock: thorne_lab::timeline::Timeline,
    wall: Instant,
    status: String,
}

impl Default for EvolutionView {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            use_pulse: false,
            pulse_mode: PulseMode::Gradient,
            spatial_order: SpatialOrder::Second,
            output_intervals: 64,
            boundary: BoundaryTreatment::Fixed,
            refinement: false,
            emitter: -1.0,
            receiver: 1.0,
            launch_time: 0.0,
            signal: None,
            pulse: PositivePulse {
                amplitude: 0.04,
                center: -1.5,
                width: 0.9,
            },
            job: None,
            data: None,
            canvas: Canvas::default(),
            viewport_control: false,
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

    pub fn viewport(&mut self, ui: &mut egui::Ui, run: &Run, units: DisplayMode) {
        if self.evolution.job.is_some()
            || self
                .evolution
                .data
                .as_ref()
                .is_none_or(|(run, _)| run.result.frames.is_empty())
        {
            egui::ScrollArea::vertical().show(ui, |ui| self.show(ui, run, units));
            return;
        }
        let evolution = &mut self.evolution;
        let (compared, radius) = evolution.data.as_ref().unwrap();
        signal_controls(
            ui,
            &compared.result,
            &mut evolution.emitter,
            &mut evolution.receiver,
            &mut evolution.launch_time,
            &mut evolution.signal,
        );
        let control = compared.control.as_ref().filter(|control| {
            compared.assessment.paired && control.frames.len() >= compared.result.frames.len()
        });
        if control.is_some() {
            ui.checkbox(
                &mut evolution.viewport_control,
                "Show matched no-pulse control",
            );
        }
        let frames = if evolution.viewport_control {
            control.map_or(&compared.result.frames, |control| &control.frames)
        } else {
            &compared.result.frames
        };
        let initial = &frames[0];
        show_playback(
            ui,
            &mut evolution.clock,
            &mut evolution.wall,
            compared.result.frames.len() as u64,
        );
        let frame = &frames[evolution.clock.selected as usize];
        evolution.canvas.show(
            ui,
            Scene::Collapse {
                frame,
                initial,
                radius_m: *radius,
                ray_x: if evolution.viewport_control {
                    None
                } else {
                    evolution
                        .signal
                        .as_ref()
                        .and_then(|trace| trace.as_ref().ok())
                        .and_then(|trace| signal_position(trace, frame.time))
                },
            },
        );
    }
}

impl EvolutionView {
    fn show(
        &mut self,
        ui: &mut egui::Ui,
        data: InitialData,
        profile: InitialProfile,
        radius_m: f64,
        units: DisplayMode,
    ) {
        ui.separator();
        ui.heading("Coupled short-time evolution");
        if let Some(job) = &self.job
            && let Ok(result) = job.receiver.try_recv()
        {
            match result {
                Ok(result) => {
                    self.data = Some((result, job.radius_m));
                    self.clock = thorne_lab::timeline::Timeline::new();
                    self.signal = None;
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
            ui.horizontal(|ui| {
                for mode in [PulseMode::Gradient, PulseMode::Kinetic, PulseMode::Incoming] {
                    ui.selectable_value(&mut self.pulse_mode, mode, mode.label());
                }
            });
            ui.label(match self.pulse_mode {
                PulseMode::Gradient => {
                    "Compact field displacement with zero initial field velocity."
                }
                PulseMode::Kinetic => {
                    "Compact field velocity with zero initial field displacement."
                }
                PulseMode::Incoming => {
                    "Starts on one side with its inward characteristic excited. Curvature can scatter it."
                }
            });
            ui.label("The initial metric is reconstructed with the disturbance included.");
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::DragValue::new(&mut self.pulse.amplitude)
                        .speed(0.001)
                        .max_decimals(10)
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
            ui.selectable_value(
                &mut self.spatial_order,
                SpatialOrder::Second,
                "Second-order grid",
            );
            ui.selectable_value(
                &mut self.spatial_order,
                SpatialOrder::Fourth,
                "Fourth-order grid",
            );
            ui.add(
                egui::DragValue::new(&mut self.output_intervals)
                    .range(2..=512)
                    .prefix("Output intervals "),
            );
            ui.selectable_value(
                &mut self.boundary,
                BoundaryTreatment::Fixed,
                "Fixed boundary",
            );
            ui.selectable_value(
                &mut self.boundary,
                BoundaryTreatment::Outgoing,
                "Approximate outgoing boundary",
            );
            ui.checkbox(&mut self.refinement, "Compare three grid resolutions");
            if ui
                .add_enabled(
                    self.job.is_none(),
                    egui::Button::new("Evolve coupled fields"),
                )
                .clicked()
            {
                let settings = self.settings;
                let refinement = self.refinement;
                let pulse = self.use_pulse.then_some((self.pulse, self.pulse_mode));
                let numerics = Numerics {
                    spatial_order: self.spatial_order,
                    initial_profile: profile,
                    output_intervals: self.output_intervals,
                    boundary: self.boundary,
                };
                let (sender, receiver) = mpsc::channel();
                let cancelled = Arc::new(AtomicBool::new(false));
                let count = Arc::new(AtomicUsize::new(0));
                let (worker_cancel, worker_count) = (cancelled.clone(), count.clone());
                let ctx = ui.ctx().clone();
                thread::spawn(move || {
                    let result = evolution::solve_configured(
                        data,
                        settings,
                        pulse,
                        numerics,
                        &worker_cancel,
                        |n| {
                            worker_count.store(n, Ordering::Relaxed);
                            ctx.request_repaint();
                        },
                    )
                    .and_then(|result| {
                        let control = (pulse.is_some()
                            && result.stop != evolution::Stop::Cancelled)
                            .then(|| {
                                evolution::solve_configured(
                                    data,
                                    settings,
                                    None,
                                    numerics,
                                    &worker_cancel,
                                    |n| {
                                        worker_count.store(
                                            numerics.output_intervals + 1 + n,
                                            Ordering::Relaxed,
                                        );
                                        ctx.request_repaint();
                                    },
                                )
                            })
                            .transpose()?;
                        let assessment = result.assess(control.as_ref());
                        let refinement = (refinement && !worker_cancel.load(Ordering::Relaxed)).then(|| {
                            if !data.intervals.is_multiple_of(8) {
                                return Err("Grid refinement requires the finest interval count to be divisible by 8.".into());
                            }
                            let (coarse, medium) = (
                                evolution::solve_configured(
                                    InitialData { intervals: data.intervals / 4, ..data },
                                    settings, pulse, numerics, &worker_cancel, |_| {},
                                )?,
                                evolution::solve_configured(
                                    InitialData { intervals: data.intervals / 2, ..data },
                                    settings, pulse, numerics, &worker_cancel, |_| {},
                                )?,
                            );
                            let half_width = [&coarse, &medium, &result].into_iter()
                                .filter_map(|run| run.frames.first().and_then(|frame| frame.points.last()))
                                .fold(3.0_f64, |width, point| width.min(point.x * 0.9));
                            comparison::compare([&coarse, &medium, &result], half_width)
                        });
                        Ok(ComparedRun { result, control, assessment, refinement })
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
                    "{} output slices including matched control",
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
        let Some((compared, radius_m)) = &self.data else {
            return;
        };
        let radius_m = *radius_m;
        let result = &compared.result;
        let assessment = &compared.assessment;
        ui.label(format!(
            "Radius trend {:?} · reference {}",
            assessment.radius_trend,
            if assessment.paired {
                "matched control"
            } else {
                "initial slice"
            },
        ));
        if let Some(time) = assessment.first_trapped_candidate_time {
            ui.label(format!(
                "Future-trapped surface candidate at t = {time:.6e} r₀/c · check refinement"
            ));
        }
        ui.label(format!("Status {:?} at conformal t = {:.6e} r₀/c. Displayed region excludes the boundary's continuum causal influence.", result.stop, result.stop_time));
        if result.frames.is_empty() {
            ui.label("No frames passed the requested constraint limit.");
            return;
        }
        signal_controls(
            ui,
            result,
            &mut self.emitter,
            &mut self.receiver,
            &mut self.launch_time,
            &mut self.signal,
        );
        show_playback(
            ui,
            &mut self.clock,
            &mut self.wall,
            result.frames.len() as u64,
        );
        let frame = &result.frames[self.clock.selected as usize];
        let center = frame.points[frame.points.len() / 2];
        let minimum = frame.minimum().unwrap();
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
            let mode = result.pulse_mode.unwrap_or_default();
            ui.label(format!(
                "{} scalar disturbance · amplitude {:.4e} · center {:.3} r₀ · half-width {:.3} r₀",
                mode.label(),
                pulse.amplitude,
                pulse.center,
                pulse.width
            ));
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
        let mut radius_series = vec![(
            "Minimum radius",
            GREEN,
            minimum_radius_series(result, radius_m),
        )];
        if let Some(control) = &compared.control {
            radius_series.push((
                "Matched control",
                BLUE,
                minimum_radius_series(control, radius_m),
            ));
        }
        super::chart_marked(
            ui,
            t,
            (
                "Minimum areal radius [m]",
                "Minimum over the causally buffered spatial grid.",
            ),
            &radius_series,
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
        if let Some(refinement) = &compared.refinement {
            show_refinement(ui, refinement, radius_m);
        }
        ui.separator();
    }
}

fn show_playback(
    ui: &mut egui::Ui,
    clock: &mut thorne_lab::timeline::Timeline,
    wall: &mut Instant,
    count: u64,
) {
    let now = Instant::now();
    clock.advance(now.duration_since(*wall).as_secs_f64(), count);
    *wall = now;
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(
                count > 1,
                egui::Button::new(if clock.playing { "Pause" } else { "Play" }),
            )
            .clicked()
        {
            clock.playing = !clock.playing;
            if clock.playing && clock.selected == count - 1 {
                clock.seek(0, count);
            }
        }
        let mut index = clock.selected;
        if ui
            .add(egui::Slider::new(&mut index, 0..=count - 1).text("Calculated slice"))
            .changed()
        {
            clock.seek(index, count);
            clock.playing = false;
        }
    });
    if clock.playing {
        ui.ctx().request_repaint_after(Duration::from_millis(33));
    }
}

fn minimum_radius_series(result: &ResultSet, radius_m: f64) -> Vec<(f64, f64)> {
    result
        .frames
        .iter()
        .filter_map(|frame| {
            frame
                .minimum()
                .map(|point| (frame.time * radius_m / C, point.radius * radius_m))
        })
        .collect()
}

fn signal_controls(
    ui: &mut egui::Ui,
    run: &ResultSet,
    emitter: &mut f64,
    receiver: &mut f64,
    launch: &mut f64,
    signal: &mut Option<Result<null_signal::Trace, String>>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.add(
            egui::DragValue::new(emitter)
                .speed(0.05)
                .prefix("Emitter x [r₀] "),
        );
        ui.add(
            egui::DragValue::new(receiver)
                .speed(0.05)
                .prefix("Receiver x [r₀] "),
        );
        ui.add(
            egui::DragValue::new(launch)
                .speed(0.01)
                .prefix("Launch [r₀/c] "),
        );
        if ui.button("Trace radial light").clicked() {
            *signal = Some(null_signal::trace(run, *emitter, *receiver, *launch));
        }
    });
    match signal {
        Some(Ok(trace)) => {
            if let Some(last) = trace.samples.last() {
                ui.label(format!(
                    "{:?} · last sampled x={:.4} r₀ at t={:.4} r₀/c · local frequency ratio {:.6}",
                    trace.reception, last.x, last.time, last.frequency_ratio
                ));
            }
        }
        Some(Err(error)) => {
            ui.label(error.as_str());
        }
        None => {}
    }
}

fn signal_position(trace: &null_signal::Trace, time: f64) -> Option<f64> {
    let first = trace.samples.first()?;
    let last = trace.samples.last()?;
    (first.time..=last.time)
        .contains(&time)
        .then(|| first.x + (last.x - first.x).signum() * (time - first.time))
}

fn show_refinement(
    ui: &mut egui::Ui,
    result: &Result<Vec<comparison::Row>, String>,
    radius_m: f64,
) {
    ui.collapsing("Three-resolution convergence", |ui| {
        let rows = match result {
            Ok(rows) => rows,
            Err(error) => {
                ui.label(error);
                return;
            }
        };
        let Some(last) = rows.last() else { return };
        ui.label(format!(
            "Last common time {:.6e} s · radius L∞ differences {:.3e} and {:.3e} r₀",
            last.time * radius_m / C,
            last.radius_difference[0],
            last.radius_difference[1]
        ));
        if let Some(order) = last.radius_order {
            ui.label(format!(
                "Observed radius profile convergence order {order:.3}"
            ));
        }
        let t = (
            "Conformal time [s]",
            "All curves use common accepted output times.",
        );
        for (label, measure) in [
            (
                "Hamiltonian residual",
                (|row: &comparison::Row| row.hamiltonian) as fn(&comparison::Row) -> [f64; 3],
            ),
            ("Momentum residual", |row: &comparison::Row| row.momentum),
            ("Minimum areal radius [m]", |row: &comparison::Row| {
                row.minimum_radius
            }),
        ] {
            let scale = if label.starts_with("Minimum") {
                radius_m
            } else {
                1.0
            };
            let series = [("Coarse", BLUE), ("Medium", GOLD), ("Fine", GREEN)]
                .into_iter()
                .enumerate()
                .map(|(i, (name, color))| {
                    (
                        name,
                        color,
                        rows.iter()
                            .map(|row| (row.time * radius_m / C, measure(row)[i] * scale))
                            .collect(),
                    )
                })
                .collect::<Vec<_>>();
            chart(
                ui,
                t,
                (label, "Evaluated in the common interior window."),
                &series,
            );
        }
    });
}
