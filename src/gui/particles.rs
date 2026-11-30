use eframe::egui::{self, Color32, Pos2, Stroke};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{self, Receiver},
    },
    thread,
    time::{Duration, Instant},
};
use thorne_lab::{
    C, Config,
    particles::{self, Experiment, Integration, Kind, Launch, State},
    timeline::Timeline,
};

struct Job {
    cancel: Arc<AtomicBool>,
    done: Arc<AtomicUsize>,
    count: usize,
    result: Receiver<Result<Experiment, String>>,
}

pub struct Workspace {
    drafts: Vec<Launch>,
    selected: usize,
    integration: Integration,
    hypothesis: String,
    experiment: Option<Experiment>,
    job: Option<Job>,
    load: Option<Receiver<Result<Experiment, String>>>,
    clock: Timeline,
    time: Instant,
    path: String,
    status: String,
    yaw: f32,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            drafts: vec![Launch::default()],
            selected: 0,
            integration: Integration::default(),
            hypothesis: "Which initial directions traverse this geometry?".into(),
            experiment: None,
            job: None,
            load: None,
            clock: Timeline::new(),
            time: Instant::now(),
            path: "particle-experiment.json".into(),
            status: String::new(),
            yaw: 0.3,
        }
    }
}

impl Workspace {
    pub fn deactivate(&mut self) {
        self.clock.playing = false;
    }

    fn run(&mut self, ui: &egui::Ui, config: Config) {
        let launches = self.drafts.clone();
        let count = launches.len();
        let cancel = Arc::new(AtomicBool::new(false));
        let done = Arc::new(AtomicUsize::new(0));
        let (worker_cancel, worker_done) = (cancel.clone(), done.clone());
        let hypothesis = self.hypothesis.clone();
        let integration = self.integration;
        let (send, result) = mpsc::channel();
        let ctx = ui.ctx().clone();
        self.status.clear();
        thread::spawn(move || {
            let solved = particles::simulate(
                config,
                &launches,
                integration,
                hypothesis,
                &worker_cancel,
                |n| {
                    worker_done.store(n, Ordering::Relaxed);
                    ctx.request_repaint();
                },
            );
            let _ = send.send(solved);
            ctx.request_repaint();
        });
        self.job = Some(Job {
            cancel,
            done,
            count,
            result,
        });
    }

