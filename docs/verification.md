# Verification

Run the complete Rust suite with `cargo test --locked --offline` after dependencies are cached. Add `-- --list` to list individual test names. The current suite passes 25 library tests and 7 desktop tests.

| Area | Automated coverage |
| --- | --- |
| Static geometry and radial passage | Ultrastatic curvature, stress and transit benchmark, massive turning in a redshift barrier, and reuse of diagnostics with a custom geometry |
| Stability and expansion | Growing spherical Ellis mode, discrete eigenfunction and exponential evolution, and the homogeneous dust solution against the Friedmann equation and static limit |
| Collapse initial data | Ellis slice and constraint refinement, rejection of incompatible geometry |
| Collapse evolution | Constraint-limit termination, fixed-boundary sensitivity, independent positive scalar pulse, response to signed perturbations, constrained localized kinetic data, finite-time outcome classification, and second-order static convergence |
| Particle trajectories | Flat-space clock and transit law, Ellis photon turning point, adaptive refinement, and recording round trip |
| Chronology | Prescribed offsets below and above threshold, and zero-margin events in a time-dependent offset sweep |
| Recording and timeline | Exact frame recovery, rejection of truncation, lazy writes and indexed seeks, and independence of sample count from playback update frequency |
| Magnetic Casimir budget | Diameter scaling for travel time and binding energy, rejection of a near-Planck-scale input, and single-photon energy equality at the calculated wavelength |
| Units | Signs and dimensions across energy, power, and density conversions |
| Desktop rendering | Default tab rendering, profile distance navigation and narrow layout, snapshot selection for geometry and plots, and consistent scene rendering in full and detached viewports, selection of all desktop simulation sources, and live collapse geometry and scalar fields on two calculated slices |

## Numerical experiments

Use `cargo run --locked --offline --` before the subcommand shown. Figures are rounded.

