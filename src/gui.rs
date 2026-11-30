mod collapse;
mod conjecture;
mod help;
mod mode;
mod particles;
mod profile;
mod quantum_budget;
mod timeline;
mod viewport;

use std::path::Path;

use eframe::egui::{self, Color32, Pos2, Rect, Stroke};
use thorne_lab::{
    Config, Run,
    output_path::write_numbered,
    research::{self, Chronology, Epoch, Evolution},
    units::{DisplayMode, Quantity},
};

const BLUE: Color32 = Color32::from_rgb(112, 203, 255);
const GOLD: Color32 = Color32::from_rgb(255, 196, 121);
const GREEN: Color32 = Color32::from_rgb(123, 223, 177);

pub fn launch(config: Config) -> Result<(), String> {
    let lab = Lab::new(config.run()?);
    eframe::run_native(
        "Thorne Lab",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([1170.0, 780.0]),
            ..Default::default()
        },
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(lab))
        }),
    )
    .map_err(|error| format!("could not open desktop window: {error}"))
}

#[derive(PartialEq, Clone, Copy)]
enum View {
    Embedding,
    Stress,
    Curvature,
    Passage,
    Stability,
    Evolution,
    Chronology,
    Profile,
    Timeline,
    Viewport,
    Particles,
    Collapse,
    Conjecture,
    QuantumBudget,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum ViewportSource {
    #[default]
    Geometry,
    Expansion,
    Radial,
    Particles,
    Collapse,
    LinearMode,
    Chronology,
}


struct Lab {
    fields: [String; 6],
    display: DisplayMode,
    timeline: timeline::Workspace,
    particles: particles::Workspace,
    collapse: collapse::Workspace,
    conjecture: conjecture::Workspace,
    mode: mode::Workspace,
    quantum_budget: quantum_budget::Workspace,
    run: Run,
    summary: String,
    view: View,
    viewport_source: ViewportSource,
    radial_viewport: viewport::RadialPlayback,
    static_viewport: viewport::Canvas,
    export_path: String,
    status: String,
    profile: profile::Inspector,
    scenario_open: bool,
    hubble: String,
    duration: String,
    separation: String,
    offset: String,
    epochs: Option<Result<Vec<Epoch>, String>>,
    stability: Result<String, String>,
}

impl Lab {
    fn fields(config: Config) -> [String; 6] {
        [
            config.radius.to_string(),
            config.extent.to_string(),
            config.redshift.to_string(),
            config.beta.to_string(),
            config.length.to_string(),
            config.steps.to_string(),
        ]
    }

    fn new(run: Run) -> Self {
        let stability = research::stability(&run);
        let mut profile = profile::Inspector::default();
        profile.reset(&run);
        Self {
            fields: Self::fields(run.config),
            display: DisplayMode::default(),
            timeline: timeline::Workspace::default(),
            particles: particles::Workspace::default(),
            collapse: collapse::Workspace::default(),
            conjecture: conjecture::Workspace::default(),
            mode: mode::Workspace::default(),
            quantum_budget: quantum_budget::Workspace::default(),
            summary: run.summary(),
            run,
            view: View::Embedding,
            viewport_source: ViewportSource::default(),
            radial_viewport: viewport::RadialPlayback::default(),
            static_viewport: viewport::Canvas::default(),
            export_path: "thorne-profile.csv".into(),
            status: String::new(),
            profile,
            scenario_open: true,
            hubble: "0.01".into(),
            duration: "100".into(),
            separation: "299792458".into(),
            offset: "0".into(),
            epochs: None,
            stability,
        }
    }

