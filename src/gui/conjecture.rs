use super::{BLUE, GOLD, GREEN, chart, chart_with_events};
use eframe::egui;
use std::time::{Duration, Instant};
use thorne_lab::{
    Run,
    causal::{Legs, Sweep},
    timeline::Timeline,
    units::{DisplayMode, Quantity},
};

pub struct Workspace {
    sweep: Sweep,
    distance: f64,
    clock: Timeline,
    wall: Instant,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            sweep: Sweep {
                from: 0.0,
                to: 2.0,
                duration: 2.0,
            },
            distance: thorne_lab::C,
            clock: Timeline::new(),
            wall: Instant::now(),
        }
    }
}

impl Workspace {
    pub fn pause(&mut self) {
        self.clock.playing = false;
    }

    pub fn show(&mut self, ui: &mut egui::Ui, run: &Run, units: DisplayMode) {
        ui.heading("Conjecture Laboratory");
        ui.label("Each diagnostic applies to a stated model. The conjectures remain unresolved.");
        let throat = run.points[run.points.len() / 2];
        ui.collapsing("Stability and matter-induced perturbations", |ui| {
            ui.label("The Stability tab tests the spherical Ellis ghost-scalar eigenmode. The Collapse Laboratory constructs constrained data and evolves the compact perturbation in a short-time pilot. Interacting particle streams and other matter sources are outside these models.");
        });
        ui.collapsing("Energy conditions and traversability", |ui| {
            let (density, tip) = Quantity::EnergyDensity.present(throat.rho, units);
            ui.label(format!("Required throat energy density: {density}")).on_hover_text(tip);
            ui.label(format!("Radial NEC at the throat: {:.6e} Pa. Passage: {:?}. Peak sampled tide: {}.",
                throat.nec(), run.passage, run.peak_tide.map_or_else(|| "unavailable".into(), |v| format!("{v:.5e} m/s²"))));
            ui.label("These are static classical diagnostics for the selected geometry. Matter availability and quantum energy inequalities are unresolved.");
        });
        ui.separator();
        ui.heading("Prescribed chronology sweep");
        ui.label("Hypothesis: the prescribed time transfer outweighs both light-travel legs. The static interior and exterior return path are held fixed. The offset is imposed as a function of launch time. This is a kinematic experiment; formation, junction stress, and semiclassical backreaction are unevaluated.");
        ui.horizontal_wrapped(|ui| {
            edit(ui, "Initial offset [s]", &mut self.sweep.from);
            edit(ui, "Final offset [s]", &mut self.sweep.to);
            edit(ui, "Launch interval [s]", &mut self.sweep.duration);
            edit(ui, "Exterior distance [m]", &mut self.distance);
        });
        let legs = match self
            .sweep
            .validate()
            .and_then(|()| Legs::new(run, self.distance))
        {
            Ok(legs) => legs,
            Err(error) => {
                ui.label(error);
                return;
            }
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
                    "Play sweep"
                })
                .clicked()
            {
                self.clock.playing = !self.clock.playing;
                if self.clock.playing && self.clock.selected == 256 {
                    self.clock.seek(0, 257);
                }
            }
            let mut sample = self.clock.selected;
            if ui
                .add(egui::Slider::new(&mut sample, 0..=256).text("Launch schedule"))
                .changed()
            {
                self.clock.seek(sample, 257);
                self.clock.playing = false;
            }
            ui.checkbox(&mut self.clock.loop_playback, "Loop");
        });
        if self.clock.playing {
            ui.ctx().request_repaint_after(Duration::from_millis(33));
        }
        let t = self.sweep.duration * (self.clock.selected as f64 + self.clock.fraction()) / 256.0;
        let offset = self.sweep.offset(t);
        let path = legs.route(t, offset);
        ui.label(format!("Exterior launch clock {t:.6e} s · prescribed offset {offset:+.6e} s · loop margin {:+.6e} s", path.margin));
        let band = legs.resolution_s + 8.0 * f64::EPSILON * offset.abs().max(legs.threshold());
        if path.margin.abs() <= band {
            ui.label("At the modeled causal threshold within the light-integral resolution.");
        } else if path.margin < 0.0 {
            ui.label("Return precedes launch in the prescribed model.");
        }
        let events = self.sweep.threshold_times(legs);
        for &event in &events {
            if ui
                .link(format!("Threshold at exterior launch clock {event:.6e} s"))
                .clicked()
            {
                self.clock
                    .seek_between(256.0 * event / self.sweep.duration, 257);
                self.clock.playing = false;
                ui.ctx().request_repaint();
            }
        }
        chart_with_events(
            ui,
            (
                "Exterior launch time [s]",
                "A sequence of modeled launches, in the synchronized exterior coordinate.",
            ),
            (
                "Offset / margin [s]",
                "Each series uses exterior-clock seconds.",
            ),
            &[
                (
                    "Prescribed offset",
                    BLUE,
                    (0..=256)
                        .map(|i| {
                            let t = i as f64 / 256.0 * self.sweep.duration;
                            (t, self.sweep.offset(t))
                        })
                        .collect(),
                ),
                (
                    "Causal-loop margin",
                    GOLD,
                    (0..=256)
                        .map(|i| {
                            let t = i as f64 / 256.0 * self.sweep.duration;
                            (t, legs.threshold() - self.sweep.offset(t).abs())
                        })
                        .collect(),
                ),
            ],
            Some(t),
            &events,
        );
        let low = path.launch.min(path.receive).min(path.close);
        let high = path.launch.max(path.receive).max(path.close);
        chart(
            ui,
            (
                "Exterior position X/c [s]",
                "Exterior distance divided by c. The schematic inner transfer line only connects endpoint events.",
            ),
            (
                "Exterior coordinate time [s]",
                "The return leg propagates at c in the exterior. Its orientation reverses when the signed offset switches direction.",
            ),
            &[
                ("Mouth A worldline", BLUE, vec![(0.0, low), (0.0, high)]),
                (
                    "Mouth B worldline",
                    BLUE,
                    vec![(legs.exterior_s, low), (legs.exterior_s, high)],
                ),
                (
                    "Interior transfer endpoints",
                    GOLD,
                    vec![(path.from_x, path.launch), (path.to_x, path.receive)],
                ),
                (
                    "Exterior light return",
                    GREEN,
                    vec![(path.to_x, path.receive), (path.from_x, path.close)],
                ),
            ],
        );
    }
}

fn edit(ui: &mut egui::Ui, label: &str, value: &mut f64) {
    ui.add(
        egui::DragValue::new(value)
            .prefix(format!("{label} "))
            .speed(0.01),
    );
}
