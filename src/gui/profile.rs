use super::help;
use eframe::egui::{self, Color32};
use thorne_lab::{
    Passage, Point, Run,
    units::{DisplayMode, Quantity},
};

#[derive(PartialEq, Eq, Clone, Copy, Default)]
enum Group {
    #[default]
    Geometry,
    Stress,
    Curvature,
    Passage,
}

#[derive(Default)]
pub struct Inspector {
    index: usize,
    group: Group,
}

impl Inspector {
    pub fn reset(&mut self, run: &Run) {
        self.index = run.points.len() / 2;
    }

    pub fn show(&mut self, ui: &mut egui::Ui, run: &Run, display: DisplayMode) {
        ui.heading("Radial profile");
        let points = &run.points;
        let last = points.len() - 1;
        let throat = points.len() / 2;
        self.index = self.index.min(last);
        ui.horizontal_wrapped(|ui| {
            if ui.button("Start side").clicked() {
                self.index = 0;
            }
            if ui.button("Throat").clicked() {
                self.index = throat;
            }
            if ui.button("Far side").clicked() {
                self.index = last;
            }
            if ui
                .add_enabled(self.index > 0, egui::Button::new("← Previous"))
                .clicked()
            {
                self.index -= 1;
            }
            if ui
                .add_enabled(self.index < last, egui::Button::new("Next →"))
                .clicked()
            {
                self.index += 1;
            }
        });
        ui.horizontal_wrapped(|ui| {
            let mut sample = self.index + 1;
            if ui.add(egui::Slider::new(&mut sample, 1..=points.len()).text("Sample")).changed() {
                self.index = sample - 1;
            }
            ui.label(format!("of {}", points.len()));
            let mut distance = points[self.index].l;
            if ui.add(egui::DragValue::new(&mut distance).speed(run.config.radius / 100.0).suffix(" m").prefix("l = ")).changed()
                && let Some(index) = nearest(points, distance) {
                self.index = index;
            }
            help::button(ui, "Sample numbers start at 1. Enter signed proper radial distance in metres to jump to the nearest stored sample. Negative distances are on the launch side, and zero is the throat.");
        });
        let point = points[self.index];
        let location = match self.index {
            0 => "Launch endpoint",
            index if index == throat => "Throat",
            index if index == last => "Far endpoint",
            index if index < throat => "Launch side",
            _ => "Far side",
        };
        ui.label(format!(
            "{location} · l = {} m · r = {} m",
            display.number(point.l),
            display.number(point.r)
        ));
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for (group, title) in [
                (Group::Geometry, "Geometry"),
                (Group::Stress, "Stress-energy"),
                (Group::Curvature, "Curvature"),
                (Group::Passage, "Light and traveler"),
            ] {
                ui.selectable_value(&mut self.group, group, title);
            }
        });

        let t = point.traveler;
        let geometry = [
            (help::PROPER_DISTANCE, Some(point.l)),
            (help::AREAL_RADIUS, Some(point.r)),
            (help::EMBEDDING, Some(point.z)),
            (help::LAPSE, Some(point.lapse)),
        ];
        let stress = [
            (help::ENERGY_DENSITY, Some(point.rho)),
            (help::RADIAL_PRESSURE, Some(point.pr)),
            (help::TANGENTIAL_PRESSURE, Some(point.pt)),
            (help::NEC, Some(point.nec())),
        ];
        let curvature = [
            (help::RICCI, Some(point.ricci)),
            (help::SPATIAL_RICCI, Some(point.spatial_ricci)),
            (help::KRETSCHMANN, Some(point.kretschmann)),
        ];
        let passage = [
            (help::LIGHT_TIME, Some(point.light_time)),
            (help::LOCAL_SPEED, t.map(|t| t.beta)),
            (help::TRAVELER_TIME, t.map(|t| t.time)),
            (help::TRAVELER_PROPER, t.map(|t| t.proper_time)),
            (help::RADIAL_TIDE, t.map(|t| t.radial_tide)),
            (help::LATERAL_TIDE, t.map(|t| t.lateral_tide)),
        ];
        let rows: &[_] = match self.group {
            Group::Geometry => &geometry,
            Group::Stress => &stress,
            Group::Curvature => &curvature,
            Group::Passage => &passage,
        };
        if self.group == Group::Passage {
            match run.passage {
                Passage::Turns { l } => {
                    ui.label(format!("The traveler turns at l = {} m. This profile contains the complete light path and no traveler through-crossing.", display.number(l)));
                }
                Passage::ThroatAsymptote => {
                    ui.label("The launched traveler is at the throat-energy threshold within numerical precision. Light can cross.");
                }
                Passage::Crosses => {}
            }
        }
        egui::Grid::new(("radial quantities", self.group as u8))
            .num_columns(3)
            .min_col_width(0.0)
            .spacing([12.0, 7.0])
            .striped(true)
            .show(ui, |ui| {
                for &((name, explanation), value) in rows {
                    let label = if name == help::ENERGY_DENSITY.0 && display == DisplayMode::Redneck
                    {
                        "Energy density ρ"
                    } else {
                        name
                    };
                    ui.label(label);
                    match value {
                        Some(value)
                            if name == help::ENERGY_DENSITY.0
                                && display == DisplayMode::Redneck =>
                        {
                            let (text, original_si) =
                                Quantity::EnergyDensity.present(value, display);
                            ui.monospace(text).on_hover_text(original_si);
                        }
                        Some(value) => {
                            ui.monospace(display.number(value));
                        }
                        None => {
                            ui.weak("Unavailable");
                        }
                    }
                    help::button(ui, explanation);
                    ui.end_row();
                }
            });
        if self.group == Group::Stress && point.nec() < 0.0 {
            ui.colored_label(
                Color32::LIGHT_RED,
                "Radial null energy condition violated at this sample.",
            );
        }
    }
}

