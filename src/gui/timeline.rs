use super::viewport::{Canvas, Scene};
use super::{BLUE, GOLD};
use eframe::egui::{self, Color32, Pos2, Stroke};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant},
};
use thorne_lab::{
    Run,
    replay::{self, Metadata, Recording, Snapshot},
    research::Evolution,
    timeline::Timeline,
    units::{DisplayMode, Quantity},
};

type Job = Receiver<Result<Source, String>>;

enum Frames {
    Live(Vec<Snapshot>),
    Disk(Box<Recording>),
}

struct Source {
    meta: Metadata,
    frames: Frames,
    preview: Vec<Snapshot>,
}

impl Source {
    fn open(path: PathBuf) -> Result<Self, String> {
        let mut recording = Recording::open(&path).map_err(|e| e.to_string())?;
        let meta = recording.metadata().clone();
        let intervals = (meta.samples - 1).min(512);
        let preview = (0..=intervals)
            .map(|i| {
                recording.frame(((meta.samples - 1) as u128 * i as u128 / intervals as u128) as u64)
            })
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?;
        Ok(Self {
            meta,
            frames: Frames::Disk(Box::new(recording)),
            preview,
        })
    }

    fn frame(&mut self, index: u64) -> Result<Snapshot, String> {
        match &mut self.frames {
            Frames::Live(frames) => Ok(frames[index as usize]),
            Frames::Disk(file) => file.frame(index).map_err(|e| e.to_string()),
        }
    }

