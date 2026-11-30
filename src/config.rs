use crate::{
    Run,
    geometry::{EllisShape, StaticGeometry},
    radial,
};

#[derive(Clone, Copy, Debug, clap::Args)]
pub struct Config {
    /// Throat radius in metres
    #[arg(long, default_value_t = 100_000.0)]
    pub radius: f64,
    /// Endpoint proper distance from the throat in throat radii
    #[arg(long, default_value_t = 5.0)]
    pub extent: f64,
    /// Redshift amplitude a in Phi = a r0/r
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    pub redshift: f64,
    /// Inward launch speed as a fraction of c
    #[arg(long, default_value_t = 0.01)]
    pub beta: f64,
    /// Separation for the linear tidal estimate in metres
    #[arg(long, default_value_t = 2.0)]
    pub length: f64,
    /// Even number of coarse intervals. Integrals also run at twice this resolution
    #[arg(long, default_value_t = 512)]
    pub steps: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            radius: 100_000.0,
            extent: 5.0,
            redshift: 0.0,
            beta: 0.01,
            length: 2.0,
            steps: 512,
        }
    }
}

impl Config {
    fn validate(self, builtin: bool) -> Result<(), String> {
        for (value, min, max, field) in [
            (self.radius, 1e-12, 1e20, "radius"),
            (self.extent, 0.01, 100.0, "extent"),
            (self.beta, 1e-7, 0.999999, "beta"),
            (self.length, 0.0, 1e12, "length"),
        ] {
            if !(min..=max).contains(&value) {
                return Err(format!("{field} must be finite and in [{min}, {max}]"));
            }
        }
        if builtin && !(-5.0..=5.0).contains(&self.redshift) {
            return Err("redshift must be finite and in [-5, 5]".into());
        }
        if !(32..=65_536).contains(&self.steps) || !self.steps.is_multiple_of(2) {
            return Err("steps must be even and in [32, 65536]".into());
        }
        Ok(())
    }

    /// Run the built-in Morris–Thorne model using all scenario parameters.
    pub fn run(self) -> Result<Run, String> {
        self.validate(true)?;
        radial::solve(self, &EllisShape::new(self.redshift), true)
    }

    /// Run a custom model using the same probe, sampling, and length scale.
    /// The built-in redshift parameter is ignored. The geometry supplies its own redshift.
    pub fn run_with_geometry(self, geometry: &impl StaticGeometry) -> Result<Run, String> {
        self.validate(false)?;
        radial::solve(self, geometry, false)
    }
}