    pub fn show(&mut self, ui: &mut egui::Ui, config: Config) {
        if let Some(job) = &self.job
            && let Ok(result) = job.result.try_recv()
        {
            match result {
                Ok(experiment) => {
                    self.experiment = Some(experiment);
                    self.clock = Timeline::new();
                }
                Err(error) => self.status = error,
            }
            self.job = None;
        }
        if let Some(load) = &self.load
            && let Ok(result) = load.try_recv()
        {
            match result {
                Ok(experiment) => {
                    self.drafts = experiment
                        .trajectories
                        .iter()
                        .map(|t| t.launch.clone())
                        .collect();
                    self.selected = 0;
                    self.integration = experiment.integration;
                    self.hypothesis = experiment.hypothesis.clone();
                    self.experiment = Some(experiment);
                    self.clock = Timeline::new();
                    self.status = "Recorded trajectories opened.".into();
                }
                Err(error) => self.status = error,
            }
            self.load = None;
        }
        ui.heading("Particle Laboratory");
        ui.label("Independent equatorial test bodies in a static metric. The geometry does not evolve or respond to the particles.");
        ui.horizontal_wrapped(|ui| {
            ui.label("Hypothesis");
            ui.text_edit_singleline(&mut self.hypothesis);
            if self.drafts.len() < 64 && ui.button("Add probe").clicked() {
                self.drafts.push(Launch {
                    id: format!("Probe {}", self.drafts.len() + 1),
                    ..self.drafts[self.selected].clone()
                });
                self.selected = self.drafts.len() - 1;
            }
            if self.drafts.len() > 1 && ui.button("Remove selected").clicked() {
                self.drafts.remove(self.selected);
                self.selected = self.selected.min(self.drafts.len() - 1);
            }
            if self.drafts.len() <= 56 && ui.button("Add 8-direction bundle").clicked() {
                let seed = self.drafts[self.selected].clone();
                for i in 0..8 {
                    self.drafts.push(Launch {
                        id: format!("Bundle probe {}", self.drafts.len() + 1),
                        heading_rad: (i as f64 - 3.5) * 0.2,
                        ..seed.clone()
                    });
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_label("Edit launch")
                .selected_text(&self.drafts[self.selected].id)
                .show_ui(ui, |ui| {
                    for (i, launch) in self.drafts.iter().enumerate() {
                        ui.selectable_value(&mut self.selected, i, &launch.id);
                    }
                });
            let launch = &mut self.drafts[self.selected];
            ui.text_edit_singleline(&mut launch.id);
            ui.selectable_value(&mut launch.kind, Kind::Massive, "Massive");
            ui.selectable_value(&mut launch.kind, Kind::Photon, "Photon");
            ui.color_edit_button_srgb(&mut launch.color_rgb);
        });
        ui.horizontal_wrapped(|ui| {
            let launch = &mut self.drafts[self.selected];
            edit(ui, "Position l/r₀", &mut launch.x);
            edit(ui, "Azimuth [rad]", &mut launch.azimuth_rad);
            edit(ui, "Heading [rad from +l]", &mut launch.heading_rad);
            edit(ui, "Launch t [s]", &mut launch.start_s);
            if launch.kind == Kind::Massive {
                edit(ui, "Mass [kg]", &mut launch.mass_kg);
                edit(ui, "Speed v/c", &mut launch.beta);
            } else {
                ui.label("Photon speed c; unit local launch energy.");
            }
        });
        ui.horizontal_wrapped(|ui| {
            edit(
                ui,
                "Duration [r₀/c]",
                &mut self.integration.duration_in_r_over_c,
            );
            edit(ui, "Local tolerance", &mut self.integration.tolerance);
            ui.add(
                egui::DragValue::new(&mut self.integration.output_intervals)
                    .range(2..=4096)
                    .prefix("Output intervals "),
            );
            if ui
                .add_enabled(self.job.is_none(), egui::Button::new("Run experiment"))
                .clicked()
            {
                self.run(ui, config);
            }
            if let Some(job) = &self.job {
                ui.label(format!(
                    "{} / {} finished",
                    job.done.load(Ordering::Relaxed),
                    job.count
                ));
                if ui.button("Cancel").clicked() {
                    job.cancel.store(true, Ordering::Relaxed);
                }
            }
        });
        ui.add(egui::Slider::new(&mut self.yaw, -1.4..=1.4).text("Rotate embedding"));
        ui.label("Click the placement mesh to select a sampled (l/r₀, azimuth) on its equatorial surface. The mesh uses z/r₀ = asinh(l/r₀).");
        if let Some((x, azimuth)) = mesh(ui, config.extent, self.yaw, &[], Some(&self.drafts), true)
        {
            let launch = &mut self.drafts[self.selected];
            launch.x = x;
            launch.azimuth_rad = azimuth;
        }
        if !self.status.is_empty() {
            ui.label(&self.status);
        }
        let mut repeat = None;
        ui.horizontal_wrapped(|ui| {
            ui.text_edit_singleline(&mut self.path);
            let idle = self.load.is_none() && self.job.is_none();
            if ui
                .add_enabled(idle, egui::Button::new("Open experiment JSON"))
                .clicked()
            {
                let path = PathBuf::from(self.path.trim());
                let ctx = ui.ctx().clone();
                let (send, receive) = mpsc::channel();
                thread::spawn(move || {
                    let _ = send.send(Experiment::open(&path));
                    ctx.request_repaint();
                });
                self.load = Some(receive);
            }
            if let Some(experiment) = &self.experiment {
                if ui.button("Record experiment JSON").clicked() {
                    self.status = match experiment.save_numbered(&PathBuf::from(self.path.trim())) {
                        Ok(path) => format!("Saved {}", path.display()),
                        Err(error) => error,
                    };
                }
                if ui
                    .add_enabled(idle, egui::Button::new("Repeat recorded inputs"))
                    .clicked()
                {
                    self.drafts = experiment
                        .trajectories
                        .iter()
                        .map(|tr| tr.launch.clone())
                        .collect();
                    self.selected = 0;
                    self.integration = experiment.integration;
                    self.hypothesis = experiment.hypothesis.clone();
                    repeat = Some(Config {
                        radius: experiment.radius_m,
                        extent: experiment.extent,
                        redshift: experiment.redshift,
                        ..config
                    });
                }
            }
        });
        if let Some(config) = repeat {
            self.run(ui, config);
        }
        let Some(experiment) = &self.experiment else {
            return;
        };
        ui.label(format!(
            "Recorded test experiment · r₀ {:.5e} m · extent ±{:.3} r₀ · a {:+.3} · {}",
            experiment.radius_m, experiment.extent, experiment.redshift, experiment.time_convention
        ));
        if experiment.radius_m != config.radius || experiment.extent != config.extent
            || experiment.redshift != config.redshift
        {
            ui.label("Playback uses recorded inputs. Run a new experiment to apply the Scenario.");
        }
        ui.label(&experiment.hypothesis);
        let start = experiment
            .trajectories
            .iter()
            .map(|t| t.states[0].t_s)
            .fold(f64::INFINITY, f64::min);
        let end = experiment
            .trajectories
            .iter()
            .map(|t| t.states.last().unwrap().t_s)
            .fold(f64::NEG_INFINITY, f64::max);
        let count = experiment.integration.output_intervals as u64 + 1;
        let now = Instant::now();
        self.clock
            .advance(now.duration_since(self.time).as_secs_f64(), count);
        self.time = now;
        let mut cursor = self.clock.selected;
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(if self.clock.playing { "Pause" } else { "Play" })
                .clicked()
            {
                self.clock.playing = !self.clock.playing;
                if self.clock.playing && cursor == count - 1 {
                    self.clock.seek(0, count);
                    cursor = 0;
                }
            }
            if ui.button("◀").clicked() {
                cursor = cursor.saturating_sub(1);
            }
            if ui.button("▶").clicked() {
                cursor = cursor.saturating_add(1).min(count - 1);
            }
            ui.add(egui::Slider::new(&mut cursor, 0..=count - 1).text("Timeline cursor"));
            ui.checkbox(&mut self.clock.loop_playback, "Loop");
        });
        if cursor != self.clock.selected {
            self.clock.playing = false;
            self.clock.seek(cursor, count);
        }
        if self.clock.playing {
            ui.ctx().request_repaint_after(Duration::from_millis(33));
        }
        let time = start + (end - start) * self.clock.selected as f64 / (count - 1) as f64;
        ui.label(format!("Coordinate cursor: {time:.9e} s. Trails and positions use samples at or before the cursor within each recorded run. Arrows show projected momentum direction only."));
        let trails: Vec<_> = experiment
            .trajectories
            .iter()
            .filter_map(|tr| {
                let count = tr.states.partition_point(|s| s.t_s <= time);
                (count > 0 && time <= tr.states.last()?.t_s)
                    .then_some((&tr.states[..count], tr.launch.color_rgb))
            })
            .collect();
        mesh(ui, experiment.extent, self.yaw, &trails, None, false);
        for trajectory in &experiment.trajectories {
            ui.collapsing(&trajectory.launch.id, |ui| {
                ui.label(format!("Normalized Killing E {:.8e} · angular momentum {:.8e} · max mass-shell residual {:.3e} · local error {:.3e}",
                    trajectory.killing_energy, trajectory.angular_momentum, trajectory.max_normalization_residual, trajectory.max_accepted_local_error));
                if let Some(state) = trajectory.states.iter().rev().find(|p| p.t_s <= time && time <= trajectory.states.last().unwrap().t_s) {
                    let model = Config { redshift: experiment.redshift, ..config };
                    ui.label(format!("Sample t {:.9e} s · l {:.6e} m · φ {:.6e} rad · Veff {:.6e}",
                        state.t_s, state.x * experiment.radius_m, state.azimuth_rad, particles::effective_potential(model, trajectory, state.x)));
                    ui.label(format!("Momentum components (normalized): radial {:.6e}, tangential {:.6e}", state.radial_momentum, state.tangential_momentum));
                    if trajectory.launch.kind == Kind::Massive {
                        ui.label(format!("Momentum [kg m/s]: radial {:.6e}, tangential {:.6e}",
                            state.radial_momentum * trajectory.launch.mass_kg * C, state.tangential_momentum * trajectory.launch.mass_kg * C));
                    }
                    ui.label(state.proper_s.map_or_else(|| "Null geodesic: no traveler proper clock.".into(), |tau| format!("Elapsed traveler proper time {tau:.8e} s")));
                }
                for event in &trajectory.events {
                    ui.label(format!("{:?} · t {:.9e} s · l/r₀ {:.6e}", event.kind, event.state.t_s, event.state.x));
                }
            });
        }
    }
}

