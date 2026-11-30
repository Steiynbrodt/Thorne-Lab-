use super::{
    BLUE, GREEN, chart, chart_marked,
    viewport::{Canvas, Scene},
};
use eframe::egui;
use std::time::{Duration, Instant};
use thorne_lab::{Run, linear_mode::Mode, timeline::Timeline};

pub struct Workspace {
    result: Option<Result<Mode, String>>,
    initial: f64,
    cap: f64,
    clock: Timeline,
    wall: Instant,
    canvas: Canvas,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            result: None,
            initial: 1e-6,
            cap: 0.01,
            clock: Timeline::new(),
            wall: Instant::now(),
            canvas: Canvas::default(),
        }
    }
}

impl Workspace {
    pub fn reset(&mut self) {
        self.result = None;
        self.pause();
    }
    pub fn pause(&mut self) {
        self.clock.playing = false;
    }

    pub fn show(&mut self, ui: &mut egui::Ui, run: &Run) {
        self.show_mode(ui, run, false);
    }

    pub fn viewport(&mut self, ui: &mut egui::Ui, run: &Run) {
        self.show_mode(ui, run, true);
    }

    fn show_mode(&mut self, ui: &mut egui::Ui, run: &Run, in_viewport: bool) {
        ui.separator();
        if ui.button("Compute regular radial mode").clicked() {
            self.result = Some(Mode::solve(run));
            self.clock = Timeline::new();
        }
        let Some(result) = &self.result else {
            return;
        };
        let mode = match result {
            Ok(mode) => mode,
            Err(error) => {
                ui.label(error);
                return;
            }
        };
        ui.label("One mode of the linearized Einstein–ghost-scalar system. The amplitude is normalized to the eigenfunction's value at the throat. The cap is a chosen demonstration limit; it does not establish a physical nonlinear threshold.");
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::DragValue::new(&mut self.initial)
                    .speed(1e-7)
                    .prefix("Initial amplitude ")
                    .max_decimals(12),
            );
            ui.add(
                egui::DragValue::new(&mut self.cap)
                    .speed(0.001)
                    .prefix("Amplitude cap "),
            );
        });
        let Some(duration) = mode.duration(self.initial, self.cap) else {
            ui.label("Require 0 < |initial amplitude| < amplitude cap ≤ 0.1.");
            return;
        };
        let now = Instant::now();
        self.clock
            .advance(now.duration_since(self.wall).as_secs_f64(), 257);
        self.wall = now;
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(if self.clock.playing {
                    "Pause"
                } else {
                    "Play linear mode"
                })
                .clicked()
            {
                self.clock.playing = !self.clock.playing;
                if self.clock.selected == 256 && self.clock.playing {
                    self.clock.seek(0, 257);
                }
            }
            let mut sample = self.clock.selected;
            if ui
                .add(egui::Slider::new(&mut sample, 0..=256).text("Linear-mode sample"))
                .changed()
            {
                self.clock.seek(sample, 257);
                self.clock.playing = false;
            }
        });
        if self.clock.playing {
            ui.ctx().request_repaint_after(Duration::from_millis(33));
        }
        let time = duration * self.clock.selected as f64 / 256.0;
        let amplitude = mode.amplitude(self.initial, time);
        if in_viewport {
            self.canvas.show(
                ui,
                Scene::Linear {
                    run,
                    samples: &mode.points,
                    amplitude,
                    cap: self.cap,
                    time_s: time,
                },
            );
            return;
        }
        ui.label(format!("Ultrastatic coordinate t = {time:.8e} s · throat mode amplitude {amplitude:.6e} · e-fold {:.6e} s", 1.0 / mode.growth_per_s));
        chart(
            ui,
            (
                "Proper radial x [r₀]",
                "Static proper radial distance divided by r₀.",
            ),
            (
                "Perturbation master field",
                "Dimensionless linear perturbation. The spatial geometry remains fixed in this view.",
            ),
            &[(
                "Normalized eigenfunction",
                BLUE,
                mode.points.iter().step_by(4).copied().collect(),
            )],
        );
        chart(
            ui,
            (
                "Proper radial x [r₀]",
                "Static proper radial distance divided by r₀.",
            ),
            (
                "Amplitude × eigenfunction",
                "Linear mode evaluated at the selected coordinate time.",
            ),
            &[
                (
                    "Animated perturbation",
                    GREEN,
                    mode.points
                        .iter()
                        .step_by(4)
                        .map(|&(x, y)| (x, y * amplitude))
                        .collect(),
                ),
                (
                    "Fixed amplitude cap",
                    egui::Color32::TRANSPARENT,
                    vec![(-32.0, -self.cap), (32.0, self.cap)],
                ),
            ],
        );
        chart_marked(
            ui,
            (
                "Ultrastatic coordinate t [s]",
                "Coordinate time equals proper time of static observers in this ultrastatic case.",
            ),
            (
                "Throat amplitude",
                "Signed dimensionless linear mode amplitude.",
            ),
            &[(
                "Amplitude",
                GREEN,
                (0..=256)
                    .map(|i| {
                        let t = duration * i as f64 / 256.0;
                        (t, mode.amplitude(self.initial, t))
                    })
                    .collect(),
            )],
            Some(time),
        );
    }
}
