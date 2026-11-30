use eframe::egui;
use thorne_lab::{
    quantum_budget::{Budget, MagneticBudget},
    units::{DisplayMode, Quantity},
};

pub(super) struct Workspace {
    magnetic: bool,
    coupling: f64,
    wavelength_nm: f64,
    diameter_nm: f64,
    gap_nm: f64,
    show_rate: bool,
    interval_s: String,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            magnetic: false,
            coupling: 0.3,
            wavelength_nm: 1064.0,
            diameter_nm: 1064.0,
            gap_nm: 100.0,
            show_rate: false,
            interval_s: "1".into(),
        }
    }
}

impl Workspace {
    pub(super) fn show(&mut self, ui: &mut egui::Ui, display: DisplayMode) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.magnetic, false, "Ellis and ideal plates");
            ui.selectable_value(&mut self.magnetic, true, "Magnetic Casimir");
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Throat diameter (nm)");
            ui.add(egui::DragValue::new(&mut self.diameter_nm));
            if !self.magnetic {
                ui.label("Ideal plate gap (nm)");
                ui.add(egui::DragValue::new(&mut self.gap_nm));
            }
        });
        if self.magnetic {
            self.show_magnetic(ui, display);
            return;
        }
        ui.checkbox(&mut self.show_rate, "Show hypothetical energy budget rate");
        let mut interval = None;
        if self.show_rate {
            ui.horizontal(|ui| {
                ui.label("Budget interval (s)");
                ui.text_edit_singleline(&mut self.interval_s);
            });
            match self.interval_s.trim().parse() {
                Ok(seconds) => interval = Some(seconds),
                Err(_) => {
                    ui.label("Enter a budget interval in seconds.");
                    return;
                }
            }
        }
        let budget = match Budget::calculate(self.diameter_nm * 1e-9, self.gap_nm * 1e-9, interval)
        {
            Ok(budget) => budget,
            Err(error) => {
                ui.label(error);
                return;
            }
        };
        let mut quantity = |label, unit: Quantity, value| {
            let (formatted, si) = unit.present(value, display);
            ui.label(format!("{label}  {formatted}")).on_hover_text(si);
        };
        quantity(
            "Ellis support energy (both ends)",
            Quantity::Energy,
            budget.support_energy_j,
        );
        quantity(
            "Throat radial NEC",
            Quantity::EnergyDensity,
            budget.throat_nec_j_m3,
        );
        quantity(
            "Ideal Casimir normal NEC",
            Quantity::EnergyDensity,
            budget.casimir_nec_j_m3,
        );
        if let Some(power) = budget.equivalent_power_w {
            quantity("Hypothetical energy budget rate", Quantity::Power, power);
        }
        ui.label(format!(
            "Formal stress-matching plate gap  {:.6e} m",
            budget.matching_gap_m
        ));
        ui.label(Budget::SCOPE);
    }
    fn show_magnetic(&mut self, ui: &mut egui::Ui, display: DisplayMode) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Gauge coupling");
            ui.add(egui::DragValue::new(&mut self.coupling).speed(0.01));
            ui.label("Photon wavelength (nm)");
            ui.add(egui::DragValue::new(&mut self.wavelength_nm));
        });
        let budget = match MagneticBudget::calculate(
            self.diameter_nm * 1e-9,
            self.coupling,
            self.wavelength_nm * 1e-9,
        ) {
            Ok(budget) => budget,
            Err(error) => {
                ui.label(error);
                return;
            }
        };
        for (label, energy) in [
            ("Pair reference rest energy", budget.pair_rest_energy_j),
            ("Throat binding energy", budget.binding_energy_j),
            ("Incident photon energy", budget.photon_energy_j),
        ] {
            let (formatted, si) = Quantity::Energy.present(energy, display);
            ui.label(format!("{label}  {formatted}")).on_hover_text(si);
        }
        ui.label(format!("Magnetic flux number  {:.6e}", budget.flux_quanta));
        ui.label(format!(
            "Interior light-travel time  {:.6e} s",
            budget.crossing_time_s
        ));
        ui.label(format!(
            "Photon energy / binding energy magnitude  {:.6e}",
            budget.photon_energy_j / budget.binding_energy_j.abs()
        ));
        ui.label(format!(
            "Wavelength at binding energy  {:.6e} m",
            budget.binding_energy_wavelength_m()
        ))
        .on_hover_text("Single-photon energy equals the binding energy magnitude. Beam transmission and loading require a separate calculation.");
        ui.label(MagneticBudget::SCOPE);
    }
}
