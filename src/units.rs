//! Display-only energy comparisons. Simulation and export values remain SI.

pub const DIESEL_J_PER_LITRE: f64 = 36_000_000.0;
pub const JERRYCAN_LITRES: f64 = 20.0;
pub const TANKER_LITRES: f64 = 30_000.0;
pub const JOULES_PER_RU: f64 = DIESEL_J_PER_LITRE * JERRYCAN_LITRES;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DisplayMode {
    #[default]
    Si,
    Scientific,
    Redneck,
}

impl DisplayMode {
    pub const CHOICES: [(Self, &'static str); 3] = [
        (Self::Si, "SI"),
        (Self::Scientific, "Scientific"),
        (Self::Redneck, "Redneck Units"),
    ];

    pub fn number(self, value: f64) -> String {
        if self != Self::Scientific && (value == 0.0 || (0.001..1e6).contains(&value.abs())) {
            format!("{value:.4}")
        } else {
            format!("{value:.6e}")
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quantity {
    Energy,
    Power,
    EnergyDensity,
}

impl Quantity {
    pub fn si_unit(self) -> &'static str {
        match self {
            Self::Energy => "J",
            Self::Power => "W",
            Self::EnergyDensity => "J/m³",
        }
    }

    pub fn present(self, si: f64, mode: DisplayMode) -> (String, String) {
        let original = format!("{si:.6e} {}", self.si_unit());
        if mode != DisplayMode::Redneck || !si.is_finite() {
            return (format!("{} {}", mode.number(si), self.si_unit()), original);
        }
        let cans = si / JOULES_PER_RU;
        let tanker = cans.abs() >= TANKER_LITRES / JERRYCAN_LITRES;
        let count = if tanker {
            si / (DIESEL_J_PER_LITRE * TANKER_LITRES)
        } else {
            cans
        };
        let container = if tanker { "tanker loads" } else { "jerrycans" };
        let (value, suffix) = match self {
            Self::Energy => (count, ""),
            Self::EnergyDensity => (count, "/m³"),
            Self::Power => readable_rate(count),
        };
        let reference = if tanker {
            "30,000 L tanker"
        } else {
            "20 L jerrycan"
        };
        let explanation = if si.is_sign_negative() {
            "The minus sign is physical in the model. The diesel comparison is mathematical and does not represent realizable negative fuel energy."
        } else {
            "This is a chemical-energy comparison, not a proposed fuel source."
        };
        (
            format!("{} {container}{suffix}", mode.number(value)),
            format!("Original SI: {original}\nReference: {reference} at 36 MJ/L. {explanation}"),
        )
    }
}

fn readable_rate(per_second: f64) -> (f64, &'static str) {
    for (seconds, name) in [
        (1.0, "/s"),
        (60.0, "/min"),
        (3600.0, "/h"),
        (86400.0, "/day"),
    ] {
        let rate = per_second * seconds;
        if rate.abs() >= 1.0 || seconds == 86400.0 || rate == 0.0 {
            return (rate, name);
        }
    }
    unreachable!("the day interval is the final scale")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions_preserve_dimensions_and_sign() {
        let ru = DisplayMode::Redneck;
        assert_eq!(JOULES_PER_RU, 720_000_000.0);
        assert_eq!(
            Quantity::Energy.present(JOULES_PER_RU, ru).0,
            "1.0000 jerrycans"
        );
        assert_eq!(
            Quantity::Power.present(JOULES_PER_RU / 60.0, ru).0,
            "1.0000 jerrycans/min"
        );
        assert_eq!(
            Quantity::Power.present(JOULES_PER_RU / 86400.0, ru).0,
            "1.0000 jerrycans/day"
        );
        let (value, tooltip) = Quantity::EnergyDensity.present(-JOULES_PER_RU, ru);
        assert_eq!(value, "-1.0000 jerrycans/m³");
        assert!(tooltip.contains("mathematical"));
        assert!(tooltip.contains("-7.200000e8 J/m³"));
        assert!(
            Quantity::Energy
                .present(f64::MAX, ru)
                .0
                .contains("e296 tanker loads")
        );
        assert_eq!(
            Quantity::Power.present(JOULES_PER_RU * 1500.0, ru).0,
            "1.0000 tanker loads/s"
        );
    }
}
