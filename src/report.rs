use crate::{Passage, Run};
use std::io::{self, Write};

impl Run {
    pub fn summary(&self) -> String {
        let throat = self.points[self.points.len() / 2];
        let end = self.points[self.points.len() - 1];
        let redshift = if self.builtin {
            format!("Redshift amplitude {:.6e}", self.config.redshift)
        } else {
            "Custom geometry".into()
        };
        let flare_out = if self.builtin {
            "−1".into()
        } else {
            format!("{:.6e}", self.flare_out_slope)
        };
        let mut report = format!(
            "Throat radius {:.6e} m  |  Endpoints ±{:.6e} m\n{redshift}  |  Launch {:.6e} c  |  Test separation {:.6e} m\n\nFlare-out satisfied (b′ = {flare_out}). Lapse is positive throughout.\nThroat energy density       {:>13.6e} J/m³\nThroat radial pressure      {:>13.6e} Pa\nThroat tangential pressure  {:>13.6e} Pa\nThroat radial NEC           {:>13.6e} Pa  (violated)\nThroat Kretschmann          {:>13.6e} m⁻⁴\nRadial null integral        {:>13.6e} J/m²  (finite segment)\nLight crossing              {:>13.6e} s  (coordinate time)\n",
            self.config.radius,
            end.l,
            self.config.beta,
            self.config.length,
            throat.rho,
            throat.pr,
            throat.pt,
            throat.nec(),
            throat.kretschmann,
            self.anec_segment,
            end.light_time,
        );
        match self.passage {
            Passage::Crosses => {
                let traveler = end.traveler.expect("crossing has a traveler");
                report.push_str(&format!(
                    "Traveler crossing           {:>13.6e} s  (coordinate time)\nTraveler elapsed            {:>13.6e} s  (proper time)\nPeak sampled tidal load     {:>13.6e} m/s²\n",
                    traveler.time, traveler.proper_time, self.peak_tide.unwrap()
                ));
            }
            Passage::Turns { l } => report.push_str(&format!(
                "Traveler turns before the throat at l = {l:.6e} m.\n"
            )),
            Passage::ThroatAsymptote => report.push_str(
                "Traveler is at the throat-energy threshold within floating-point precision.\n",
            ),
        }
        report.push_str(&format!(
            "\nRefinement ({} → {} intervals, absolute change)\nLight {:.3e} s  |  Null integral {:.3e} J/m²\n",
            self.config.steps, self.config.steps * 2, self.light_delta, self.anec_delta
        ));
        if let (Some(time), Some(proper)) = (self.time_delta, self.proper_delta) {
            report.push_str(&format!(
                "Traveler coordinate {:.3e} s  |  Proper {:.3e} s\n",
                time, proper
            ));
        }
        report.push_str("\nPhysical status\nMatter source unresolved. Dynamical stability and quantum bounds unevaluated.\nExterior mouth separation and time offset unspecified.");
        report
    }

    pub fn write_csv(&self, mut out: impl Write) -> io::Result<()> {
        writeln!(
            out,
            "l_m,r_m,z_m,lapse,rho_J_per_m3,pr_Pa,pt_Pa,radial_nec_Pa,ricci_per_m2,spatial_ricci_per_m2,kretschmann_per_m4,light_t_s,traveler_beta,traveler_t_s,traveler_tau_s,radial_tide_m_per_s2,lateral_tide_m_per_s2"
        )?;
        for p in &self.points {
            write!(
                out,
                "{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e}",
                p.l,
                p.r,
                p.z,
                p.lapse,
                p.rho,
                p.pr,
                p.pt,
                p.nec(),
                p.ricci,
                p.spatial_ricci,
                p.kretschmann,
                p.light_time
            )?;
            if let Some(t) = p.traveler {
                writeln!(
                    out,
                    ",{:.16e},{:.16e},{:.16e},{:.16e},{:.16e}",
                    t.beta, t.time, t.proper_time, t.radial_tide, t.lateral_tide
                )?;
            } else {
                writeln!(out, ",,,,,")?;
            }
        }
        out.flush()
    }
}
