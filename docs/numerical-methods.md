# Numerical methods and error budgets

Use the [physics audit](physics-validation.md) for model definitions and [the runner](../validation/README.md) for the exact experiments. Tolerances are comparison gates. They do not measure uncertainty from effects omitted by the equations.

## Refinement protocol

Use the three-grid order p = log₂(|Q_h − Q_h/2| / |Q_h/2 − Q_h/4|) only for factor-two spacings at matched initial data, domain, gauge, and comparison event. The gate evaluates p only when both differences exceed an observable-specific numerical floor. Richardson estimates also assume a single leading power. Adaptive tolerance sweeps, boundary changes, and analytic formula comparisons report direct differences.

Spatial Einstein–scalar refinement holds nominal CFL and snapshots fixed. The temporal experiment varies CFL through 0.25, 0.125 and 0.0625 at N=512 on [−8,8]. Duration is 0.5 in r₀/c, with 64 output intervals. Each nominal RK4 step divides the output interval, so this is a factor-two temporal test. The separate boundary comparison changes half-width from 8 to 12 with the same spatial step, then compares values on identical interior coordinates and times.

| Observable | Numerical contributors estimated or measured | Separate approximation uncertainty |
| --- | --- | --- |
| Static metric and Einstein tensor | Binary64 comparison with independently transformed areal equations. No PDE step, finite boundary solve, or iterative tolerance. Stress and invariant checks retain their dimensional scales. | Prescribed profile and sampled position. No independent matter dynamics. |
| Radial transit, proper duration, finite ANEC | Factor-two composite Simpson sequence. Independent Gauss–Legendre estimate and doubled-panel difference. Constant-integrand drift measures accumulated arithmetic. | Finite endpoints, fixed geometry, test bodies, linear separation for tides. |
| Angular exit angle, flight time and turning point | Independent finite integral, endpoint errors, local tolerance sweep and mass-shell residual. Loose tolerances can hit the fixed step cap and show a plateau. The infinity comparison corrects the missing analytic tail. | Fixed spacetime, equatorial geodesics, no electromagnetic force or radiation. |
| Ellis eigenvalue and e-fold | Three or more centered-difference grids. Three Dirichlet extents at fixed spacing. Independent RK4 shooting with decaying tail, a separate domain and grid sweep, and stated final LDL bracket. | Linearized spherical ghost-scalar sector and massless background. |
| Homogeneous expansion | Equivalent analytic expressions and binary64 arithmetic. The time sequence is sampled from an exact ansatz with no ODE time-stepping error. | Synchronous homogeneous dust and fixed comoving ghost configuration. |
| Nonlinear radius, H, M, scalar charge | Grid and substep refinement, boundary displacement at equal spacing, time-series residuals and independent ADM decomposition. Integrated charge also includes spatial and temporal postprocessing quadrature. Resolution-dependent position of the sampled minimum can add error. | Spherical, finite-time conformal evolution, fixed boundary and cropped causal region, no event-horizon classifier. |
| Maxwell T and R | Three transfer grids versus archived DOP853, same-spacing boundary displacement, flux conservation and measured cancellation for mode-5 reflection. A high-frequency inequality bounds R. | One fixed-background multipole and asymptotic plane wave. Finite receiver, medium and backreaction are omitted. |
| Casimir stress, depth scale and magnetic binding | 70-digit decimal reference with distinct formulas. No differential evolution or iterative solve. | Perfect plates and leading small-separation/large-flux magnetic hierarchy. The reference accounting interval is a user input. |
| Causality margin | Inner null integral and clock-rate conversion. Compare directly across offsets. The sign near zero is limited by subtraction and clock/input accuracy. | Flat exterior and assigned offset, no junction, formation or backreaction. |

## Constraints and conservation are separate checks

The probe exports H, M and fields at each accepted nonlinear frame. The independent postprocessor reconstructs spatial Ricci curvature and radial and angular extrinsic-curvature eigenvalues, then computes the ADM constraints with a wider derivative stencil. It also integrates each scalar's shift-current identity `∂t(r²φ_t)=∂x(r²φ_x)` on a subregion, including boundary flux. The integrated scalar stress is a separate quantity without an assumed conserved energy in the dynamical metric.

If evolution terminates under a constraint limit or coordinate/numerical breakdown, its physical endpoint is unresolved. The diagnostic records the last accepted time. A local trapped-sphere sign test cannot establish a global event horizon. Physical contraction or expansion needs a robust control-relative radius trend under refinement.
