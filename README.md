# Thorne Lab

A Rust desktop and terminal laboratory for a static, spherical Morris–Thorne wormhole and two matter-specific Ellis benchmarks. The geometry, stress-energy, and radial geodesic calculations follow chapters 2–4 and chapter 13 B–C of [the supplied formula collection](Wurmloch_Physik_Formelsammlung_und_Pseudocode.pdf). Chronology uses the framework in chapter 7.

For a walkthrough of the desktop workspaces, profile fields, and terminal commands, see the [user manual](docs/manual.md). The [verification record](docs/verification.md) lists the automated tests and numerical experiments. The [independent validation framework](validation/README.md) documents reference calculations, convergence, and known discrepancies.

## Run

Build with a recent stable Rust toolchain and Cargo. The desktop build uses OpenGL and X11 or Wayland on Linux. The terminal commands can run without a display server.

```sh
cargo build --release --locked
./target/release/thorne-lab gui
./target/release/thorne-lab run --radius 100000 --beta 0.01 --csv crossing.csv
./target/release/thorne-lab run --redshift 0.25
./target/release/thorne-lab stability --radius 100000
./target/release/thorne-lab evolve --hubble 0.01 --duration 100 --csv expansion.csv
./target/release/thorne-lab chronology --separation 299792458 --offset 1.01
cargo test --locked
```

Use `--help` on any command. In the desktop app, edit the scenario, select **Run simulation**, then open the relevant tab. **Save current result** writes a new profile CSV. The Evolution tab also exports the time series to the chosen path. Repeated exports use the next numbered filename and keep existing files intact. For a shell pipeline, `run --csv -` writes the CSV to stdout and the report to stderr.

## Model and interpretation

The static line element is `ds² = −exp(2Φ)c²dt² + dl² + r(l)²dΩ²`. The PDF benchmark is recovered at `a = 0`. The parameterized extension uses `Φ = a r₀/r` with `b = r₀²/r`. Both sides use `r = hypot(r₀,l)`. The throat lies at `l = 0`, `b′(r₀) = −1`, and the lapse is everywhere positive. The embedding uses `z = r₀ asinh(l/r₀)`. The plotted curves show a meridian of the Euclidean equatorial embedding, with independently scaled axes. The spatial Ricci scalar refers to the full constant-time spatial slice.

The stress-energy is inferred from Einstein's equation with `Λ = 0`. Orthonormal stresses use `c⁴/(8πG)` times the corresponding Einstein components. In particular, the throat has `ρ+pᵣ = −c⁴/(4πG r₀²)`. The reported radial null integral is `∫(ρ+pᵣ) exp(−Φ) dl` between the two selected endpoints with unit Killing energy in geometrized units. It is a finite-segment quantity without a complete-geodesic ANEC or quantum inequality verdict. See [Morris and Thorne](https://doi.org/10.1119/1.15620) and [Ford and Roman](https://arxiv.org/abs/gr-qc/9510071).

Radial rays and massive probes are test bodies. For the massive probe, the launch speed sets the conserved dimensionless Killing energy `E = exp(Φ_launch) γ_launch` and `γ(l) = E exp(−Φ(l))`. Quadrature of the null and massive first integrals gives coordinate and elapsed proper times. The software reports a massive turning point or a throat-energy threshold if through-passage fails. In those cases its through-trajectory CSV fields are empty. Angular motion, accelerated trajectories, and reflected time histories are outside the current model. Endpoints sit at equal and opposite proper distances. The clock for coordinate time is normalized at infinity. The tidal estimate is linear in the specified separation, so it applies only for a body small compared with the local geometric length scales. Peaks are sampled. Coarse/fine changes are empirical resolution diagnostics.

### Stability and evolution

