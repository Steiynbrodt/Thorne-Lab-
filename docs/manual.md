# Thorne Lab user manual

Thorne Lab models specified wormhole geometries and matter fields. Start with a static Morris–Thorne run, inspect its required stress-energy, and then choose an experiment that makes the assumptions you want to test.

## Start the desktop app

From the repository directory, with Rust and Cargo installed, run:

```sh
cargo run --locked -- gui
```

Linux desktop mode requires a graphical session. Use the terminal commands below from a headless session. The header lets you show or hide the resizable **Scenario panel** and switch between **SI**, **Scientific**, and **Redneck Units** display.

## Run and inspect a static scenario

1. Leave the default scenario in place for your first run. It uses a 100 km throat, endpoints at ±500 km of proper distance, and zero redshift amplitude.
2. Edit **Throat radius**, **Endpoint distance**, **Redshift amplitude**, **Launch speed**, **Tidal separation**, or **Coarse intervals**. Use the adjacent **?** for units and accepted values. Launch speed is a fraction of `c`, so `0.01` means 1% of light speed.
3. Select **Run simulation**. Editing inputs leaves the previous successful result visible until the new calculation succeeds.
4. Open **Profile**. Use **Start side**, **Throat**, or **Far side** to jump between landmarks. Use **Previous**, **Next**, or the sample slider to move along the profile. Select the number beside `l =`, enter a signed distance in metres, and press Enter to inspect the nearest computed sample.

| Profile section | What to look for |
| --- | --- |
| Geometry | `l` measures signed proper distance along the slice. `r` gives the area radius of a sphere. `z` belongs to the embedding drawing. Lapse gives the rate of a static clock relative to coordinate time. |
| Stress-energy | Energy density and pressures describe the matter required by the metric. Negative radial pressure represents tension. A negative radial NEC marks a radial null energy condition violation. |
| Curvature | Spatial Ricci describes the chosen spatial slice. Spacetime Ricci and Kretschmann describe spacetime curvature and use different units. |
| Light and traveler | Coordinate times use the model's clock scale at infinity. Traveler proper time is elapsed time on the traveler's clock. Tidal values are differential accelerations across the specified separation. |

If the traveler turns back or reaches the throat-energy threshold, the Profile gives the passage status and keeps the light result available. The static Profile has traveler values for through-crossings. Use **Particle Laboratory** to compute a turning trajectory. **Run report** shows the resolution check and the scope of the physical model.

Under **Export profile**, enter a new filename or full path and select **Save current result**. The export includes the entire static profile in SI, while the table shows the selected sample. Relative paths resolve from the directory where you launched Thorne Lab.

Redneck Units use **720,000,000 J** per comparison jerrycan, based on 20 L at 36 MJ/L. Where applicable, hover over the converted value for the original SI value. Negative energy comparisons retain their sign and express a mathematical comparison.

## Use the 3D viewport and timeline

Open **3D Viewport** for the full workspace. Drag to orbit, Shift-drag or right-drag to pan, and scroll to zoom. **Frame all** fits the current geometry. Choose a projection, field layer, or meridian slice with the controls above the canvas. **Detach 3D view** opens a resizable window with its own fullscreen control. The tab and detached window share the camera and simulation cursor.

The viewport initially displays the static spatial slice. For an expanding solution:

1. Open **Evolution**, set the **Initial Hubble rate** and **Duration**, and use a scenario with redshift amplitude zero.
2. Open **Simulation Timeline** and select **Use current expansion inputs**. Enter an unused file path and select **Record expansion** to save it, or select **Open** to replay an existing recording.
3. Play, scrub, step through computed samples, or click an event. The displayed timestamp uses the synchronous cosmic clock, which is also proper time for this model's comoving dust. Playback time is wall time. **Analytical interpolation** constructs intermediate visualization frames using the expansion solution.
4. To compare runs, open a second file with **Compare recording**, enable alignment of the two cosmic clocks at their initial slices, and select what to show in each pane. Run B geometry uses the nearest stored sample and reports the time difference. Difference plots use matching sample timestamps.

The expansion model is homogeneous and uses a massless ghost scalar plus comoving dust. Its changing radius follows the solution's scale factor.

## Run research experiments

### Particle Laboratory

Add a massive probe or photon. Enter `l/r_0` and azimuth, or click the placement mesh to choose the nearest sampled point on it. Heading is measured in radians from the positive radial direction. Select **Run experiment** and use the trajectory cursor and probe details to inspect crossings, turning points, momentum, and numerical residuals. Close the loop on a reproducibility check with **Record experiment JSON**, **Open experiment JSON**, then **Repeat recorded inputs**. Probes follow a prescribed metric independently. This workspace uses static coordinate time and separately reports elapsed proper time for massive probes.

### Stability and Collapse Laboratory

Use **Stability** with zero redshift amplitude to inspect the Ellis ghost-scalar benchmark. **Compute regular radial mode** gives an eigenfunction and an e-folding time. The animation stops at the amplitude cap you choose for the linear demonstration.

