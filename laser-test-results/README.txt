Thorne Lab laser test results

These are numerical model results, not measurements from a physical laser.

ellis-transmission.csv
  Fixed Ellis geometry with a 1,064 nm throat diameter and a 1,064 nm
  wavelength. The columns give the power fractions for a single incident
  electromagnetic multipole. At 80 throat radii the calculation gives
  99.9975% transmission, equivalent to about 0.999975 W transmitted per
  watt coupled into that mode. Focused-beam throughput was not calculated.

ellis-geometry.csv
  Radial light travel between endpoints at five throat radii on either
  side, plus separate linear stability and null-stress diagnostics.
  The travel time is wavelength-independent in this radial ray model.
  See the separate wave bounds for the larger diameters.

ellis-evolution.csv
  Two grid resolutions for the evolving Ellis ghost-scalar model after
  a time-symmetric perturbation. No laser was injected. The center
  diameter is calculated from the dimensionless radius and the 1,064 nm
  reference diameter. The final coordinate time corresponds to 4.44 fs.

magnetic-casimir-budget.csv
  Leading-order static magnetic wormhole model at three diameters. It
  compares photon energy with throat binding energy. It does not predict
  how much laser light transmits or how much energy the throat absorbs.

See ../docs/verification.md for commands, the wave-integration method,
and the assumptions and limits of each calculation.

ellis-large-throat-transmission.csv
  For the 1 mm and 1 m throats at 1,064 nm, the fixed Ellis Maxwell
  equation for the lowest multipole has local wavenumber
  p(x) = sqrt(k^2 - 2/(1+x^2)), with k = pi*diameter/wavelength.
  The one-dimensional transfer-matrix bound is
  reflection <= tanh^2(integral |p'|/(2p) dx).
  Here the integral over the full line equals log(k/sqrt(k^2-2)), so
  reflection <= 1/(k^2-1)^2. The table rounds the reflection bound
  upward and gives the corresponding lower bound on transmission.
  These bounds quantify transmission without trying to resolve the
  reflected wave by subtracting near-equal floating-point amplitudes.
  Reference: https://arxiv.org/abs/0901.0944

charged-particle-summary.csv, charged-particle-launches.json,
particles-1mm.json, particles-1m.json
  Six launches per diameter, starting at minus five throat radii.
  The particles have physical proton and electron masses and launch
  speeds computed from 1 keV or 1 MeV kinetic energy. The model
  follows independent geodesics on fixed Ellis geometry. It includes
  no electromagnetic forces, radiation, or backreaction.
  Each species crossed at 0 and 0.1 radians and turned back at
  0.3 radians. All results agree with the analytic impact-parameter
  criterion, and radial exit times agree with distance divided by
  speed. The JSON files preserve trajectories and instrumented events.

  From the repo root, use a fresh destination for --record:
  cargo run --locked --offline -- particles --radius 0.0005 --launches laser-test-results/charged-particle-launches.json --duration 7500 --output-intervals 128 --tolerance 1e-11 --record particles-rerun.json
  Change --radius to 0.5 for the 1 m throat.

flat-control-laser.csv and flat-control-particles.csv
  Ellis off means flat spacetime. The reference diameter only sets
  the test length, five diameters between launch and receiving planes.
  A vacuum wave propagates without reflection and the axial light time
  is distance/c. The recorded forward power covers the whole plane.
  Massive particles follow straight lines. The control uses the same
  speeds and angles as the Ellis batch and logs transverse offset at
  the receiving plane. All 12 particles reach the far plane, which
  is unbounded. A finite receiver could miss an oblique particle.
  In the Ellis batch 8 of 12 cross and 4 turn back. The two setups
  compare propagation across the same nominal test length. The
  flat control has no throat or second asymptotic region.

laser-settings-sweep.csv and particle-settings-sweep.csv
  Six reference diameters: 1,064 nm, 2,128 nm (the earlier scaling
  check), 1 mm, 1 m, 100 m (ship-scale reference chosen for this run),
  and 200 km (the original 100 km-radius benchmark). These tables
  contain 72 optical results and 108 particle results across controls
  and Ellis configurations.

  The optical sweep tests 532, 1,064 and 1,550 nm and Ellis multipoles
  1, 2 and 5. All Ellis optical runs use the ultrastatic profile.
  At k <= 30, integrate the same Maxwell equation as in the original
  check, replacing 2 by j(j+1). The finite-domain results use SciPy
  DOP853 with relative tolerance 1e-11, absolute tolerance 1e-13 and
  maximum step 0.15. Compare half-domains of 40 and 80 throat radii.
  At k > 30, use R <= [j(j+1)/(2k^2-j(j+1))]^2 and T >= 1-R.
  The flat rows give the exact vacuum result across the full plane.

  The particle sweep uses the existing six launch conditions for each
  size. Repeat the command above with radius set to half the diameter
  in metres and --redshift set to 0 or 0.25. For the flat comparison,
  the plane-to-plane travel time is 5*diameter/(beta*c*cos(heading)).
  The redshifted profile is prescribed and held fixed, as are the
  other geometries. None of the runs includes particle backreaction.

particle-settings-sweep-30ms.csv and particles-after-throat-30ms.csv
  The observation ends 30 ms after launch in exterior coordinate time.
  The first table logs which events occurred by then. Ellis runs stop
  on reaching either receiving plane or the deadline. The smaller
  geometries use the original dimensionless integration cap because
  every particle reaches a plane long before the deadline.

  The second table continues each particle that crossed the neck by
  30 ms, including beyond the original receiving plane. It extends
  the same analytic Ellis profile, with no receiver to stop the
  particle. It integrates the outgoing branch from the neck using
  the conserved energy and angular momentum. No second crossing or
  outgoing radial turning point occurred in these cases. No fields,
  environment, or detector interactions were added.

  With x = proper radial distance / throat radius, R = hypot(1,x),
  and N = exp(redshift/R), the dimensionless evolution in t*c/radius
  is x' = N*sqrt(1-(N/E)^2*(1+j^2/R^2)) and azimuth' = N^2*j/(E*R^2).
  E and j come from the original launch. SciPy DOP853 runs with
  relative tolerances 1e-10 and 1e-12 agreed to 1e-8 relative
  tolerance in final radial distance. Beyond the receiving plane,
  the result is a continuation of the model geometry, not a model
  of arrival in an external star system.

laser-flat-and-curved.csv and laser-curved-no-throat-timing.csv
  The flat and redshifted Ellis wave sweep uses all six diameters,
  all three wavelengths, and Ellis multipoles 1, 2 and 5. The
  nonuniform lapse is exp(Phi), where Phi=a/hypot(1,x) and
  a=-0.25, 0, or +0.25. It is reflection symmetric. In the optical
  radial coordinate dy/dx=exp(-Phi), the Maxwell potential is
  V=exp(2*Phi)*j*(j+1)/(1+x^2). At high k the same single-maximum
  bound applies with Vmax=exp(2*a)*j*(j+1). At low k the solver uses
  DOP853 and compares half-domains of 40 and 80 throat radii. The
  coordinate light time is radial ray travel between x=-5 and x=+5,
  measured in the coordinate normalized at infinity. It is not a
  wave packet arrival time.

  A separate control propagates outward in a Schwarzschild exterior
  with a 2,953.25 m Schwarzschild radius and no throat. Its table
  compares radial null coordinate times at matched areal radii,
  using the clock convention normalized at infinity. It reports
  timing only. The coordinate comparison is not an equal-proper-
  distance experiment. No plasma, finite receiver, or beam
  backreaction is included in either calculation.