fn edit(ui: &mut egui::Ui, label: &str, value: &mut f64) {
    ui.add(
        egui::DragValue::new(value)
            .prefix(format!("{label} "))
            .speed(0.01),
    );
}

fn mesh(
    ui: &mut egui::Ui,
    extent: f64,
    yaw: f32,
    trails: &[(&[State], [u8; 3])],
    launches: Option<&[Launch]>,
    picking: bool,
) -> Option<(f64, f64)> {
    let (response, painter) = ui.allocate_painter(
        egui::vec2(ui.available_width(), 220.0),
        if picking {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let center = response.rect.center();
    let scale = response.rect.height().min(response.rect.width()) * 0.39 / extent.hypot(1.0) as f32;
    let project = |x: f64, angle: f64| {
        let u = (x.hypot(1.0) * angle.cos()) as f32;
        let v = (x.hypot(1.0) * angle.sin()) as f32;
        let z = x.asinh() as f32;
        let (sin, cos) = yaw.sin_cos();
        Pos2::new(
            center.x + scale * (u * cos + z * sin),
            center.y + scale * (-z * cos + u * sin + v * 0.48),
        )
    };
    let click = response
        .interact_pointer_pos()
        .filter(|_| response.clicked());
    let mut closest = None;
    let mut distance = 12.0_f32;
    for i in -20..=20 {
        let x = extent * i as f64 / 20.0;
        let vertices = (0..=48)
            .map(|j| {
                let angle = std::f64::consts::TAU * j as f64 / 48.0;
                let vertex = project(x, angle);
                if let Some(pointer) = click
                    && pointer.distance(vertex) < distance
                {
                    distance = pointer.distance(vertex);
                    closest = Some((x, angle));
                }
                vertex
            })
            .collect();
        painter.add(egui::Shape::line(
            vertices,
            Stroke::new(
                1.0_f32,
                if i == 0 {
                    Color32::LIGHT_GRAY
                } else {
                    Color32::DARK_GRAY
                },
            ),
        ));
    }
    if let Some(launches) = launches {
        for launch in launches
            .iter()
            .filter(|l| (-extent..=extent).contains(&l.x) && l.azimuth_rad.is_finite())
        {
            let [r, g, b] = launch.color_rgb;
            painter.circle_filled(
                project(launch.x, launch.azimuth_rad),
                4.0,
                Color32::from_rgb(r, g, b),
            );
        }
    }
    for (states, [r, g, b]) in trails {
        let color = Color32::from_rgb(*r, *g, *b);
        painter.add(egui::Shape::line(
            states.iter().map(|p| project(p.x, p.azimuth_rad)).collect(),
            Stroke::new(2.0_f32, color),
        ));
        if let Some(p) = states.last() {
            let dot = project(p.x, p.azimuth_rad);
            painter.circle_filled(dot, 4.0, color);
            let norm = p.radial_momentum.hypot(p.tangential_momentum);
            if norm > 0.0 {
                let tip = project(
                    p.x + 0.1 * p.radial_momentum / norm,
                    p.azimuth_rad + 0.1 * p.tangential_momentum / (norm * p.x.hypot(1.0)),
                );
                painter.arrow(
                    dot,
                    (tip - dot).normalized() * 13.0,
                    Stroke::new(1.5_f32, color),
                );
            }
        }
    }
    closest
}