    fn solve(&mut self) -> Result<(), String> {
        let number = |i: usize, label: &str| {
            self.fields[i]
                .trim()
                .parse::<f64>()
                .map_err(|_| format!("Enter a number for {label}."))
        };
        let config = Config {
            radius: number(0, "throat radius")?,
            extent: number(1, "endpoint distance")?,
            redshift: number(2, "redshift amplitude")?,
            beta: number(3, "launch speed")?,
            length: number(4, "tidal separation")?,
            steps: self.fields[5]
                .trim()
                .parse()
                .map_err(|_| "Enter a whole number of intervals.")?,
        };
        self.run = config.run()?;
        self.fields = Self::fields(config);
        self.profile.reset(&self.run);
        self.summary = self.run.summary();
        self.stability = research::stability(&self.run);
        self.epochs = None;
        self.mode.reset();
        Ok(())
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.heading("Scenario");
        for (field, label) in self.fields.iter_mut().zip(help::SCENARIO) {
            let id = help::label(ui, label);
            ui.text_edit_singleline(field).labelled_by(id);
            ui.add_space(5.0);
        }
        ui.horizontal(|ui| {
            if ui.button("Run simulation").clicked() {
                self.status = self.solve().err().map_or_else(
                    || "Simulation updated.".into(),
                    |error| format!("{error} Showing the last successful run."),
                );
            }
            if ui.button("Reset").clicked() {
                self.fields = Self::fields(Config::default());
                self.status = self.solve().err().unwrap_or_default();
            }
        });
        ui.separator();
        ui.heading("Export profile");
        let id = help::label(
            ui,
            (
                "CSV path",
                "Enter a filename such as thorne-profile.csv or a full path. A relative path is saved in the working directory. If the file exists, the export adds a numbered suffix.",
            ),
        );
        ui.text_edit_singleline(&mut self.export_path)
            .labelled_by(id);
        if ui.button("Save current result").clicked() {
            self.status = match write_numbered(Path::new(self.export_path.trim()), |writer| self.run.write_csv(writer))
            {
                Ok(path) => format!("Saved {}", path.display()),
                Err(error) => format!("Export failed: {error}"),
            };
        }
        if !self.status.is_empty() {
            ui.label(&self.status);
        }
    }

