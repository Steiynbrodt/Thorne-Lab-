//! Interactive 3D canvas for immutable static or expansion state.

use eframe::egui::{self, Color32, Stroke, Vec2};
use thorne_lab::{C, G, Run, collapse::evolution::Frame, replay::Snapshot};

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Field {
    #[default]
    Density,
    Curvature,
    GhostScalar,
    OrdinaryScalar,
    OrdinaryVelocity,
    LinearMode,
}

impl Field {
    fn label(self) -> &'static str {
        match self {
            Self::Density => "Energy density [J/m³]",
            Self::Curvature => "Spatial Ricci [m⁻²]",
            Self::GhostScalar => "Normalized ghost scalar",
            Self::OrdinaryScalar => "Ordinary scalar",
            Self::OrdinaryVelocity => "Ordinary scalar coordinate velocity",
            Self::LinearMode => "Linear perturbation master field",
        }
    }
}

pub enum Scene<'a> {
    Static(&'a Run),
    Radial {
        run: &'a Run,
        x: f64,
        time_s: f64,
    },
    Collapse {
        frame: &'a Frame,
        initial: &'a Frame,
        radius_m: f64,
        ray_x: Option<f64>,
    },
    Linear {
        run: &'a Run,
        samples: &'a [(f64, f64)],
        amplitude: f64,
        cap: f64,
        time_s: f64,
    },
    Expansion {
        current: Snapshot,
        initial: Snapshot,
        extent: f64,
        interpolated: bool,
    },
}

impl Scene<'_> {
    fn radius(&self, initial: bool) -> f64 {
        match self {
            Self::Static(run) | Self::Radial { run, .. } | Self::Linear { run, .. } => {
                run.config.radius
            }
            Self::Collapse {
                frame,
                initial: start,
                radius_m,
                ..
            } => {
                let frame = if initial { start } else { frame };
                frame
                    .minimum()
                    .map_or(*radius_m, |point| point.radius * radius_m)
            }
            Self::Expansion {
                current,
                initial: reference,
                ..
            } => {
                if initial {
                    reference.throat
                } else {
                    current.throat
                }
            }
        }
    }

    fn extent(&self) -> f64 {
        match self {
            Self::Static(run) | Self::Radial { run, .. } | Self::Linear { run, .. } => {
                run.config.extent
            }
            Self::Collapse { frame, .. } => frame.points.last().map_or(1.0, |p| p.x),
            Self::Expansion { extent, .. } => *extent,
        }
    }

    fn coordinates(&self, x: f64) -> (f64, f64) {
        if let Self::Collapse {
            frame, radius_m, ..
        } = self
        {
            let at = frame
                .points
                .partition_point(|p| p.x < x)
                .clamp(1, frame.points.len() - 1);
            let (left, right) = (&frame.points[at - 1], &frame.points[at]);
            let fraction = ((x - left.x) / (right.x - left.x)).clamp(0.0, 1.0);
            let r = left.radius + (right.radius - left.radius) * fraction;
            (r * radius_m, x * radius_m)
        } else {
            let radius = self.radius(false);
            (radius * x.hypot(1.0), radius * x.asinh())
        }
    }

    fn fields(&self) -> &'static [Field] {
        match self {
            Self::Static(_) | Self::Radial { .. } => &[Field::Density, Field::Curvature],
            Self::Expansion { .. } => &[Field::Density, Field::Curvature, Field::GhostScalar],
            Self::Collapse { .. } => &[
                Field::Density,
                Field::GhostScalar,
                Field::OrdinaryScalar,
                Field::OrdinaryVelocity,
            ],
            Self::Linear { .. } => &[Field::LinearMode],
        }
    }

    fn field(&self, field: Field, x: f64, initial: bool) -> f64 {
        match self {
            Self::Collapse {
                frame,
                initial: start,
                radius_m,
                ..
            } => {
                let frame = if initial { start } else { frame };
                let index = frame.points.partition_point(|point| point.x < x);
                let point = &frame.points[index.min(frame.points.len() - 1)];
                match field {
                    Field::Density => {
                        (point.rho_scaled + point.positive_rho_scaled) * C.powi(4)
                            / (8.0 * std::f64::consts::PI * G * radius_m.powi(2))
                    }
                    Field::GhostScalar => point.scalar,
                    Field::OrdinaryScalar => point.ordinary_scalar,
                    Field::OrdinaryVelocity => point.ordinary_scalar_t,
                    _ => 0.0,
                }
            }
            Self::Linear {
                samples,
                amplitude,
                cap,
                ..
            } => {
                let index = samples.partition_point(|(position, _)| *position < x);
                let value = samples[index.min(samples.len() - 1)].1;
                if initial {
                    value * cap
                } else {
                    value * amplitude
                }
            }
            Self::Static(run) | Self::Radial { run, .. } => {
                let grid = (run.points.len() - 1) as f64;
                let index = ((x / run.config.extent + 1.0) * 0.5 * grid).round() as usize;
                let point = &run.points[index.min(run.points.len() - 1)];
                match field {
                    Field::Density => point.rho,
                    Field::Curvature => point.spatial_ricci,
                    _ => 0.0,
                }
            }
            Self::Expansion {
                current,
                initial: reference,
                ..
            } => {
                let sample = if initial { reference } else { current }.spatial(x);
                match field {
                    Field::Density => sample.density,
                    Field::Curvature => sample.spatial_ricci,
                    Field::GhostScalar => sample.scalar,
                    _ => 0.0,
                }
            }
        }
    }
}