    fn closest(&mut self, time: f64) -> Result<Option<Snapshot>, String> {
        if !(0.0..=self.meta.duration_s).contains(&time) {
            return Ok(None);
        }
        let index = (time / self.meta.duration_s * (self.meta.samples - 1) as f64).round() as u64;
        self.frame(index.min(self.meta.samples - 1)).map(Some)
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Layer {
    #[default]
    Density,
    Curvature,
    GhostScalar,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Metric {
    #[default]
    Radius,
    Scale,
    Curvature,
    Density,
    Pressure,
    Residual,
    Tidal,
}

impl Metric {
    const ALL: [(Self, &'static str); 7] = [
        (Self::Radius, "Throat radius"),
        (Self::Scale, "Scale factor"),
        (Self::Curvature, "Spatial Ricci"),
        (Self::Density, "Energy density"),
        (Self::Pressure, "Radial pressure"),
        (Self::Residual, "Friedmann residual"),
        (Self::Tidal, "Comoving radial tidal gradient"),
    ];

    fn unit(self) -> &'static str {
        match self {
            Self::Radius => "m",
            Self::Scale => "dimensionless",
            Self::Curvature => "m⁻²",
            Self::Density => "J/m³",
            Self::Pressure => "Pa",
            Self::Residual | Self::Tidal => "s⁻²",
        }
    }

    fn frame_value(self, s: Snapshot) -> f64 {
        match self {
            Self::Radius => s.throat,
            Self::Scale => s.scale,
            Self::Curvature => s.spatial(0.0).spatial_ricci,
            Self::Density => s.ghost_density + s.dust_density,
            Self::Pressure => s.ghost_density,
            Self::Residual => s.friedmann_residual,
            Self::Tidal => -0.5 * s.hubble.powi(2),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Scaling {
    #[default]
    Linear,
    LogMagnitude,
    SignedLog,
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Viewport {
    #[default]
    Spatial,
    ComparisonSpatial,
    Plot,
    Values,
}

pub struct Workspace {
    clock: Timeline,
    canvas: Canvas,
    detached: bool,
    last_update: Instant,
    primary: Option<Source>,
    secondary: Option<Source>,
    job: Option<(bool, Job)>,
    path: String,
    status: String,
    bookmarks: Vec<u64>,
    metric: Metric,
    scaling: Scaling,
    layer: Layer,
    fixed_colors: bool,
    difference: bool,
    interpolate: bool,
    align_same_cosmic_time: bool,
    yaw: f32,
    cross_section: bool,
    left: Viewport,
    right: Viewport,
    two_panes: bool,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            clock: Timeline::new(),
            canvas: Canvas::default(),
            detached: false,
            last_update: Instant::now(),
            primary: None,
            secondary: None,
            job: None,
            path: "expansion.thorne".into(),
            status: String::new(),
            bookmarks: vec![],
            metric: Metric::Radius,
            scaling: Scaling::Linear,
            layer: Layer::Density,
            fixed_colors: true,
            difference: false,
            interpolate: false,
            align_same_cosmic_time: false,
            yaw: 0.35,
            cross_section: false,
            left: Viewport::Spatial,
            right: Viewport::Plot,
            two_panes: true,
        }
    }
}

impl Workspace {
    pub fn keep_active(&mut self, main_view: bool) {
        if !main_view && !self.detached {
            self.clock.playing = false;
        }
    }

    pub fn detach_toggle(&mut self, ui: &mut egui::Ui) {
        if ui
            .button(if self.detached {
                "Close 3D window"
            } else {
                "Detach 3D view"
            })
            .clicked()
        {
            self.detached = !self.detached;
        }
    }

    pub fn full_view(&mut self, ui: &mut egui::Ui, run: &Run, control_timeline: bool) {
        if control_timeline && let Some(source) = &self.primary {
            self.controls(ui, source.meta.samples);
        }
        let scene = match &mut self.primary {
            None => Scene::Static(run),
            Some(source) => {
                ui.label(format!(
                    "Expansion result · starting r₀ {:.5e} m · extent ±{:.3} r₀ · H₀ {:.4e} s⁻¹",
                    source.meta.radius_m, source.meta.extent_in_throat_radii, source.meta.initial_hubble_per_s,
                ));
                if source.meta.radius_m != run.config.radius
                    || source.meta.extent_in_throat_radii != run.config.extent
                    || run.config.redshift != 0.0
                {
                    ui.label("Playback uses the expansion result's inputs. Generate a new result to apply compatible Scenario settings.");
                }
                let index = self.clock.selected;
                let fraction = if self.interpolate && index + 1 < source.meta.samples {
                    self.clock.fraction()
                } else {
                    0.0
                };
                let result = source.frame(index).and_then(|frame| {
                    if fraction == 0.0 {
                        return Ok(frame);
                    }
                    replay::interpolate(frame, source.frame(index + 1)?, fraction)
                });
                match result {
                    Ok(current) => Scene::Expansion {
                        current,
                        initial: source.preview[0],
                        extent: source.meta.extent_in_throat_radii,
                        interpolated: fraction != 0.0,
                    },
                    Err(error) => {
                        self.clock.playing = false;
                        ui.colored_label(
                            Color32::LIGHT_RED,
                            format!("Invalid snapshot. Playback stopped. {error}"),
                        );
                        return;
                    }
                }
            }
        };
        self.canvas.show(ui, scene);
    }

    pub fn window(&mut self, ctx: &egui::Context, run: &Run, control_timeline: bool) {
        if !self.detached {
            return;
        }
        let (id, builder) = (
            egui::ViewportId::from_hash_of("thorne-lab-3d-window"),
            egui::ViewportBuilder::default()
                .with_title("Thorne Lab · 3D Viewport")
                .with_inner_size([1000.0, 760.0]),
        );
        let mut open = true;
        ctx.show_viewport_immediate(id, builder, |ctx, class| {
            if class == egui::ViewportClass::Embedded {
                egui::Window::new("Thorne Lab · 3D Viewport")
                    .open(&mut open)
                    .default_size([800.0, 600.0])
                    .show(ctx, |ui| self.full_view(ui, run, control_timeline));
            } else if ctx.input(|input| input.viewport().close_requested()) {
                open = false;
            } else {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let fullscreen =
                        ctx.input(|input| input.viewport().fullscreen.unwrap_or(false));
                    if ui
                        .button(if fullscreen {
                            "Exit fullscreen"
                        } else {
                            "Fullscreen"
                        })
                        .clicked()
                    {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fullscreen));
                    }
                    self.full_view(ui, run, control_timeline);
                });
            }
        });
        self.detached = open;
    }

    fn load(&mut self, ui: &egui::Ui, secondary: bool) {
        let path = PathBuf::from(self.path.trim());
        let ctx = ui.ctx().clone();
        let (send, receive) = mpsc::channel();
        thread::spawn(move || {
            let _ = send.send(Source::open(path));
            ctx.request_repaint();
        });
        self.job = Some((secondary, receive));
    }

    pub fn source_controls(&mut self, ui: &mut egui::Ui, run: &Run, hubble: &str, duration: &str) {
        if let Some((secondary, job)) = &self.job
            && let Ok(result) = job.try_recv()
        {
            match result {
                Ok(source) if *secondary => {
                    self.secondary = Some(source);
                    self.align_same_cosmic_time = false;
                }
                Ok(source) => {
                    self.primary = Some(source);
                    self.clock = Timeline::new();
                    self.bookmarks.clear();
                    self.align_same_cosmic_time = false;
                }
                Err(error) => self.status = error,
            }
            self.job = None;
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    self.job.is_none(),
                    egui::Button::new("Use current expansion inputs"),
                )
                .clicked()
            {
                let generated = hubble
                    .trim()
                    .parse()
                    .ok()
                    .zip(duration.trim().parse().ok())
                    .ok_or_else(|| {
                        "Enter numeric Hubble rate and duration in Evolution.".to_owned()
                    })
                    .and_then(|(hubble, duration)| {
                        replay::generate(run, Evolution { hubble, duration })
                    });
                match generated {
                    Ok((meta, frames)) => {
                        self.primary = Some(Source {
                            meta,
                            preview: frames.clone(),
                            frames: Frames::Live(frames),
                        });
                        self.bookmarks.clear();
                        self.clock = Timeline::new();
                        self.align_same_cosmic_time = false;
                        self.status.clear();
                    }
                    Err(error) => self.status = error,
                }
            }
            ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(155.0));
            if ui
                .add_enabled(self.job.is_none(), egui::Button::new("Open"))
                .clicked()
            {
                self.status.clear();
                self.load(ui, false);
            }
            if ui
                .add_enabled(self.job.is_none(), egui::Button::new("Compare recording"))
                .clicked()
            {
                self.status.clear();
                self.load(ui, true);
            }
            if let Some(Source {
                meta,
                frames: Frames::Live(frames),
                ..
            }) = &self.primary
                && ui.button("Record expansion").clicked()
            {
                self.status =
                    match replay::save_numbered(PathBuf::from(self.path.trim()).as_path(), meta, frames) {
                        Ok(path) => format!("Saved {}", path.display()),
                        Err(error) => error.to_string(),
                    };
            }
        });
        if self.job.is_some() {
            ui.spinner();
        }
        if !self.status.is_empty() {
            ui.label(&self.status);
        }
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        run: &Run,
        hubble: &str,
        duration: &str,
        units: DisplayMode,
    ) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Simulation Timeline");
            self.detach_toggle(ui);
        });
        self.source_controls(ui, run, hubble, duration);
        let Some(primary) = &self.primary else {
            ui.label("Open a recording or generate the Ellis expansion using the Hubble rate and duration in Evolution. Static results are available in Geometry and Profile.");
            return;
        };
        let count = primary.meta.samples;
        self.controls(ui, count);
        let primary = self.primary.as_mut().unwrap();
        let fraction = if self.interpolate && self.clock.selected + 1 < count {
            self.clock.fraction()
        } else {
            0.0
        };
        let current = match primary.frame(self.clock.selected).and_then(|frame| {
            if fraction == 0.0 {
                return Ok(frame);
            }
            let next = primary.frame(self.clock.selected + 1)?;
            replay::interpolate(frame, next, fraction)
        }) {
            Ok(frame) => frame,
            Err(error) => {
                self.clock.playing = false;
                ui.colored_label(
                    Color32::LIGHT_RED,
                    format!("Invalid snapshot. Playback stopped. {error}"),
                );
                return;
            }
        };
        let descriptor = if fraction == 0.0 {
            let kind = match &primary.frames {
                Frames::Live(_) => "Calculated sample",
                Frames::Disk(_) => "Recorded sample",
            };
            format!("{kind} {} / {count}", self.clock.selected + 1)
        } else {
            format!(
                "Analytical visualization frame between samples {} and {}",
                self.clock.selected + 1,
                self.clock.selected + 2
            )
        };
        ui.label(format!(
            "{}   |   {:.9e} s   |   {descriptor}",
            primary.meta.time_convention, current.time
        ));
        ui.label(format!(
            "Playback wall time {:.2} s   |   generation wall time {:.3e} s",
            self.clock.playback_seconds, primary.meta.generation_wall_seconds
        ));
        ui.label(&primary.meta.assumptions);
        for event in &primary.meta.events {
            if ui
                .link(format!(
                    "{} · {:.5e} s · frame {}",
                    event.label, event.time, event.frame
                ))
                .clicked()
            {
                self.clock.seek(event.frame, count);
                ui.ctx().request_repaint();
            }
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Bookmark current frame").clicked()
                && !self.bookmarks.contains(&self.clock.selected)
            {
                self.bookmarks.push(self.clock.selected);
                self.bookmarks.sort_unstable();
            }
            for &frame in &self.bookmarks {
                if ui.link(format!("Frame {frame}")).clicked() {
                    self.clock.seek(frame, count);
                    ui.ctx().request_repaint();
                }
            }
            if !self.bookmarks.is_empty() && ui.button("Clear bookmarks").clicked() {
                self.bookmarks.clear();
            }
        });
        if let Some(other) = &self.secondary {
            ui.checkbox(
                &mut self.align_same_cosmic_time,
                "Align both cosmic clocks at their initial slice and compare on overlapping times",
            );
            ui.checkbox(
                &mut self.difference,
                "Plot A − B at matching sampled timestamps",
            );
            ui.label(format!("A r₀ = {:.4e} m, H₀ = {:.4e} s⁻¹, max residual {:.3e} s⁻²   |   B r₀ = {:.4e} m, H₀ = {:.4e} s⁻¹, max residual {:.3e} s⁻²",
                primary.meta.radius_m, primary.meta.initial_hubble_per_s, primary.meta.max_residual_per_s2,
                other.meta.radius_m, other.meta.initial_hubble_per_s, other.meta.max_residual_per_s2));
        }
        let second = if self.align_same_cosmic_time {
            self.secondary
                .as_mut()
                .and_then(|source| match source.closest(current.time) {
                    Ok(frame) => frame,
                    Err(error) => {
                        ui.colored_label(
                            Color32::LIGHT_RED,
                            format!("Comparison snapshot unavailable. {error}"),
                        );
                        None
                    }
                })
        } else {
            None
        };
        ui.collapsing("Recording metadata", |ui| {
            for (label, meta) in std::iter::once(("A", &primary.meta))
                .chain(self.secondary.as_ref().map(|other| ("B", &other.meta)))
            {
                ui.label(format!(
                    "Run {label} · {} · Thorne Lab {} · base revision {}",
                    meta.model,
                    meta.software_version,
                    meta.base_git_revision.as_deref().unwrap_or("unavailable")
                ));
                ui.label(&meta.coordinates);
                ui.label(&meta.units);
                ui.label(&meta.method);
                ui.label(&meta.validation);
                ui.label(&meta.error_estimate);
            }
        });
        self.layout_controls(ui);
        let primary = self.primary.as_ref().unwrap();
        let draw = |ui: &mut egui::Ui, view| match view {
            Viewport::Spatial => {
                ui.label("Run A");
                self.spatial_view(
                    ui,
                    current,
                    primary.meta.extent_in_throat_radii,
                    primary.preview[0],
                );
            }
            Viewport::ComparisonSpatial => {
                if let (Some(other), Some(frame)) = (&self.secondary, second) {
                    ui.label(format!(
                        "Run B · nearest recorded sample {:.6e} s · Δt {:+.3e} s",
                        frame.time,
                        frame.time - current.time
                    ));
                    self.spatial_view(
                        ui,
                        frame,
                        other.meta.extent_in_throat_radii,
                        other.preview[0],
                    );
                } else {
                    ui.label(
                        "Align a second recording and select a timestamp inside its interval.",
                    );
                }
            }
            Viewport::Plot => self.plot(ui, primary, current, units),
            Viewport::Values => {
                inspect(ui, current, units);
                if let Some(frame) = second {
                    ui.separator();
                    ui.label("Run B · nearest recorded sample");
                    inspect(ui, frame, units);
                }
            }
        };
        if self.two_panes {
            ui.columns(2, |columns| {
                draw(&mut columns[0], self.left);
                draw(&mut columns[1], self.right);
            });
        } else {
            draw(ui, self.left);
        }
    }

    fn controls(&mut self, ui: &mut egui::Ui, count: u64) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_update);
        let period = Duration::from_secs_f64(1.0 / f64::from(self.clock.updates_per_second));
        if !self.clock.playing || elapsed >= period {
            self.clock.advance(elapsed.as_secs_f64(), count);
            self.last_update = now;
        }
        ui.horizontal_wrapped(|ui| {
            let mut index = self.clock.selected;
            if ui.button("Start").clicked() {
                index = 0;
            }
            if ui.button("◀ Frame").clicked() {
                index = index.saturating_sub(1);
            }
            if ui
                .button(if self.clock.playing { "Pause" } else { "Play" })
                .clicked()
            {
                self.clock.playing = !self.clock.playing;
                if self.clock.playing && index == count - 1 {
                    self.clock.seek(0, count);
                    index = 0;
                }
                self.last_update = now;
            }
            if ui.button("Frame ▶").clicked() {
                index = index.saturating_add(1);
            }
            if ui.button("End").clicked() {
                index = count - 1;
            }
            let scrubbed = ui
                .add(egui::Slider::new(&mut index, 0..=count - 1).text("Sample"))
                .changed();
            if scrubbed || index != self.clock.selected {
                self.clock.seek(index, count);
                self.clock.playing = false;
            }
            ui.checkbox(&mut self.clock.loop_playback, "Loop");
            ui.checkbox(&mut self.interpolate, "Analytical interpolation");
            if self.interpolate {
                let mut position = self.clock.selected as f64 + self.clock.fraction();
                if ui
                    .add(
                        egui::Slider::new(&mut position, 0.0..=(count - 1) as f64)
                            .text("Continuous cursor"),
                    )
                    .changed()
                {
                    self.clock.seek_between(position, count);
                    self.clock.playing = false;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::Slider::new(&mut self.clock.speed, 0.1..=8.0)
                    .suffix("×")
                    .text("Speed"),
            );
            ui.add(
                egui::Slider::new(&mut self.clock.updates_per_second, 1..=60)
                    .suffix(" Hz")
                    .text("Visual updates"),
            );
            ui.label("1× covers the recorded interval in 12 wall-clock seconds.");
        });
        if self.clock.playing {
            ui.ctx()
                .request_repaint_after(period.saturating_sub(now.duration_since(self.last_update)));
        }
    }

    fn layout_controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.two_panes, "Split viewport");
            viewport_choice(ui, "View A", &mut self.left);
            if self.two_panes {
                viewport_choice(ui, "View B", &mut self.right);
            }
            egui::ComboBox::from_id_salt("replay metric")
                .selected_text(
                    Metric::ALL
                        .iter()
                        .find(|(m, _)| *m == self.metric)
                        .unwrap()
                        .1,
                )
                .show_ui(ui, |ui| {
                    for (metric, label) in Metric::ALL {
                        ui.selectable_value(&mut self.metric, metric, label);
                    }
                });
            ui.selectable_value(&mut self.scaling, Scaling::Linear, "Linear");
            ui.selectable_value(&mut self.scaling, Scaling::LogMagnitude, "Log |value|");
            ui.selectable_value(&mut self.scaling, Scaling::SignedLog, "Signed log");
        });
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.layer, Layer::Density, "Density");
            ui.selectable_value(&mut self.layer, Layer::Curvature, "Spatial curvature");
            ui.selectable_value(&mut self.layer, Layer::GhostScalar, "Ghost scalar");
            ui.checkbox(&mut self.fixed_colors, "Fixed color scale");
            ui.checkbox(&mut self.cross_section, "Meridian slice");
            ui.add(egui::Slider::new(&mut self.yaw, -1.5..=1.5).text("Rotation"));
        });
    }

    fn plot(&self, ui: &mut egui::Ui, source: &Source, current: Snapshot, units: DisplayMode) {
        let metric = self.metric;
        let ru = units == DisplayMode::Redneck && metric == Metric::Density;
        let unit = if ru { "RU/m³" } else { metric.unit() };
        let transform = |y: f64| {
            let y = if ru {
                y / thorne_lab::units::JOULES_PER_RU
            } else {
                y
            };
            match self.scaling {
                Scaling::Linear => y,
                Scaling::LogMagnitude => y.abs().log10(),
                Scaling::SignedLog => y.signum() * y.abs().ln_1p() / std::f64::consts::LN_10,
            }
        };
        let series = |frames: &[Snapshot]| {
            frames
                .iter()
                .map(|&f| (f.time, transform(metric.frame_value(f))))
                .collect::<Vec<_>>()
        };
        let mut curves = vec![("Run A", BLUE, series(&source.preview))];
        if self.align_same_cosmic_time
            && let Some(other) = &self.secondary
        {
            if self.difference {
                let delta = source
                    .preview
                    .iter()
                    .filter_map(|&a| {
                        let i = other.preview.partition_point(|f| f.time < a.time);
                        let b = other.preview.get(i)?;
                        (b.time.to_bits() == a.time.to_bits()).then(|| {
                            (
                                a.time,
                                transform(metric.frame_value(a) - metric.frame_value(*b)),
                            )
                        })
                    })
                    .collect::<Vec<_>>();
                curves = vec![("A − B", GOLD, delta)];
            } else {
                curves.push(("Run B", GOLD, series(&other.preview)));
            }
        }
        if curves
            .iter()
            .flat_map(|(_, _, data)| data)
            .all(|(_, y)| !y.is_finite())
        {
            ui.label("No plottable samples for this scaling or alignment. Zero has no finite log magnitude.");
            return;
        }
        ui.label(format!(
            "{} · {}",
            Metric::ALL.iter().find(|(m, _)| *m == metric).unwrap().1,
            match self.scaling {
                Scaling::Linear => unit.to_owned(),
                Scaling::LogMagnitude => format!("log₁₀(|value| / 1 {unit})"),
                Scaling::SignedLog => format!("sign(value) log₁₀(1 + |value| / 1 {unit})"),
            }
        ));
        if ru {
            let (_, explanation) =
                Quantity::EnergyDensity.present(metric.frame_value(current), units);
            ui.label("Current density · original SI and RU reference")
                .on_hover_text(explanation);
        }
        let markers: Vec<_> = source.meta.events.iter().map(|event| event.time).collect();
        super::chart_with_events(
            ui,
            ("Cosmic time t [s]", replay::TIME_CONVENTION),
            (
                "Sampled series",
                "Undefined logarithmic values are omitted and break the curve.",
            ),
            &curves,
            Some(current.time),
            &markers,
        );
    }

    fn spatial_view(&self, ui: &mut egui::Ui, frame: Snapshot, extent: f64, initial: Snapshot) {
        let sample = |s: Snapshot, x: f64| {
            let f = s.spatial(x);
            match self.layer {
                Layer::Density => f.density,
                Layer::Curvature => f.spatial_ricci,
                Layer::GhostScalar => f.scalar,
            }
        };
        let reference = if self.fixed_colors { initial } else { frame };
        let bounds = [
            sample(reference, -extent),
            sample(reference, 0.0),
            sample(reference, extent),
        ];
        let min = bounds.into_iter().fold(f64::INFINITY, f64::min);
        let max = bounds.into_iter().fold(f64::NEG_INFINITY, f64::max);
        let (res, painter) = ui.allocate_painter(
            egui::vec2(ui.available_width(), 230.0),
            egui::Sense::hover(),
        );
        let center = res.rect.center();
        let metres_per_pixel = if self.fixed_colors {
            initial.throat * extent.hypot(1.0)
                / (res.rect.width().min(res.rect.height()) as f64 * 0.37)
        } else {
            frame.throat * extent.hypot(1.0)
                / (res.rect.width().min(res.rect.height()) as f64 * 0.37)
        };
        let project = |x: f64, angle: f64| {
            let f = frame.spatial(x);
            let u = (f.radius * angle.cos() / metres_per_pixel) as f32;
            let v = (f.radius * angle.sin() / metres_per_pixel) as f32;
            let z = (f.embedding_height / metres_per_pixel) as f32;
            let (sin, cos) = self.yaw.sin_cos();
            Pos2::new(
                center.x + u * cos + z * sin,
                center.y - z * cos + u * sin + v * 0.35,
            )
        };
        let color = |x: f64| {
            let fraction = if max > min {
                ((sample(frame, x) - min) / (max - min)).clamp(0.0, 1.0)
            } else {
                0.5
            };
            Color32::from_rgb(
                (55.0 + 200.0 * fraction) as u8,
                (115.0 + 55.0 * fraction) as u8,
                (245.0 - 190.0 * fraction) as u8,
            )
        };
        let angles = if self.cross_section { 2 } else { 12 };
        for j in 0..angles {
            let angle = std::f64::consts::TAU * j as f64 / angles as f64;
            for i in 0..48 {
                let x = extent * (i as f64 / 24.0 - 1.0);
                let next = x + extent / 24.0;
                painter.line_segment(
                    [project(x, angle), project(next, angle)],
                    Stroke::new(1.2_f32, color((x + next) * 0.5)),
                );
            }
        }
        if !self.cross_section {
            for i in -8..=8 {
                let x = extent * i as f64 / 8.0;
                painter.add(egui::Shape::line(
                    (0..=48)
                        .map(|j| project(x, std::f64::consts::TAU * j as f64 / 48.0))
                        .collect(),
                    Stroke::new(1.0_f32, color(x)),
                ));
            }
        }
        ui.label(format!(
            "Equatorial embedding · throat {:.5e} m · {:.4e} m/pixel",
            frame.throat, metres_per_pixel
        ));
        ui.label(format!(
            "{} · blue {min:.3e} to amber {max:.3e} · outside values clipped",
            match self.layer {
                Layer::Density => "Energy density [J/m³]",
                Layer::Curvature => "Spatial Ricci [m⁻²]",
                Layer::GhostScalar => "Normalized scalar atan(x)",
            }
        ));
    }
}

