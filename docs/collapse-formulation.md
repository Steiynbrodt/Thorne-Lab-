# Spherical Einstein–ghost-scalar collapse formulation

This document specifies the time-symmetric initial-data model and the short-time conformal-gauge pilot used in the Collapse Laboratory. Use geometrized units and the scalar normalization `χ = sqrt(4π) ψ`, with signature `(−,+,+,+)`. The equations are `Rμν = −2 ∂μχ ∂νχ` and `□g χ = 0`. A sign-reversed kinetic term supplies the exotic stress. Any additional matter requires its own stress tensor, equations of motion, and independently conserved constraints. The particle laboratory uses the test-body limit and is excluded from this source.

1. **Metric and gauge.** Use zero shift with `ds² = exp(2a)(−dt²+dx²) + r²dΩ²` as the first evolution gauge. This is the λ=0 case of González, Guzmán and Sarbach. Scale lengths by the unperturbed throat radius and times by that radius divided by c. Initial proper radial coordinate agrees with x when a=0.
2. **Einstein evolution.** The angular Ricci equation and trace on the two-dimensional base reduce to `r_tt = r_xx + (r_x² − r_t² − exp(2a))/r` and `a_tt = a_xx + χ_t² − χ_x² + (exp(2a) − r_x² + r_t²)/r²`.
3. **Scalar evolution.** The wave equation is `χ_tt = χ_xx + 2(r_x χ_x − r_t χ_t)/r`.
4. **Constraints.** With this normalization, use `H = 2r_xx + (r_x² − r_t² − exp(2a))/r − 2(a_t r_t + a_x r_x) − r(χ_t² + χ_x²)` and `M = r_tx − a_t r_x − a_x r_t − r χ_t χ_x`. Monitor both throughout the evolution. For initial data with `a=a_t=r_t=χ_t=0`, these reduce to `³R = −2χ_x²` and `M = 0`.
5. **Initial data.** The initial-data implementation adds a compact, C³ radius perturbation `ε(1−(x/w)²)^4` for `|x|<w` to `sqrt(1+x²)`. In proper radial gauge the dimensionless spatial Ricci scalar is `−4r_xx/r + 2(1−r_x²)/r²`. Reconstruct the scalar gradient from `χ_x = sqrt(−³R/2)` and set `χ(0)=0`. Reject sampled nonpositive radii or non-real gradients. Lapse and future time derivatives follow from the evolution gauge. This family prescribes a geometry perturbation and reconstructs compatible matter. A freely specified scalar pulse needs another initial-data solve.
6. **Boundaries.** The radius profile and scalar gradient match Ellis outside the bump. The additive scalar offsets there are harmless. An initial evolution pilot should place boundaries far enough away that their future domains of influence stay outside the reported throat region, then explicitly check boundary sensitivity. Simple outgoing-wave conditions can inject constraint violations, as shown in the reference.
7. **Numerical method.** The initial-data sampler uses analytic radius derivatives and Simpson integration of the gradient, with an independent centered finite-difference check of the Hamiltonian constraint. For evolution, use a method-of-lines reduction, matched centered stencils and RK4 with a Courant limit tied to the characteristic speeds. The pilot uses second-order centered differences and fourth-order Runge–Kutta with Δt/Δx ≤ 0.25. Fixed outer endpoints are excluded from the displayed region by a continuum causal buffer plus three cells. This does not bound numerical leakage; check resolution and outer-boundary sensitivity.
8. **Convergence.** Check the initial-data residual at h and h/2. In evolution require at least three spatial resolutions and a refinement ratio consistent with the chosen stencils for both metric variables and constraints. Repeat with a larger domain and compare at matched coordinate times.
9. **Breakdown.** Track lapse, boundedness, areal radius, constraint residuals and ingoing/outgoing expansions `θ± = 2 exp(−a)(r_t ± r_x)/r` with null directions `n±s` oriented toward opposite coordinate ends. A time-symmetric minimum has both expansions zero; the initial slice does not determine an event horizon. Coordinate failure, poorly resolved curvature and a future trapped region require different termination labels.
10. **Benchmarks.** Recover the exact Ellis solution, its published small-amplitude unstable eigenmode and the onset of nonlinear departures under resolution refinement. For nonlinear validation reproduce published collapse and expansion cases with their profiles, gauge and boundary treatment before making long-time collapse or expansion outcome claims. The pilot tests the exact static limit and three-resolution short-time convergence for the compact perturbation family. Their Gaussian perturbations are distinct from this first compact initial-data family.

References

- [González, Guzmán and Sarbach, linear stability](https://arxiv.org/abs/0806.0608)
- [González, Guzmán and Sarbach, nonlinear evolution, especially Sec. II](https://arxiv.org/abs/0806.1370)

## Positive-energy pulse experiments

The ordinary scalar uses `Rμν = −2χ_μχ_ν + 2ψ_μψ_ν` with both fields obeying their massless wave equations. The ordinary field contributes an independent positive normal-observer density. Its equation has the same wave operator as the ghost scalar. Its contribution to the conformal metric acceleration is `−ψ_t²+ψ_x²`; the constraint additions are `r(ψ_t²+ψ_x²)` to H and `r ψ_t ψ_x` to M.

The first pulse experiment is time symmetric. Hold the candidate ghost profile fixed, prescribe a smooth compact ordinary scalar profile near a chosen radial coordinate, and set both normal scalar momenta and extrinsic curvature to zero. Reconstruct the proper radial metric from the Hamiltonian ODE `r_xx = (1−r_x²)/(2r) + r(χ_x²−ψ_x²)/2`, integrating outward from the center in both directions. The ordinary field carries positive gradient energy and can split into inward and outward components. It does not prescribe a one-way ingoing beam. A later one-way injection needs nonzero initial scalar momentum and a momentum-constraint solve, or an incoming characteristic boundary prescription with monitored constraint flux. The useful comparison pairs a no-pulse control with the same unperturbed ghost and geometric throat data, and repeats both runs at several resolutions.

### Positive-energy control comparison

With zero initial radius bump, half-domain extent 8, final conformal time 2.5, and ordinary scalar amplitude 0.04, center −1.5 and half-width 0.9, the pilot produced the following dimensionless center radii.

| Spatial intervals | No ordinary pulse | Ordinary pulse | Pulse minus control |
| ---: | ---: | ---: | ---: |
| 512 | 0.998786271 | 0.991817911 | −0.006968360 |
| 1024 | 0.999696905 | 0.992726740 | −0.006970165 |
| 2048 | 0.999924247 | 0.992953611 | −0.006970636 |

The no-pulse solution is analytically static. Its small drift and same-sign numerical expansions near the throat decrease with refinement. The controlled radius difference survives refinement. This supports an early-time response in the chosen gauge and matter model. The asymmetric pulse can displace the minimum away from x=0, so the center radius is kept distinct from the minimum areal radius. Neither the finite-time radius comparison nor raw expansion signs determine the final fate of the spacetime.