In **Collapse Laboratory**, **Construct initial slice** checks the time-symmetric initial configuration. **Evolve coupled fields** runs the short-time nonlinear pilot. Compare constraint residuals and null expansions across grids before interpreting apparent contraction or candidate trapped spheres. A small lapse or a stopped run may indicate numerical or coordinate breakdown. Event-horizon status requires the developed spacetime.

For a controlled positive-energy experiment, pair a no-pulse run with a run using **Add a positive-energy ordinary scalar pulse**. Use zero radius bump, half-width 2, extent 8, 1024 intervals, duration 2.5, and pulse amplitude 0.04 at `x=-1.5` with half-width 0.9. Repeat both at finer resolution. The pulse is time-symmetric and can split into inward and outward components. See the constraint equations and reference results in the [collapse formulation](collapse-formulation.md).

### Chronology and Conjecture Laboratory

Use **Chronology** for a single prescribed mouth-clock shift and exterior return distance. Use **Conjecture Laboratory** for a sweep over launch times. The margin subtracts the magnitude of the prescribed clock shift from the sum of the two light-travel legs. A negative margin allows a causal loop under the specified route assumptions. The sweep supplies kinematics, leaving worldline formation, quantum fields, and backreaction unresolved.

## Terminal examples

```sh
cargo run --locked -- run --csv profile.csv
cargo run --locked -- stability
cargo run --locked -- evolve --record expansion.thorne
cargo run --locked -- replay expansion.thorne --frame 128 --csv samples.csv
cargo run --locked -- particles --record probe.json
cargo run --locked -- collapse --amplitude 0 --duration 2.5
cargo run --locked -- collapse --amplitude 0 --duration 2.5 --pulse-center -1.5 --pulse-amplitude 0.04
cargo run --locked -- chronology --separation 299792458 --offset 1.01
```

Append `--help` after a command to list its arguments. Use different filenames for new exports because Thorne Lab protects existing files. `run --csv -` sends profile CSV to standard output and the human-readable report to standard error.

## Troubleshooting

| If you see this | What to do |
| --- | --- |
| The Profile still shows the last run | Correct any input error and select **Run simulation**. Check the status below the scenario controls. |
| A traveler column is unavailable | Read the turning or threshold message. Photon values remain available for the whole static profile. |
| The 3D view is static | Generate or open an expansion recording in **Simulation Timeline**. |
| The compare pane has no sample | Enable cosmic-time alignment and scrub to a time shared by both recordings. |
| Collapse stops at a constraint limit | Inspect the stop time and last accepted slice. Compare against a finer run with enough spatial buffer before drawing a physical conclusion. |
| The app cannot connect to a compositor | Launch from a graphical desktop session or use the CLI. |

### Quantum Energy Budget

Open **Quantum Energy Budget** and enter the throat diameter and ideal plate gap in nanometres. The default diameter is one 1,064 nm laser wavelength. The tab reports the signed matter energy in joules, integrated over both ends of the static Ellis geometry, and compares the throat's radial null stress with the ideal Casimir stress normal to the plates. The formal matching gap extrapolates the ideal-plate equation to equal local stress. It does not establish a realizable gap or a self-consistent quantum source.

Enable **Show hypothetical energy budget rate** to divide the absolute energy by a chosen interval in seconds. This gives an accounting rate in watts. Computing actual sustaining power requires a source and a model for energy flow, losses, and backreaction.

```sh
cargo run -- quantum-budget --diameter-nm 1064 --gap-nm 100
cargo run -- quantum-budget --diameter-nm 1064 --gap-nm 100 --interval-s 1
```

### Localized collapse disturbances and viewport playback

In **Collapse Laboratory**, enable the ordinary scalar disturbance and choose **Gradient** or **Kinetic**. Set the field amplitude, signed radial center, and half-width. The desktop runs a matched no-pulse control alongside a pulse experiment. The minimum-radius chart shows both runs and the report gives a finite-time radius classification, any local future-trapped candidate, and the solver stop reason.

```sh
cargo run -- collapse --amplitude 0 --pulse-mode kinetic --pulse-amplitude 0.0044 --pulse-center=-1.5 --pulse-width 0.9 --duration 2.5 --compare-control
cargo run -- collapse-sweep --amplitudes 0.001,0.004 --widths 0.6,1.2 --centers=0,-1.5 --modes gradient,kinetic --intervals 256,512,1024 > disturbance-sweep.csv
```

The sweep CSV gives minimum radius and location, control-relative radius change, integrated scalar energy in the model's normalized units, and peak accepted Hamiltonian and momentum residuals at each resolution.

In **3D Viewport**, select static geometry, expansion, radial passage, particle trajectories, collapse and scalar ripples, the linear stability mode, or the chronology sweep. Use Play or the source's time slider. Collapse draws the areal radius at each stored time and can color the surface by the ordinary scalar or its velocity to follow the disturbance. Its axial coordinate is schematic. The linear eigenmode is shown by color on fixed geometry, and the chronology sweep uses its time-dependent diagram.