    fn show_viewport(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for (source, label) in [
                (ViewportSource::Geometry, "Static geometry"),
                (ViewportSource::Expansion, "Expansion"),
                (ViewportSource::Radial, "Radial passage"),
                (ViewportSource::Particles, "Particle trajectories"),
                (ViewportSource::Collapse, "Collapse and scalar ripples"),
                (ViewportSource::LinearMode, "Linear stability mode"),
                (ViewportSource::Chronology, "Chronology sweep"),
            ] {
                ui.selectable_value(&mut self.viewport_source, source, label);
            }
        });
        let config = self.run.config;
        ui.label(format!(
            "Applied scenario · r₀ {:.5e} m · extent ±{:.3} r₀ · redshift a {:+.3}",
            config.radius, config.extent, config.redshift,
        ));
        self.timeline.keep_active(self.viewport_source == ViewportSource::Expansion);
        if self.viewport_source != ViewportSource::Radial { self.radial_viewport.pause(); }
        if self.viewport_source != ViewportSource::Particles { self.particles.deactivate(); }
        if self.viewport_source != ViewportSource::Collapse { self.collapse.pause(); }
        if self.viewport_source != ViewportSource::LinearMode { self.mode.pause(); }
        if self.viewport_source != ViewportSource::Chronology { self.conjecture.pause(); }
        match self.viewport_source {
            ViewportSource::Geometry => self.static_viewport.show(ui, viewport::Scene::Static(&self.run)),
            ViewportSource::Expansion => {
                self.timeline.detach_toggle(ui);
                self.timeline.source_controls(ui, &self.run, &self.hubble, &self.duration);
                self.timeline.full_view(ui, &self.run, true);
            }
            ViewportSource::Radial => self.radial_viewport.show(ui, &self.run),
            ViewportSource::Collapse => self.collapse.viewport(ui, &self.run, self.display),
            ViewportSource::LinearMode => self.mode.viewport(ui, &self.run),
            ViewportSource::Particles | ViewportSource::Chronology => {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if self.viewport_source == ViewportSource::Particles {
                        self.particles.show(ui, self.run.config);
                    } else {
                        self.conjecture.show(ui, &self.run, self.display);
                    }
                });
            }
        }
    }

    fn profiles(&mut self, ui: &mut egui::Ui) {
        let points = &self.run.points;
        let series_limited = |sample: fn(&thorne_lab::Point) -> (f64, f64)| {
            // Keep rendering responsive with large exports while retaining endpoints and throat.
            let stride = (points.len() / 2).div_ceil(512).next_power_of_two();
            let middle = points.len() / 2;
            points
                .iter()
                .enumerate()
                .filter(|(i, _)| {
                    i.abs_diff(middle).is_multiple_of(stride) || *i == 0 || *i + 1 == points.len()
                })
                .map(|(_, p)| sample(p))
                .collect::<Vec<_>>()
        };
        match self.view {
            View::Viewport => self.show_viewport(ui),
            View::QuantumBudget => self.quantum_budget.show(ui, self.display),
            View::Conjecture => self.conjecture.show(ui, &self.run, self.display),
            View::Collapse => self.collapse.show(ui, &self.run, self.display),
            View::Particles => self.particles.show(ui, self.run.config),
            View::Timeline => {
                self.timeline
                    .show(ui, &self.run, &self.hubble, &self.duration, self.display)
            }
            View::Embedding => {
                ui.label("Euclidean embedding of the equatorial spatial slice");
                chart(
                    ui,
                    help::EMBEDDING,
                    help::SIGNED_RADIUS,
                    &[
                        ("Equatorial section", BLUE, series_limited(|p| (p.z, p.r))),
                        ("", BLUE, series_limited(|p| (p.z, -p.r))),
                    ],
                );
                chart(
                    ui,
                    help::PROPER_DISTANCE,
                    help::LAPSE,
                    &[("Lapse", GREEN, series_limited(|p| (p.l, p.lapse)))],
                );
            }
            View::Stress => {
                chart(
                    ui,
                    help::PROPER_DISTANCE,
                    help::STRESS,
                    &[
                        ("Energy density", BLUE, series_limited(|p| (p.l, p.rho))),
                        ("Radial pressure", GREEN, series_limited(|p| (p.l, p.pr))),
                        ("Tangential pressure", GOLD, series_limited(|p| (p.l, p.pt))),
                        (
                            "Radial NEC",
                            Color32::LIGHT_RED,
                            series_limited(|p| (p.l, p.nec())),
                        ),
                    ],
                );
            }
            View::Curvature => {
                chart(
                    ui,
                    help::PROPER_DISTANCE,
                    help::SPATIAL_RICCI,
                    &[(
                        "Spatial Ricci scalar",
                        GREEN,
                        series_limited(|p| (p.l, p.spatial_ricci)),
                    )],
                );

                chart(
                    ui,
                    help::PROPER_DISTANCE,
                    help::RICCI,
                    &[("Ricci scalar", BLUE, series_limited(|p| (p.l, p.ricci)))],
                );
                chart(
                    ui,
                    help::PROPER_DISTANCE,
                    help::KRETSCHMANN,
                    &[(
                        "Kretschmann scalar",
                        GOLD,
                        series_limited(|p| (p.l, p.kretschmann)),
                    )],
                );
            }
            View::Profile => self.profile.show(ui, &self.run, self.display),
            View::Stability => {
                help::label(
                    ui,
                    (
                        "Stability quantities",
                        "The eigenvalue is dimensionless. A negative eigenvalue gives a growing mode. Growth rate [s⁻¹] measures exponential growth per second. An e-fold [s] is the time for the amplitude to grow by a factor of e.",
                    ),
                );
                show_result(ui, self.stability.as_deref());
                self.mode.show(ui, &self.run);
            }
            View::Evolution => {
                control(ui, help::HUBBLE, &mut self.hubble);
                control(ui, help::DURATION, &mut self.duration);
                if ui.button("Evolve").clicked() {
                    self.epochs = Some((|| {
                        Evolution {
                            hubble: parse_number(&self.hubble, "Hubble rate")?,
                            duration: parse_number(&self.duration, "duration")?,
                        }
                        .solve(&self.run)
                    })());
                }
                if let Some(epochs) = &self.epochs {
                    match epochs {
                        Ok(epochs) => {
                            chart(
                                ui,
                                help::COSMIC_TIME,
                                help::EVOLVED_RADIUS,
                                &[(
                                    "Throat",
                                    BLUE,
                                    epochs.iter().map(|e| (e.time, e.radius)).collect(),
                                )],
                            );
                            ui.label(
                                egui::RichText::new(research::evolution_summary(epochs))
                                    .monospace(),
                            );
                            help::label(
                                ui,
                                (
                                    "Evolution quantities",
                                    "The scale factor is the current size divided by the initial size. Hubble rate [s⁻¹] is fractional growth per second. Ghost and dust energy densities are in J/m³, with negative ghost energy density in this model.",
                                ),
                            );
                            if ui.button("Save evolution CSV to export path").clicked() {
                                self.status = match write_numbered(Path::new(self.export_path.trim()), |writer| {
                                        research::write_evolution_csv(epochs, writer)
                                    }) {
                                    Ok(path) => format!("Saved {}", path.display()),
                                    Err(error) => format!("Export failed: {error}"),
                                };
                            }
                        }
                        Err(error) => {
                            show_result(ui, Err(error));
                        }
                    }
                }
            }
            View::Chronology => {
                control(ui, help::EXTERIOR, &mut self.separation);
                control(ui, help::OFFSET, &mut self.offset);
                let report = (|| {
                    Chronology {
                        separation: parse_number(&self.separation, "exterior distance")?,
                        offset: parse_number(&self.offset, "mouth clock shift")?,
                    }
                    .report(&self.run)
                })();
                help::label(
                    ui,
                    (
                        "Chronology times [s]",
                        "All reported times use exterior-clock seconds. The shortest loop margin is the sum of both light travel times minus the absolute clock shift. A negative margin allows a timelike loop in the prescribed route.",
                    ),
                );
                show_result(ui, report.as_deref());
            }
            View::Passage => {
                let mut times = vec![(
                    "Light coordinate time",
                    BLUE,
                    series_limited(|p| (p.l, p.light_time)),
                )];
                if points[0].traveler.is_some() {
                    times.extend([
                        (
                            "Traveler coordinate time",
                            GOLD,
                            series_limited(|p| (p.l, p.traveler.unwrap().time)),
                        ),
                        (
                            "Traveler proper time",
                            GREEN,
                            series_limited(|p| (p.l, p.traveler.unwrap().proper_time)),
                        ),
                    ]);
                    chart(
                        ui,
                        help::PROPER_DISTANCE,
                        help::TIDE,
                        &[
                            (
                                "Radial",
                                GOLD,
                                series_limited(|p| (p.l, p.traveler.unwrap().radial_tide)),
                            ),
                            (
                                "Transverse",
                                GREEN,
                                series_limited(|p| (p.l, p.traveler.unwrap().lateral_tide)),
                            ),
                        ],
                    );
                }
                chart(ui, help::PROPER_DISTANCE, help::ELAPSED, &times);
            }
        }
    }
}

