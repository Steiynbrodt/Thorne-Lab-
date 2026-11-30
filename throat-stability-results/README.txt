Throat response to generic positive-energy pulses

Thorne Lab evolves the spherical Ellis geometry, its supporting ghost
scalar, and an independent ordinary massless scalar. The ordinary scalar
provides a constraint-compatible positive-energy perturbation. Initial
conditions are time symmetric, so the perturbation can split and disperse.
This is a throat stability experiment using an abstract scalar field.

Each run starts with zero radius bump. The pulse sweep fixes the scalar
amplitude at 0.04 and half-width at 0.9 throat radii. Centers are 0, -0.5,
-1.5, and -3 throat radii along the initial proper radial coordinate.
Reflection symmetry relates the negative offsets to positive offsets.
The no-pulse control was repeated at both resolutions, 1024 and 2048
intervals. Equal field amplitude need not give equal integrated energy at
different positions. The CSV records each initial positive-energy integral.

Reproduce from the repo root, choosing a fresh output path each time:

cargo run --locked --offline -- collapse --amplitude 0 --extent 10 --intervals 2048 --duration 4 --pulse-amplitude 0.04 --pulse-center=-1.5 --pulse-width 0.9 --record pulse.json

Omit the three pulse options for the control. Set the center and intervals
to the other listed values for the sweep.

pulse-time-series.csv records minimum areal radius and location, center
radius, both future null expansions at the sampled minimum, constraint
residuals, and minimum radius changes relative to the same-resolution
control. The trapped-sample count is the number of grid samples where
both future expansions are below -1e-4 in inverse throat-radius units.
This threshold screens very small numerical signs. Its onset is sampled,
and the count itself is grid-dependent. A trapped sphere is local evidence
of converging light fronts. An event horizon or permanent closure would
require longer evolution and a global causal analysis.

The scaled positive energy is the trapezoidal integral of the scaled
density times exp(metric_a)*radius^2 over the causally buffered slice.
The dimensional scale is c^4*r0/(2G) joules. This local-slice diagnostic
does not measure total conserved exterior energy. The reported simulation
time is conformal coordinate time in units of r0/c. For a 1 mm diameter
4 units correspond to 6.67 ps.

All ten runs reached the requested end time. The 2048-interval final
minimum-radius deficits relative to the control were 6.73%, 6.83%,
5.57%, and 2.28% of the reference radius for centers 0, -0.5, -1.5,
and -3 respectively. The ordering persisted at both resolutions.
The pulse strength was held fixed in field amplitude, so this is not
a fixed-total-energy comparison. The analytically static control
also developed negative expansion samples from numerical drift.
Use the radius differences and refinement as the primary comparison.
The sampled trapped times alone do not establish when physical trapping
begins or whether the throat permanently closes.

Small positive-energy sensitivity

small-perturbation-threshold.csv brackets the smallest resolved initial
amplitude at center -1.5 r0 and half-width 0.9 r0, with duration 2.5 r0/c
and grid counts 512, 1024, and 2048. A measured final minimum-radius
deficit must reach 1e-5 r0 on the finest grid and exceed four times
the largest change in the paired deficit under either refinement.
The control is re-evolved on each grid. The criterion is numerical
and chosen for this experiment.

Gradient amplitudes 0.00151815 and 0.00155610 bracket the threshold.
The upper run gives a final deficit of 1.05029e-5 r0 and initial
scaled integrated energy of 2.65538e-5. Kinetic amplitudes 0.00430822
and 0.00441592 bracket the threshold. The upper run gives a final
deficit of 1.04498e-5 r0 and initial scaled integrated energy of
3.46186e-5. The positive energy is a scalar-field diagnostic.
These brackets apply to the stated profile, time and measurement floor.

Each sensitivity run can be reproduced with the collapse command above.
Set extent to 8, duration to 2.5, center to -1.5, and use the mode,
amplitude and resolution from the CSV. Include --compare-control to
print the paired assessment. The bracket criterion refers to the final
deficit. The CLI's persistent classification also checks the previous
two accepted slices.

Parameter sweep

Reproduce the 48 disturbance runs and three matched controls with
cargo run --locked --offline -- collapse-sweep > disturbance-parameter-sweep.csv

The sweep changes mode, amplitude (0.001 and 0.004), half-width (0.6
and 1.2 r0), center (0 and -1.5 r0), and resolution (256, 512, 1024).
All runs reached 2.5 r0/c. At the finest resolution there were five
persistent radius deficits, eight cases with no resolved change, and
three unresolved radius trends. There were no screened trapped-surface
candidates. Every radius classification matched between the 512- and
1024-interval runs. In constraint-convergence.csv the coarse/fine
peak Hamiltonian residual ratios span 4.006 to 4.039, and momentum
residual ratios span 3.973 to 3.999. The results describe early-time
geometry evolution in the existing scalar model.