pub struct Canvas {
    yaw: f32,
    pitch: f32,
    zoom: f32,
    fit_radius_m: Option<f64>,
    pan: Vec2,
    perspective: bool,
    slice: bool,
    fixed_colors: bool,
    field: Field,
}

impl Default for Canvas {
    fn default() -> Self {
        Self {
            yaw: 0.4,
            pitch: 0.45,
            zoom: 1.0,
            fit_radius_m: None,
            pan: Vec2::ZERO,
            perspective: false,
            slice: false,
            fixed_colors: true,
            field: Field::Density,
        }
    }
}

impl Canvas {
    pub fn show(&mut self, ui: &mut egui::Ui, scene: Scene<'_>) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("Frame all").clicked() {
                self.zoom = 1.0;
                self.fit_radius_m = Some(scene.radius(false));
                self.pan = Vec2::ZERO;
            }
            if ui.button("Reset view").clicked() {
                self.yaw = 0.4;
                self.pitch = 0.45;
                self.zoom = 1.0;
                self.fit_radius_m = None;
                self.pan = Vec2::ZERO;
            }
            ui.checkbox(&mut self.perspective, "Perspective");
            ui.checkbox(&mut self.slice, "Meridian slice");
            ui.checkbox(&mut self.fixed_colors, "Fixed color scale");
            for &field in scene.fields() {
                ui.selectable_value(&mut self.field, field, field.label());
            }
        });
        let field = if scene.fields().contains(&self.field) {
            self.field
        } else {
            scene.fields()[0]
        };
        let (response, painter) = ui.allocate_painter(
            ui.available_size().max(egui::vec2(1.0, 1.0)),
            egui::Sense::drag(),
        );
        if response.dragged() {
            let change = ui.input(|i| i.pointer.delta());
            let pan = response.dragged_by(egui::PointerButton::Secondary)
                || ui.input(|i| i.modifiers.shift);
            if pan {
                self.pan += change;
            } else {
                self.yaw = (self.yaw + 0.008 * change.x).rem_euclid(std::f32::consts::TAU);
                self.pitch = (self.pitch + 0.008 * change.y).clamp(-1.52, 1.52);
            }
        }
        if response.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            self.zoom = (self.zoom * (scroll * 0.005).exp()).clamp(0.08, 100.0);
        }
        let rect = response.rect;
        let painter = painter.with_clip_rect(rect);
        painter.rect_filled(rect, 0, Color32::from_rgb(19, 24, 32));
        let extent = scene.extent();
        let current = scene.radius(false);
        let reference = self.fit_radius_m.unwrap_or_else(|| scene.radius(true));
        let metres_per_point = reference * extent.hypot(1.0)
            / f64::from(rect.width().min(rect.height()).max(1.0) * 0.37 * self.zoom);
        let center = rect.center() + self.pan;
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        // Scene axes are Euclidean embedding axes. Orthographic projection preserves the scale.
        let screen = |[x, y, z]: [f32; 3], perspective: bool| {
            let horizontal = cy * x - sy * y;
            let depth = sy * x + cy * y;
            let vertical = cp * z - sp * depth;
            let depth = cp * depth + sp * z;
            let factor = if perspective {
                3.0 / (3.0 + depth).max(0.3)
            } else {
                1.0
            };
            egui::vec2(horizontal, -vertical) * factor
        };
        let fit = rect.width().min(rect.height()).max(1.0) * 0.37 * self.zoom;
        let normalization = reference * extent.hypot(1.0);
        let project = |x: f64, phi: f64| {
            let (r, z) = scene.coordinates(x);
            let r = (r / normalization) as f32;
            let z = (z / normalization) as f32;
            center
                + fit
                    * screen(
                        [r * phi.cos() as f32, r * phi.sin() as f32, z],
                        self.perspective,
                    )
        };
        let field_values: Vec<_> = (0..=64)
            .map(|i| {
                let x = extent * (i as f64 / 32.0 - 1.0);
                (
                    scene.field(field, x, false),
                    scene.field(field, x, self.fixed_colors),
                )
            })
            .collect();
        let (mut min, mut max) = field_values.iter().fold(
            (f64::INFINITY, f64::NEG_INFINITY),
            |(lo, hi), &(_, value)| (lo.min(value), hi.max(value)),
        );
        if min == max {
            (min, max) = field_values.iter().fold(
                (f64::INFINITY, f64::NEG_INFINITY),
                |(lo, hi), &(value, _)| (lo.min(value), hi.max(value)),
            );
        }
        let color = |i: usize| {
            let t = if max > min {
                ((field_values[i].0 - min) / (max - min)).clamp(0.0, 1.0)
            } else {
                0.5
            };
            Color32::from_rgb(
                (55.0 + 200.0 * t) as u8,
                (115.0 + 55.0 * t) as u8,
                (245.0 - 190.0 * t) as u8,
            )
        };
        let angles = if self.slice { 2 } else { 24 };
        for j in 0..angles {
            let phi = std::f64::consts::TAU * j as f64 / angles as f64;
            for i in 0..64 {
                let x = extent * (i as f64 / 32.0 - 1.0);
                painter.line_segment(
                    [project(x, phi), project(x + extent / 32.0, phi)],
                    Stroke::new(1.0_f32, color(i)),
                );
            }
        }
        if !self.slice {
            for i in (0..=64).step_by(4) {
                let x = extent * (i as f64 / 32.0 - 1.0);
                painter.add(egui::Shape::line(
                    (0..=64)
                        .map(|j| project(x, std::f64::consts::TAU * j as f64 / 64.0))
                        .collect(),
                    Stroke::new(if i == 32 { 2.0_f32 } else { 1.0_f32 }, color(i)),
                ));
            }
        }
        let ray_x = match &scene {
            Scene::Radial { x, .. } => Some(*x),
            Scene::Collapse { ray_x, .. } => *ray_x,
            _ => None,
        };
        if let Some(x) = ray_x {
            painter.circle_filled(project(x, 0.0), 5.0, Color32::WHITE);
        }
        let font = egui::FontId::monospace(11.0);
        let origin = rect.right_top() + egui::vec2(-38.0, 38.0);
        for (axis, unit, color) in [
            ("X", [1.0, 0.0, 0.0], Color32::LIGHT_RED),
            ("Y", [0.0, 1.0, 0.0], Color32::LIGHT_GREEN),
            ("Z", [0.0, 0.0, 1.0], Color32::LIGHT_BLUE),
        ] {
            let tip = origin + screen(unit, false) * 19.0;
            painter.line_segment([origin, tip], Stroke::new(1.5_f32, color));
            painter.text(tip, egui::Align2::CENTER_CENTER, axis, font.clone(), color);
        }
        let time = match scene {
            Scene::Static(_) => "Static spatial slice · no evolution clock".into(),
            Scene::Radial { time_s, .. } => {
                format!("Radial passage · coordinate t = {time_s:.7e} s")
            }
            Scene::Collapse {
                frame, radius_m, ..
            } => format!(
                "Conformal t = {:.7e} s · axial coordinate schematic",
                frame.time * radius_m / C,
            ),
            Scene::Linear {
                time_s, amplitude, ..
            } => format!(
                "Ultrastatic t = {time_s:.7e} s · mode amplitude {amplitude:.3e} · fixed geometry",
            ),
            Scene::Expansion {
                current,
                interpolated,
                ..
            } => format!(
                "Cosmic coordinate t = {:.7e} s · {}",
                current.time,
                if interpolated {
                    "analytical visualization frame"
                } else {
                    "stored or calculated sample"
                }
            ),
        };
        let scale = if self.perspective {
            "Perspective".into()
        } else {
            format!("Orthographic · {metres_per_point:.3e} m/point")
        };
        painter.text(
            rect.left_top() + egui::vec2(10.0, 10.0),
            egui::Align2::LEFT_TOP,
            format!("{time}\nThroat {current:.6e} m  ·  {scale}"),
            font.clone(),
            Color32::WHITE,
        );
        painter.text(rect.left_bottom() + egui::vec2(10.0, -10.0), egui::Align2::LEFT_BOTTOM,
            format!("{} · blue {min:.3e} → amber {max:.3e}\nDrag to orbit · Shift-drag or right drag to pan · Scroll to zoom", field.label()),
            font, Color32::LIGHT_GRAY);
    }
}