| Experiment | Inputs and result |
| --- | --- |
| Static Ellis crossing | `run --radius 100000 --beta 0.01`. Light crossed the default endpoints in 3.335641 ms. |
| Ellis radial instability | `stability --radius 100000` gave eigenvalue −1.397075 and an e-fold of 0.282208 ms. `stability --radius 5.32e-7` gave the same dimensionless eigenvalue and a 1.501347 fs e-fold. |
| Prescribed chronology | `chronology --separation 299792458 --offset 0.99` gave a +13.33564 ms fastest-loop margin. Substituting 1.01 s gave −6.66436 ms. The threshold was 1.003336 s. The shift is prescribed kinematics. |
| Optical-scale Ellis geometry | `run --radius 5.32e-7` gave radial null stress −3.402859 × 10⁵⁵ J/m³ and a default-endpoint light transit of 17.74561 fs. |
| Time-dependent Ellis contraction | `collapse --amplitude 0.005 --duration 2.5 --intervals 1024` ended at center radius 0.9855660 in units of the unperturbed radius. At 2048 intervals it was 0.9857980, with both center null expansions negative. At a 1,064 nm unperturbed diameter this is 1,048.89 nm after 4.436 fs of coordinate time. The early contraction leaves the late-time outcome open. |
| Ellis energy budget | `quantum-budget --interval-s 1` gave signed integrated energy −1.011367 × 10³⁸ J and a hypothetical one-second budget rate of 1.011367 × 10³⁸ W. At the default 100 nm ideal gap, the Casimir normal null stress was −17.33501 J/m³. `quantum-budget --gap-nm 0` returned a validation error. |
| Magnetic Casimir budget | `magnetic-budget` uses a 1,064 nm diameter and photon wavelength with gauge coupling 0.3. It gave flux number 5.571191 × 10²⁷, pair reference rest energy 1.287712 × 10³⁸ J, binding energy −6.650249 × 10⁻²⁴ J, photon energy 1.866960 × 10⁻¹⁹ J, and an interior travel time of 1.734667 × 10¹⁶ s. The wavelength at single-photon energy equality is 29.87025 mm. This comparison leaves wave coupling and allowable deposited energy open. See [the magnetic solution](https://arxiv.org/abs/1807.04726). |

## Fixed-geometry electromagnetic check

A separate SciPy integration evaluated the lowest electromagnetic multipole for the optical-scale Ellis geometry. Integrate `u'' = [2/(1+x²) − π²]u` from `+L` to `−L` with outgoing data `u=1, u'=iπ`, using relative tolerance `1e-10`, absolute tolerance `1e-12` and maximum step `0.08`. At the left boundary the incident amplitude magnitude is `|(u + u'/(iπ))/2|`. Inverse squared magnitude gives the transmitted power fraction.

| Boundary distance in throat radii | Transmitted fraction |
| --- | ---: |
| 20 | 0.9999769693 |
| 40 | 0.9999754098 |
| 80 | 0.9999750176 |

The check covers one incident multipole on the fixed Ellis geometry. It leaves laser beam coupling, time-dependent propagation, and electromagnetic backreaction open.

### Larger throats at fixed laser wavelength

The follow-up kept the laser at 1,064 nm and varied the diameter. The magnetic runs used `magnetic-budget --diameter-nm 1000000 --wavelength-nm 1064` and then `--diameter-nm 1000000000`, with default gauge coupling 0.3.

| Diameter | Magnetic binding energy magnitude | Photon energy divided by binding energy magnitude | Interior light-travel time |
| --- | ---: | ---: | ---: |
| 1 mm | 7.075865 × 10⁻²⁷ J | 2.807 × 10⁷ | 1.532262 × 10²² s |
| 1 m | 7.075865 × 10⁻³⁰ J | 2.807 × 10¹⁰ | 1.532262 × 10²⁸ s |

For a separate compact geometry reference, `run --radius 0.0005` returned 16.6782 ps of light travel between the default endpoints. `stability --radius 0.0005` returned a 1.411041 ps radial e-fold for the Ellis ghost-scalar source. A compact and stable throat would require a different source model.

### Static excitation response of the magnetic throat

Starting with the magnetic Casimir variational energy in [Maldacena, Milekhin and Popov, Eq. 5.30](https://arxiv.org/abs/1807.04726), assume an excitation of fixed occupation whose contribution is positive and scales inversely with the throat redshift length. Let `x = ell_0 / ell`, where `ell_0` is the unloaded equilibrium length parameter, and let `f` be the positive inverse-length coefficient divided by the magnitude of the Casimir coefficient. The total energy divided by unloaded binding-energy magnitude is then `x^2 - 2(1-f)x`.

The physical domain is `x > 0`. For `0 <= f < 1`, the minimum has `ell/ell_0 = 1/(1-f)` and binding-energy magnitude reduced by `(1-f)^2`. At or above `f=1`, the reduced model has no finite minimum. Bounded SciPy minimization on `0 <= x <= 2` confirmed equilibrium inverse scales 1, 0.9, 0.5 and 0.1 for loads 0, 0.1, 0.5 and 0.9. At loads 1 and 1.1 it approached the boundary `x=0`.

For the 1 mm, gauge coupling 0.3 example the critical excitation coefficient, expressed as energy at the unloaded geometry, is twice the unloaded binding-energy magnitude, or 1.415173 × 10⁻²⁶ J. This is about 7.58 × 10⁻⁸ of a 1,064 nm photon's energy. This benchmark assumes an adiabatic trapped excitation in the reduced variational family. The full semiclassical model can leave that regime before the formal endpoint, and the calculation does not predict how an incident laser pulse excites the throat, transmits, or causes collapse.

### Large-throat laser and particle follow-up

The raw trajectories, launch inputs, CSV summaries, and reproduction details are in [laser-test-results](../laser-test-results). At 1,064 nm the one-dimensional Maxwell scattering bound for the lowest multipole gives reflected power fractions no greater than 1.316 × 10⁻¹⁴ for a 1 mm diameter and 1.316 × 10⁻²⁶ for a 1 m diameter. These are bounds for fixed Ellis geometry. [Scattering bounds](https://arxiv.org/abs/0901.0944)

Each diameter was also tested with six independent geodesics using electron and proton masses, 1 keV and 1 MeV kinetic energies, and radial or oblique launch angles. Eight of the twelve trajectories crossed and four turned back. All outcomes matched the impact-parameter criterion and all radial transit times agreed with distance divided by speed to within relative tolerance 10⁻¹⁰. The trajectories exclude electromagnetic interactions and backreaction.

The Ellis-off control uses flat spacetime with the same axial test length, five reference diameters, and the same laser wavelength and massive-particle launch parameters. The exact vacuum solution has zero reflected power and unit total forward power across the unbounded receiving plane. All twelve flat-space trajectories reach that plane, while four turned back in Ellis spacetime. The flat particle CSV includes transverse offsets to distinguish plane crossing from detection by a finite receiver.

### Expanded laser and particle sweep

The follow-up spans 1,064 nm, 2,128 nm, 1 mm, 1 m, a 100 m ship-scale reference, and the original 100 km-radius benchmark (200 km diameter). The laser sweep uses three wavelengths (532, 1,064, and 1,550 nm) and three Ellis multipoles (1, 2, and 5). The particle sweep compares flat space, ultrastatic Ellis, and a fixed Ellis spatial geometry with redshift amplitude 0.25. See the [result tables and parameters](../laser-test-results/README.txt).

The 30 ms follow-up found 28 Ellis trajectories that had crossed the throat by the deadline. Of those, 27 had passed the original receiving plane and one was still traveling toward it. The outgoing trajectories were continued on the same Ellis geometry with two integration tolerances. The per-launch outcomes and distances are in the [30 ms results](../laser-test-results/particles-after-throat-30ms.csv).

### Laser sweep in nonuniform gravity

The laser sweep was repeated in flat vacuum and with fixed redshift amplitudes −0.25, 0, and +0.25 on the Ellis spatial profile. The optical-coordinate Maxwell potential is the squared lapse times the angular barrier. The transmission calculation uses flux conservation and compares finite boundary locations for the direct integrations. The second control gives radial Schwarzschild light-travel times with no throat. See the [laser result notes](../laser-test-results/README.txt) and the [Maxwell scattering formulation](https://arxiv.org/abs/1004.1284).

### Localized scalar sensitivity and geometry classification

The [small-perturbation thresholds](../throat-stability-results/small-perturbation-threshold.csv), [parameter sweep](../throat-stability-results/disturbance-parameter-sweep.csv), and [constraint convergence](../throat-stability-results/constraint-convergence.csv) record the new gradient and kinetic tests. See [settings and reproduction instructions](../throat-stability-results/README.txt).
