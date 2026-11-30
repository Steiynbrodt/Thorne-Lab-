//! Interactive 3D canvas for immutable static or expansion state.

use eframe::egui::{self, Color32, Stroke, Vec2};
use thorne_lab::{Run, replay::Snapshot};

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Field {
    #[default]
    Density,
    Curvature,
    GhostScalar,
}

impl Field {
    fn label(self) -> &'static str {
        match self {
            Self::Density => "Energy density [J/m³]",
            Self::Curvature => "Spatial Ricci [m⁻²]",
            Self::GhostScalar => "Normalized ghost scalar",
        }
    }
}

pub enum Scene<'a> {
    Static(&'a Run),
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
            Self::Static(run) => run.config.radius,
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
            Self::Static(run) => run.config.extent,
            Self::Expansion { extent, .. } => *extent,
        }
    }

    fn field(&self, field: Field, x: f64, initial: bool) -> f64 {
        match self {
            Self::Static(run) => {
                let grid = (run.points.len() - 1) as f64;
                let index = ((x / run.config.extent + 1.0) * 0.5 * grid).round() as usize;
                let point = &run.points[index.min(run.points.len() - 1)];
                match field {
                    Field::Density => point.rho,
                    Field::Curvature => point.spatial_ricci,
                    Field::GhostScalar => 0.0,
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
            ui.selectable_value(&mut self.field, Field::Density, "Density");
            ui.selectable_value(&mut self.field, Field::Curvature, "Spatial curvature");
            if matches!(&scene, Scene::Expansion { .. }) {
                ui.selectable_value(&mut self.field, Field::GhostScalar, "Ghost scalar");
            }
        });
        let field = if matches!(&scene, Scene::Static(_)) && self.field == Field::GhostScalar {
            Field::Density
        } else {
            self.field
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
        let normalized = current / (reference * extent.hypot(1.0));
        let project = |x: f64, phi: f64| {
            let r = (normalized * x.hypot(1.0)) as f32;
            let z = (normalized * x.asinh()) as f32;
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
        let (min, max) = field_values.iter().fold(
            (f64::INFINITY, f64::NEG_INFINITY),
            |(lo, hi), &(_, value)| (lo.min(value), hi.max(value)),
        );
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