impl eframe::App for Lab {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::TopBottomPanel::top("title").show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.heading(egui::RichText::new("Thorne Lab").size(27.0));
                ui.separator();
                ui.toggle_value(&mut self.scenario_open, "Scenario panel");
                ui.label("Display");
                for (mode, label) in DisplayMode::CHOICES {
                    ui.selectable_value(&mut self.display, mode, label);
                }
            });
            ui.label("Static Morris–Thorne geometry  ·  b(r) = r₀²/r  ·  Φ(r) = a r₀/r");
            if self.fields != Self::fields(self.run.config) {
                ui.colored_label(
                    GOLD,
                    "Scenario has unapplied edits. Static results show the last successful run.",
                );
            }
            ui.add_space(8.0);
        });
        if self.scenario_open {
            egui::SidePanel::left("scenario")
                .default_width(220.0)
                .min_width(185.0)
                .resizable(true)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.controls(ui));
                });
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (view, title) in [
                    (View::Embedding, "Geometry"),
                    (View::Timeline, "Simulation Timeline"),
                    (View::Viewport, "3D Viewport"),
                    (View::Particles, "Particle Laboratory"),
                    (View::Collapse, "Collapse Laboratory"),
                    (View::Conjecture, "Conjecture Laboratory"),
                    (View::QuantumBudget, "Quantum Energy Budget"),
                    (View::Profile, "Profile"),
                    (View::Stress, "Stress-energy"),
                    (View::Curvature, "Curvature"),
                    (View::Passage, "Radial passage"),
                    (View::Stability, "Stability"),
                    (View::Evolution, "Evolution"),
                    (View::Chronology, "Chronology"),
                ] {
                    ui.selectable_value(&mut self.view, view, title);
                }
            });
            ui.separator();
            if self.view == View::Viewport {
                self.show_viewport(ui);
                return;
            }
            self.timeline.keep_active(self.view == View::Timeline);
            self.radial_viewport.pause();
            if self.view != View::Particles { self.particles.deactivate(); }
            if self.view != View::Stability { self.mode.pause(); }
            if self.view != View::Collapse { self.collapse.pause(); }
            if self.view != View::Conjecture { self.conjecture.pause(); }
            egui::ScrollArea::vertical().show(ui, |ui| {
                self.profiles(ui);
                if matches!(self.view, View::Timeline | View::Particles | View::Collapse | View::Conjecture | View::QuantumBudget) { return; }
                ui.separator();
                egui::CollapsingHeader::new("Run report")
                    .id_salt(self.view == View::Profile)
                    .default_open(self.view != View::Profile)
                    .show(ui, |ui| {
                        help::button(ui, "The radial null integral [J/m²] is the radial NEC integrated along the selected light path with the stated affine normalization. Refinement values are absolute changes when the interval count doubles.");
                        ui.label(egui::RichText::new(&self.summary).monospace());
                        if self.display == DisplayMode::Redneck {
                            let throat = self.run.points[self.run.points.len() / 2];
                            let (value, description) = Quantity::EnergyDensity.present(throat.rho, self.display);
                            ui.label(format!("Throat energy density · {value}")).on_hover_text(description);
                        }
                    });

            });
        });
        self.timeline.window(
            ctx,
            &self.run,
            self.view != View::Timeline
                && !(self.view == View::Viewport && self.viewport_source == ViewportSource::Expansion),
        );
    }
}

