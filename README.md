# Thorne Lab

A Rust desktop and terminal laboratory for a static, spherical Morris–Thorne wormhole and two matter-specific Ellis benchmarks. The geometry, stress-energy, and radial geodesic calculations follow chapters 2–4 and chapter 13 B–C of [the supplied formula collection](Wurmloch_Physik_Formelsammlung_und_Pseudocode.pdf). Chronology uses the framework in chapter 7.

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

Use `--help` on any command. In the desktop app, edit the scenario, select **Run simulation**, then open the relevant tab. **Save current result** writes a new profile CSV. The Evolution tab also exports the time series to the chosen path. Existing files are protected. For a shell pipeline, `run --csv -` writes the CSV to stdout and the report to stderr.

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