**Stability** uses an independently specified minimally coupled massless ghost scalar as the matter source for `a = 0`. For the regular spherical master variable, the dimensionless operator is `−d²/dx² − 3/(1+x²)²`, with `x = l/r₀` and time in units of `r₀/c`. A centered second difference and tridiagonal eigenvalue bisection give the lowest eigenvalue. Finer resolution and a larger domain check sensitivity to the numerical discretization. The negative eigenvalue gives a growing mode and an e-folding time. This calculation is specific to the stated source and linearized radial sector. [González, Guzmán and Sarbach](https://arxiv.org/abs/0806.0608)

**Evolution** is a separate exact solution under a homogeneous expansion ansatz. With `Λ = 0`, the metric is `−c²dt² + A(t)²[dl²+(r₀²+l²)dΩ²]`. A static ghost scalar proportional to `atan(l/r₀)` solves its wave equation since `(r₀²+l²) ∂ₗψ` is constant. Its orthonormal stress scales as `A⁻²` and supplies the spatial-curvature part of the Einstein tensor. The remaining terms are homogeneous and obey `3H² = 8πG ρ_dust/c²` and `2Ḣ + 3H² = 0` for comoving pressureless dust. Starting at `A(0)=1`, the expanding solution is `A=(1+3H₀t/2)^(2/3)`, with throat radius `A r₀`. Setting `H₀=0` recovers the static solution. This restricted evolution leaves spatially varying backreaction and nonlinear collapse unevaluated. The ghost scalar has a wrong-sign kinetic term and remains a theoretical benchmark source.

### Chronology

The static interior has a global time function. To investigate the time-machine scenario, the diagnostic supplies an idealized flat exterior return path of length `D` and a prescribed signed mouth time shift `Δ`. Both endpoints have the same lapse. Converting the inner null transit to endpoint-clock units gives the fastest inner leg `T_inner`. The shortest modeled round-trip margin is `T_inner + D/c − |Δ|`. Negative margin gives time for a timelike loop in the prescribed route model, while a near-zero margin marks the null threshold within the numerical resolution. The sign of the shift selects which direction through the interior gains time.

A physical chronology-protection test requires a dynamically consistent exterior junction and formation history, horizon analysis, a defined quantum field state, and semiclassical backreaction. This diagnostic screens the kinematics of a proposed story setup. It leaves Hawking's conjecture and the applicability of compactly generated Cauchy-horizon results open. [Hawking](https://doi.org/10.1103/PhysRevD.46.603) · [Kay, Radzikowski and Wald](https://arxiv.org/abs/gr-qc/9603012)

## Add a geometry in Rust

Implement [`geometry::StaticGeometry`](src/geometry.rs) and call `Config::run_with_geometry(&model)`. The shared radial solver computes curvature, stress-energy, radial transit, and tides from the model's metric samples. The result exposes the same `summary()` and `write_csv()` methods as the built-in run. The desktop and CLI currently select the built-in model. To expose a new model there, add its selection and parameters to both frontends.

Use `Config::radius` for the dimensional scale `r₀`. Return `r/r₀`, `z/r₀`, the redshift potential `Φ`, and the first two derivatives of `r/r₀` and `Φ` with respect to `x=l/r₀`. The geometry supplies its own redshift, so `Config::redshift` is unused for custom runs. The solver assumes a smooth, reflection-symmetric throat, a monotone redshift profile on each half, and an embeddable equatorial slice. The solver checks sampled values. Derivative consistency and behavior between samples belong in model-specific tests.

`src/geometry.rs` defines the model interface and shared curvature formulas. `src/radial.rs` handles passage and quadrature, `src/report.rs` handles text and CSV, and `src/research.rs` holds the matter-specific benchmarks and the prescribed-route chronology calculation. Stability and evolution require the built-in ultrastatic Ellis geometry and their stated matter assumptions.

## Time-dependent research workspaces

### Simulation Timeline

Set the Hubble rate and duration under **Evolution**, then select **Use current expansion inputs** in **Simulation Timeline**. Use the timeline to scrub, play, loop, step, bookmark and inspect frames. Two independently selectable panes can show run A or B geometry, numerical values, or plots; load the other recording and explicitly align its origin to compare. The comparison geometry shows run B's actual nearest sample and time difference. Difference plots use identical sampled timestamps only.

The geometry is the equatorial embedding of the analytical homogeneous expansion. The viewport reconstructs the scale-dependent radius, spatial Ricci scalar, density, pressure and normalized ghost scalar. The current timestamp is synchronous cosmic coordinate time, equal to proper time for the comoving dust observers in this specific model. Playback and calculation durations are separate wall-clock values. Analytical interpolation is optional, validated against the model, and visually labeled. It uses the fact that the scale factor raised to the 3/2 power is affine in cosmic time. Stored states and CSV samples remain unchanged.

```sh
cargo run -- evolve --hubble 0.01 --duration 100 --record expansion.thorne
cargo run -- replay expansion.thorne --frame 128 --csv expansion-samples.csv
```

The v1 recording stores a bounded JSON metadata header and fixed-width 56-byte little-endian IEEE-754 records. It can stream writes/CSV and seek to one frame by index. Opening and preparing a bounded plot preview runs on a worker thread. Fixed indexing avoids full-file decompression or materialization. Compression is deferred because the analytical model has compact fixed-size records. Large grids from future models would benefit from a chunk index and separately compressed blocks. This format currently covers the analytical expansion. Particle experiments have their own bounded JSON format. Collapse JSON exports store the causally buffered slices in dimensionless units and are for external inspection.

### Particle Laboratory

Place independent test particles on the equatorial mesh or enter proper radial coordinate and azimuth directly. Mesh picking chooses the nearest displayed mesh sample and carries that sample's physical coordinates. One may add multiple launches or a deterministic angular bundle, run in a cancellable worker, and reopen the resulting experiment JSON without solving it again. Use **Repeat recorded inputs** to restore the geometry, launches, and integration controls from the recorded experiment.

The stationary metric provides Killing energy and angular momentum. With x=l/r₀, R=r/r₀, and κ equal to 1 for massive bodies or 0 for photons, the effective potential is `exp(2Φ)(κ + j²/R²)`. Coordinate-time RK4 with step doubling monitors local error and the normalized mass-shell residual. Null trajectories use unit local launch energy and do not have a traveler clock. Massive trajectories have elapsed proper time and physical momentum derived from the specified rest mass. The visual clock is independent of integration steps and cannot be aligned silently with the expansion clock. [Perlick's exact spherical lensing analysis](https://doi.org/10.1103/PhysRevD.69.064017)

```sh
cargo run -- particles --record probe.json
cargo run -- particles --launches launch-list.json --record beam.json --tolerance 1e-10
```

A launch list is an array of objects with fields `id`, `kind` (`Massive` or `Photon`), `mass_kg`, `x`, `azimuth_rad`, `beta`, `heading_rad` (measured from the positive radial axis), `start_s`, and `color_rgb` (an RGB triplet). The photon launch ignores rest mass and uses light speed.

### Collapse and positive-energy pulses

The **Collapse Laboratory** includes constraint-compatible time-symmetric initial slices and a short-time, coupled spherical Einstein–scalar evolution pilot. The geometry evolves through the Einstein equations. Inspect constraint residuals and the signs of the two future null expansions. Bracketed marginal spheres are local candidates whose positions and signs should be checked under refinement. Coordinate breakdown and a breached constraint limit stop the run with separate statuses. Published nonlinear outcome benchmarks and one-way ingoing pulse initial data remain follow-up work. The [equations, gauge, initial-data construction, and limits](docs/collapse-formulation.md) describe the implemented model.

For a positive-energy experiment, enable the ordinary scalar pulse. It contributes its own positive stress-energy, and the initial constraint is solved with that energy included. The initial field is time symmetric and can split into incoming and outgoing components. Compare it with a control using the same radius perturbation, grid, and duration.

```sh
cargo run -- collapse --amplitude 0 --intervals 1024 --duration 2.5 --record control.json
cargo run -- collapse --amplitude 0 --intervals 1024 --duration 2.5 --pulse-center -1.5 --pulse-amplitude 0.04 --record pulse.json
```

The **Stability** tab can display and animate the normalized linear Ellis eigenfunction up to a chosen amplitude cap. **Conjecture Laboratory** includes a prescribed launch-time-dependent mouth-offset sweep, causal-loop margins, threshold events, and a schematic exterior spacetime diagram. The latter is kinematics. No quantum field state or self-consistent moving-mouth spacetime is calculated. Hawking's conjecture remains open. [Hawking, Chronology protection conjecture](https://doi.org/10.1103/PhysRevD.46.603)

### Display units

Choose **SI**, **Scientific**, or **Redneck Units** in the desktop header. Scientific display uses scientific notation where selectable. Physics and exports use SI, except explicitly normalized quantities such as the dimensionless collapse recording and particle momenta. In RU mode, supported quantities have their original SI value in a tooltip. Axes use fixed RU units rather than switching container size mid-curve.

- **1 RU** is the chemical energy assigned to one 20 L diesel jerrycan at 36 MJ/L, or **720,000,000 J**.
- The defined comparison tanker holds **30,000 L**, or **1,500 RU**. This is a reference capacity.
- The converter preserves dimensions. Energy gives container equivalents, power gives container equivalents per second, minute, hour or day, and energy density gives equivalents per cubic metre. The app only applies conversions to observables it calculates.
- Negative values retain their signs. The jerrycan comparison is mathematical for negative energy and does not propose diesel as physical negative-energy matter.

### Validation increments

```sh
cargo test --locked units::
cargo test --locked replay::
cargo test --locked timeline::
cargo test --locked particles::
cargo test --locked linear_mode::
cargo test --locked collapse::
cargo test --locked causal::
cargo test --locked
```

The coupled pilot checks the exact static limit, second-order convergence on three grids, outer-boundary sensitivity, local marginal-sphere diagnostics, the positive-energy pulse constraint, and guarded termination. These checks apply to the time interval and matter models exercised by the tests. They do not establish the long-time fate of the wormhole.

### Full 3D viewport

Open **3D Viewport** for a workspace-sized canvas. Use **Detach 3D view** there or in **Simulation Timeline** to open a separate resizable window. The tab and detached window can stay open together and share the displayed simulation cursor and camera. Drag to orbit, Shift-drag or right-drag to pan, and scroll to zoom. **Frame all** fits the geometry at the current sample. With no expansion loaded, the canvas displays the current static slice.