fn control(ui: &mut egui::Ui, label: help::Label, value: &mut String) {
    ui.horizontal(|ui| {
        let id = help::label(ui, label);
        ui.add(egui::TextEdit::singleline(value).desired_width(120.0))
            .labelled_by(id);
    });
}

fn parse_number(value: &str, label: &str) -> Result<f64, String> {
    value
        .trim()
        .parse()
        .map_err(|_| format!("Enter a number for {label}."))
}

fn show_result(ui: &mut egui::Ui, result: Result<&str, &String>) {
    match result {
        Ok(report) => {
            ui.label(egui::RichText::new(report).monospace());
        }
        Err(error) => {
            ui.colored_label(Color32::LIGHT_RED, error);
        }
    }
}

type Series<'a> = (&'a str, Color32, Vec<(f64, f64)>);

fn chart(ui: &mut egui::Ui, x_label: help::Label, y_label: help::Label, series: &[Series<'_>]) {
    chart_marked(ui, x_label, y_label, series, None);
}

fn chart_marked(
    ui: &mut egui::Ui,
    x_label: help::Label,
    y_label: help::Label,
    series: &[Series<'_>],
    marker: Option<f64>,
) {
    chart_with_events(ui, x_label, y_label, series, marker, &[]);
}

fn chart_with_events(
    ui: &mut egui::Ui,
    x_label: help::Label,
    y_label: help::Label,
    series: &[Series<'_>],
    marker: Option<f64>,
    events: &[f64],
) {
    help::label(ui, y_label);
    let (response, painter) = ui.allocate_painter(
        egui::vec2(ui.available_width().max(165.0), 215.0),
        egui::Sense::hover(),
    );
    let rect = Rect::from_min_max(
        response.rect.min + egui::vec2(84.0, 12.0),
        response.rect.max - egui::vec2(30.0, 24.0),
    );
    let bounds = |dimension: fn(&(f64, f64)) -> f64| {
        let (min, max) = series
            .iter()
            .flat_map(|(_, _, data)| data.iter())
            .filter(|p| p.0.is_finite() && p.1.is_finite())
            .map(dimension)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), value| {
                (min.min(value), max.max(value))
            });
        let margin = if min == max {
            max.abs().max(1e-100) * 0.05
        } else {
            0.0
        };
        (min - margin, max + margin)
    };
    let (xmin, xmax) = bounds(|p| p.0);
    let (ymin, ymax) = bounds(|p| p.1);
    if ![xmin, xmax, ymin, ymax].iter().all(|v| v.is_finite()) {
        help::label(ui, x_label);
        return;
    }
    let map = |x: f64, y: f64| {
        Pos2::new(
            rect.left() + rect.width() * ((x - xmin) / (xmax - xmin)) as f32,
            rect.bottom() - rect.height() * ((y - ymin) / (ymax - ymin)) as f32,
        )
    };
    painter.rect_filled(rect, 0.0, Color32::from_rgb(17, 23, 31));
    let font = egui::FontId::monospace(11.0);
    let grid = Stroke::new(1.0_f32, Color32::from_gray(57));
    for i in 0..=4 {
        let t = i as f64 / 4.0;
        let x = xmin + (xmax - xmin) * t;
        let y = ymin + (ymax - ymin) * t;
        painter.line_segment([map(x, ymin), map(x, ymax)], grid);
        painter.line_segment([map(xmin, y), map(xmax, y)], grid);
        painter.text(
            map(x, ymin) + egui::vec2(0.0, 4.0),
            egui::Align2::CENTER_TOP,
            format!("{x:.2e}"),
            font.clone(),
            Color32::LIGHT_GRAY,
        );
        painter.text(
            map(xmin, y) - egui::vec2(7.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            format!("{y:.2e}"),
            font.clone(),
            Color32::LIGHT_GRAY,
        );
    }
    for (_, color, data) in series {
        for segment in data
            .split(|p| !p.0.is_finite() || !p.1.is_finite())
            .filter(|s| !s.is_empty())
        {
            if let [(x, y)] = segment {
                painter.circle_filled(map(*x, *y), 2.0, *color);
            } else {
                painter.add(egui::Shape::line(
                    segment.iter().map(|&(x, y)| map(x, y)).collect(),
                    Stroke::new(2.0_f32, *color),
                ));
            }
        }
    }
    for &x in events.iter().filter(|x| (xmin..=xmax).contains(x)) {
        painter.line_segment([map(x, ymin), map(x, ymax)], Stroke::new(1.0_f32, GOLD));
    }
    if let Some(x) = marker.filter(|x| (xmin..=xmax).contains(x)) {
        painter.line_segment([map(x, ymin), map(x, ymax)], Stroke::new(1.5_f32, GREEN));
    }
    if let Some(pointer) = response.hover_pos().filter(|p| rect.contains(*p)) {
        let x = xmin + (xmax - xmin) * ((pointer.x - rect.left()) / rect.width()) as f64;
        let mut details = format!("{}  {x:.5e}", x_label.0);
        for (name, _, data) in series.iter().filter(|(name, _, _)| !name.is_empty()) {
            if let Some((sample_x, y)) = data
                .iter()
                .filter(|p| p.0.is_finite() && p.1.is_finite())
                .min_by(|a, b| (a.0 - x).abs().total_cmp(&(b.0 - x).abs()))
            {
                details.push_str(&format!("\n{name}  {y:.5e}  (at {sample_x:.5e})"));
            }
        }
        painter.line_segment(
            [
                Pos2::new(pointer.x, rect.top()),
                Pos2::new(pointer.x, rect.bottom()),
            ],
            Stroke::new(1.0_f32, Color32::LIGHT_GRAY),
        );
        response.on_hover_text(details);
    }
    help::label(ui, x_label);
    ui.horizontal_wrapped(|ui| {
        for (name, color, _) in series.iter().filter(|(name, _, _)| !name.is_empty()) {
            ui.colored_label(*color, *name);
        }
    });
    ui.add_space(8.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tab_renders_with_default_results() {
        let mut lab = Lab::new(Config::default().run().unwrap());
        lab.epochs = Some(
            Evolution {
                hubble: 0.01,
                duration: 100.0,
            }
            .solve(&lab.run),
        );
        let ctx = egui::Context::default();
        for view in [
            View::Embedding,
            View::Stress,
            View::Curvature,
            View::Passage,
            View::Stability,
            View::Evolution,
            View::Chronology,
            View::Profile,
            View::Timeline,
            View::Particles,
            View::Collapse,
            View::Conjecture,
            View::QuantumBudget,
        ] {
            lab.view = view;
            let output = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| lab.profiles(ui));
            });
            assert!(!output.shapes.is_empty());
        }
    }
    #[test]
    fn viewport_sources_render_with_default_inputs() {
        let mut lab = Lab::new(Config::default().run().unwrap());
        let ctx = egui::Context::default();
        for source in [
            ViewportSource::Geometry, ViewportSource::Expansion, ViewportSource::Radial,
            ViewportSource::Particles, ViewportSource::Collapse, ViewportSource::LinearMode,
            ViewportSource::Chronology,
        ] {
            lab.viewport_source = source;
            let output = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| lab.show_viewport(ui));
            });
            assert!(!output.shapes.is_empty());
        }
    }

}