pub struct RadialPlayback {
    canvas: Canvas,
    clock: thorne_lab::timeline::Timeline,
    wall: Option<std::time::Instant>,
    massive: bool,
}

impl Default for RadialPlayback {
    fn default() -> Self {
        Self {
            canvas: Canvas::default(),
            clock: thorne_lab::timeline::Timeline::new(),
            wall: None,
            massive: false,
        }
    }
}

impl RadialPlayback {
    pub fn pause(&mut self) {
        self.clock.playing = false;
    }

    pub fn show(&mut self, ui: &mut egui::Ui, run: &Run) {
        let crosses = matches!(run.passage, thorne_lab::Passage::Crosses)
            && run.points.last().is_some_and(|p| p.traveler.is_some());
        if !crosses {
            self.massive = false;
        }
        let now = std::time::Instant::now();
        if let Some(previous) = self.wall.replace(now) {
            self.clock
                .advance(now.duration_since(previous).as_secs_f64(), 257);
        }
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.massive, false, "Light ray");
            ui.add_enabled_ui(crosses, |ui| {
                ui.selectable_value(&mut self.massive, true, "Massive crossing");
            });
            if ui
                .button(if self.clock.playing { "Pause" } else { "Play" })
                .clicked()
            {
                self.clock.playing = !self.clock.playing;
                if self.clock.playing && self.clock.selected == 256 {
                    self.clock.seek(0, 257);
                }
            }
            let mut selected = self.clock.selected;
            if ui
                .add(egui::Slider::new(&mut selected, 0..=256).text("Transit sample"))
                .changed()
            {
                self.clock.seek(selected, 257);
                self.pause();
            }
        });
        if !crosses {
            ui.label("Use Particle trajectories to view a reflected probe.");
        }
        if self.clock.playing {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(33));
        }
        let travel_time = |p: &thorne_lab::Point| {
            if self.massive {
                p.traveler.map_or(p.light_time, |probe| probe.time)
            } else {
                p.light_time
            }
        };
        let duration = travel_time(run.points.last().unwrap());
        let time_s = duration * (self.clock.selected as f64 + self.clock.fraction()) / 256.0;
        let index = run
            .points
            .partition_point(|p| travel_time(p) < time_s)
            .clamp(1, run.points.len() - 1);
        let (left, right) = (&run.points[index - 1], &run.points[index]);
        let weight = ((time_s - travel_time(left)) / (travel_time(right) - travel_time(left)))
            .clamp(0.0, 1.0);
        let x = (left.l + weight * (right.l - left.l)) / run.config.radius;
        self.canvas.show(ui, Scene::Radial { run, x, time_s });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;
    use thorne_lab::collapse::{
        InitialData,
        evolution::{self, PositivePulse, PulseMode, Settings},
    };

    #[test]
    fn collapse_canvas_uses_the_selected_evolving_slice() {
        let run = evolution::solve_with_disturbance(
            InitialData {
                amplitude: 0.0,
                width: 2.0,
                extent: 8.0,
                intervals: 512,
            },
            Settings::default(),
            Some((
                PositivePulse {
                    amplitude: 0.04,
                    center: 0.0,
                    width: 0.9,
                },
                PulseMode::Kinetic,
            )),
            &AtomicBool::new(false),
            |_| {},
        )
        .unwrap();
        let initial = &run.frames[0];
        let final_frame = run.frames.last().unwrap();
        let scene = |frame| Scene::Collapse {
            frame,
            initial,
            radius_m: 1.0,
            ray_x: None,
        };
        assert_ne!(
            scene(initial).coordinates(0.0),
            scene(final_frame).coordinates(0.0)
        );
        assert_ne!(
            scene(initial).field(Field::OrdinaryScalar, 0.0, false),
            scene(final_frame).field(Field::OrdinaryScalar, 0.0, false),
        );
        let ctx = egui::Context::default();
        let mut canvas = Canvas::default();
        for frame in [initial, final_frame] {
            let output = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| canvas.show(ui, scene(frame)));
            });
            assert!(!output.shapes.is_empty());
        }
    }
}
