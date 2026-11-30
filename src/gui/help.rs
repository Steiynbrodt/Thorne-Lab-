use eframe::egui;

pub type Label = (&'static str, &'static str);

pub const SCENARIO: [Label; 6] = [
    (
        "Throat radius r₀ [m]",
        "Enter metres, from 1e-12 to 1e20. This is the smallest areal radius. Enter 100000 for a 100 km throat.",
    ),
    (
        "Endpoint distance |l|/r₀",
        "Enter a dimensionless multiple of the throat radius, from 0.01 to 100. A value of 5 places the endpoints at l = −5r₀ and +5r₀.",
    ),
    (
        "Redshift amplitude a",
        "Enter a dimensionless number from −5 to 5. Φ = a r₀/r sets the rate of static clocks. Zero gives the PDF benchmark. Positive values can turn back a slow traveler.",
    ),
    (
        "Launch speed v/c",
        "Enter the fraction of light speed measured by a static observer at the starting endpoint, from 1e-7 to 0.999999. Enter 0.01 for 1% of light speed.",
    ),
    (
        "Tidal separation [m]",
        "Enter metres, from 0 to 1e12. The app estimates differential acceleration across this separation. The linear calculation is physically meaningful for separations small compared with the local curvature scale.",
    ),
    (
        "Coarse intervals",
        "Enter an even integer from 32 to 65536. The finer run doubles this count. A value of 512 produces 1025 profile rows including the endpoints.",
    ),
];

pub const PROPER_DISTANCE: Label = (
    "Proper distance l [m]",
    "Signed radial distance measured from the throat along a static spatial slice. Negative and positive values identify the two sides. The throat is l = 0.",
);
pub const EMBEDDING: Label = (
    "Embedding height z [m]",
    "Height in the Euclidean drawing of the equatorial spatial slice, measured relative to the throat.",
);
pub const AREAL_RADIUS: Label = (
    "Areal radius r [m]",
    "The radius defined by the area 4πr² of a spherical cross section. At the throat this equals r₀.",
);
pub const SIGNED_RADIUS: Label = (
    "Signed radius [m]",
    "The drawing shows +r and −r to display both sides of the meridian. The physical areal radius is positive.",
);
pub const LAPSE: Label = (
    "Lapse e^Φ",
    "Dimensionless ratio of a static observer’s elapsed proper time to coordinate time. A lapse of 1 means those clocks advance at the same rate.",
);
pub const ENERGY_DENSITY: Label = (
    "Energy density ρ [J/m³]",
    "Joules per cubic metre measured by a static observer. A negative value means the inferred source has negative local energy density in that frame.",
);
pub const RADIAL_PRESSURE: Label = (
    "Radial pressure pᵣ [Pa]",
    "Pressure along the radial direction. A negative value represents tension. One pascal equals one joule per cubic metre.",
);
pub const TANGENTIAL_PRESSURE: Label = (
    "Tangential pressure pₜ [Pa]",
    "Pressure along a spherical cross section, equal in its two angular directions. One pascal equals one joule per cubic metre.",
);
pub const NEC: Label = (
    "Radial NEC ρ + pᵣ [Pa]",
    "Energy density plus radial pressure. A negative value violates the null energy condition for radial light rays.",
);
pub const STRESS: Label = (
    "Stress-energy [Pa]",
    "The pressures, energy density, and radial NEC share a numeric scale because 1 Pa = 1 J/m³. Negative radial pressure is tension. Negative radial NEC signals a violation.",
);
pub const RICCI: Label = (
    "Ricci scalar [m⁻²]",
    "Contraction of the spacetime curvature tensor. Inverse square metres are its natural units. The scalar can have either sign.",
);
pub const SPATIAL_RICCI: Label = (
    "Spatial Ricci scalar [m⁻²]",
    "Curvature scalar of the three-dimensional constant-time slice, measured in inverse square metres.",
);
pub const KRETSCHMANN: Label = (
    "Kretschmann [m⁻⁴]",
    "Contraction of the Riemann tensor with itself. The inverse fourth power of metres comes from multiplying two curvature factors.",
);
pub const LIGHT_TIME: Label = (
    "Light coordinate time [s]",
    "Seconds elapsed along the photon path in the coordinate time normalized at infinity. The photon follows a null path.",
);
pub const TRAVELER_TIME: Label = (
    "Traveler coordinate time [s]",
    "Seconds since launch on the coordinate clock normalized at infinity.",
);
pub const TRAVELER_PROPER: Label = (
    "Traveler proper time [s]",
    "Seconds since launch measured by a clock moving with the traveler.",
);
pub const LOCAL_SPEED: Label = (
    "Traveler speed v/c",
    "Local speed measured by a static observer at this sample, expressed as a dimensionless fraction of light speed.",
);
pub const ELAPSED: Label = (
    "Elapsed time [s]",
    "Coordinate time uses the clock scale at infinity. Traveler proper time is the elapsed time on the traveler’s own clock.",
);
pub const TIDE: Label = (
    "Tidal acceleration [m/s²]",
    "Difference in free-fall acceleration across the selected separation. The radial component acts along travel and the transverse component acts across it.",
);
pub const RADIAL_TIDE: Label = (
    "Radial tide [m/s²]",
    "Magnitude of the differential acceleration across the selected separation along the radial direction.",
);
pub const LATERAL_TIDE: Label = (
    "Transverse tide [m/s²]",
    "Magnitude of the differential acceleration across the selected separation perpendicular to the radial direction.",
);
pub const HUBBLE: Label = (
    "Initial Hubble rate [s⁻¹]",
    "Enter the initial fractional expansion rate per second, from 0 to 1e8. Zero gives the static solution. Evolution requires redshift amplitude zero.",
);
pub const DURATION: Label = (
    "Duration [s]",
    "Enter the length of the evolution in seconds, from 1e-12 to 1e20.",
);
pub const COSMIC_TIME: Label = (
    "Cosmic time [s]",
    "Elapsed seconds measured by observers comoving with the homogeneous dust, starting at scale factor 1.",
);
pub const EVOLVED_RADIUS: Label = (
    "Areal throat radius [m]",
    "The physical radius at the throat in metres, equal to the initial radius times the current scale factor.",
);
pub const EXTERIOR: Label = (
    "Exterior distance [m]",
    "Enter the shortest return path length in the assumed flat exterior, in metres, from 0 to 1e30. The model uses distance divided by c for the exterior light travel time.",
);
pub const OFFSET: Label = (
    "Mouth clock shift [s]",
    "Enter a signed offset in exterior-clock seconds, from −1e30 to 1e30. The sign selects which travel direction gains time. The magnitude sets how close the modeled route is to the closed causal threshold.",
);

pub fn label(ui: &mut egui::Ui, (name, explanation): Label) -> egui::Id {
    ui.horizontal_wrapped(|ui| {
        let id = ui.label(name).id;
        button(ui, explanation);
        id
    })
    .inner
}

pub fn button(ui: &mut egui::Ui, explanation: &str) {
    let button = ui.button("?").on_hover_text(explanation);
    let id = button.id.with("explanation");
    if button.clicked() {
        ui.memory_mut(|memory| memory.toggle_popup(id));
    }
    egui::popup_below_widget(
        ui,
        id,
        &button,
        egui::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_width(300.0);
            ui.label(explanation);
        },
    );
}