fn viewport_choice(ui: &mut egui::Ui, label: &str, value: &mut Viewport) {
    egui::ComboBox::from_label(label)
        .selected_text(match value {
            Viewport::Spatial => "Run A embedding",
            Viewport::ComparisonSpatial => "Run B embedding",
            Viewport::Plot => "Time series",
            Viewport::Values => "Scientific inspection",
        })
        .show_ui(ui, |ui| {
            ui.selectable_value(value, Viewport::Spatial, "Run A embedding");
            ui.selectable_value(value, Viewport::ComparisonSpatial, "Run B embedding");
            ui.selectable_value(value, Viewport::Plot, "Time series");
            ui.selectable_value(value, Viewport::Values, "Scientific inspection");
        });
}

fn inspect(ui: &mut egui::Ui, frame: Snapshot, units: DisplayMode) {
    for (metric, label) in Metric::ALL {
        let val = metric.frame_value(frame);
        if metric == Metric::Density {
            let (value, help) = Quantity::EnergyDensity.present(val, units);
            ui.label(format!("{label}   {value}")).on_hover_text(help);
        } else {
            ui.label(format!("{label}   {} {}", units.number(val), metric.unit()));
        }
    }
    ui.label(format!("Hubble rate   {} s⁻¹", units.number(frame.hubble)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use thorne_lab::Config;

    #[test]
    fn populated_geometry_and_plot_use_the_selected_snapshot() {
        let run = Config::default().run().unwrap();
        let (meta, frames) = replay::generate(
            &run,
            Evolution {
                hubble: 0.01,
                duration: 100.0,
            },
        )
        .unwrap();
        let selected = frames[137];
        let source = Source {
            meta,
            preview: frames.clone(),
            frames: Frames::Live(frames),
        };
        let mut view = Workspace {
            primary: Some(source),
            ..Workspace::default()
        };
        view.clock.seek(137, 257);
        let ctx = egui::Context::default();
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui, &run, "0.01", "100", DisplayMode::Si)
            });
        });
        assert!(output.shapes.len() > 50);
        assert_eq!(
            view.primary
                .as_mut()
                .unwrap()
                .frame(view.clock.selected)
                .unwrap(),
            selected
        );
    }
    #[test]
    fn full_tab_and_embedded_detached_window_render_the_same_static_scene() {
        let run = Config::default().run().unwrap();
        let mut view = Workspace {
            detached: true,
            ..Workspace::default()
        };
        let ctx = egui::Context::default();
        ctx.set_embed_viewports(true);
        // egui does a first-pass sizing layout for new windows.
        let mut output = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| view.full_view(ui, &run, true));
            view.window(ctx, &run, false);
        });
        output.append(ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| view.full_view(ui, &run, true));
            view.window(ctx, &run, false);
        }));
        assert!(output.shapes.len() > 200);
        assert!(view.detached && view.primary.is_none());
    }
}