fn nearest(points: &[Point], distance: f64) -> Option<usize> {
    if points.is_empty() || !distance.is_finite() {
        return None;
    }
    let right = points.partition_point(|point| point.l < distance);
    match right {
        0 => Some(0),
        right if right == points.len() => Some(right - 1),
        right if (points[right - 1].l - distance).abs() <= (points[right].l - distance).abs() => {
            Some(right - 1)
        }
        right => Some(right),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use thorne_lab::Config;

    #[test]
    fn distance_navigation_selects_the_nearest_sample() {
        let run = Config::default().run().unwrap();
        let points = &run.points;
        let throat = points.len() / 2;
        assert_eq!(nearest(points, 0.0), Some(throat));
        assert_eq!(nearest(points, points[throat + 1].l * 0.25), Some(throat));
        assert_eq!(
            nearest(points, points[throat + 1].l * 0.75),
            Some(throat + 1)
        );
        assert_eq!(nearest(points, -1e30), Some(0));
        assert_eq!(nearest(points, 1e30), Some(points.len() - 1));
        assert_eq!(nearest(points, f64::NAN), None);
    }

    #[test]
    fn narrow_profile_renders_all_groups_for_a_turning_trajectory() {
        let run = Config {
            redshift: 0.25,
            ..Config::default()
        }
        .run()
        .unwrap();
        let mut profile = Inspector::default();
        profile.reset(&run);
        let ctx = egui::Context::default();
        for group in [
            Group::Geometry,
            Group::Stress,
            Group::Curvature,
            Group::Passage,
        ] {
            profile.group = group;
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(400.0, 650.0),
                    )),
                    ..egui::RawInput::default()
                },
                |ctx| {
                    egui::CentralPanel::default()
                        .show(ctx, |ui| profile.show(ui, &run, DisplayMode::Redneck));
                },
            );
            assert!(!output.shapes.is_empty());
        }
    }
}
