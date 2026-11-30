"""Independent references. This module does not import or call Thorne Lab."""

import math
from decimal import Decimal, localcontext

C = 299_792_458
G = 6.67430e-11
H = 6.62607015e-34
PI = math.pi

# Positive half of the 8-point Gauss–Legendre rule.
GAUSS = (
    (0.1834346424956498, 0.3626837833783620),
    (0.5255324099163290, 0.3137066458778873),
    (0.7966664774136267, 0.2223810344533745),
    (0.9602898564975363, 0.1012285362903763),
)


def integral(function, start, end, panels=32):
    width = (end - start) / panels
    half = width / 2
    return half * math.fsum(
        weight * (function(mid - half * node) + function(mid + half * node))
        for i in range(panels)
        for mid in (start + (i + 0.5) * width,)
        for node, weight in GAUSS
    )


def static_point(x, radius, a):
    """Morris–Thorne areal-coordinate equations 17–19 plus trace identities."""
    r = math.hypot(1, x)
    phi_prime = -a / r**2
    density = -1 / r**4
    radial = -1 / r**4 + 2 * (1 - 1 / r**2) * phi_prime / r
    radial_prime = 4 / r**5 + 6 * a / r**4 - 10 * a / r**6
    tangential = radial + r / 2 * (radial_prime + (density + radial) * phi_prime)
    sphere = 1 / r**4
    radial_sphere = (density - sphere) / 2
    time_sphere = (radial + sphere) / 2
    time_radial = tangential - time_sphere + radial_sphere
    stress = C**4 / (8 * PI * G * radius**2)
    return (
        radius * r, radius * math.asinh(x), math.exp(a / r),
        density * stress, radial * stress, tangential * stress,
        (density - radial - 2 * tangential) / radius**2,
        2 * density / radius**2,
        4 * (sphere**2 + 2 * radial_sphere**2 + 2 * time_sphere**2 + time_radial**2) / radius**4,
    )


def tidal_acceleration(x, radius, a, beta, length, extent=5):
    """Hessian/warped-sphere curvature evaluated in the traveler tetrad."""
    r = math.hypot(1,x)
    gamma = math.exp(a/math.hypot(1,extent)-a/r)/math.sqrt(1-beta**2)
    beta2 = 1-gamma**-2
    normal = a*(2*x*x-1)/r**5 + a*a*x*x/r**6
    transverse = gamma**2 * (-a*x*x/r**5-beta2/r**4)
    factor = C*C*length/radius**2
    return factor*abs(normal),factor*abs(transverse)

def radial_observables(radius, a, beta, extent=5, panels=32):
    lapse = lambda x: math.exp(a / math.hypot(1, x))
    E = lapse(extent) / math.sqrt(1 - beta**2)
    local_speed = lambda x: math.sqrt(1 - (lapse(x) / E)**2)
    light = 2 * radius / C * integral(lambda x: 1 / lapse(x), 0, extent, panels)
    massive = 2 * radius / C * integral(lambda x: 1 / (lapse(x) * local_speed(x)), 0, extent, panels)
    proper = 2 * radius / (C * E) * integral(lambda x: lapse(x) / local_speed(x), 0, extent, panels)
    def null_stress(x):
        r = math.hypot(1, x)
        return (-2 / r**4 - 2 * a * (r**-3 - r**-5)) / lapse(x)
    anec = C**4 / (4 * PI * G * radius) * integral(null_stress, 0, extent, panels)
    return light, massive, proper, anec


def shooting_eigenvalue(extent, intervals):
    """Two-point ODE shooting with decaying Robin data, unlike the Rust LDL solve."""
    step = -extent / intervals
    def residual(k):
        x, y, v = extent, 1.0, -k
        def acceleration(position, value):
            return (k*k - 3 / (1 + position*position)**2) * value
        for i in range(intervals):
            x = extent + i * step
            m = x + step / 2
            a = acceleration(x, y)
            b = acceleration(m, y + step*v/2)
            w = v + step*a/2
            d = acceleration(m, y + step*w/2)
            z = v + step*b/2
            e = acceleration(x + step, y + step*z)
            y += step / 6 * (v + 2*w + 2*z + v + step*d)
            v += step / 6 * (a + 2*b + 2*d + e)
        return v / y
    lo, hi = 1.1, 1.25
    sign = residual(lo) > 0
    assert (residual(hi) > 0) != sign
    for _ in range(43):
        mid = (lo + hi) / 2
        if (residual(mid) > 0) == sign:
            lo = mid
        else:
            hi = mid
    return -((lo + hi) / 2)**2


def lens(impact, extent):
    """Finite angular advance and dimensionless null time from the first integrals."""
    if impact < 1:
        speed = lambda x: math.sqrt(1 - impact**2 / (1 + x*x))
        return (
            2 * integral(lambda x: impact / ((1 + x*x) * speed(x)), 0, extent),
            2 * integral(lambda x: 1 / speed(x), 0, extent), None,
        )
    limit = math.sqrt(1 + extent**2 - impact**2)
    r = lambda u: math.hypot(impact, u)
    x = lambda u: math.sqrt(u*u + impact*impact - 1)
    return (
        2 * integral(lambda u: impact / (r(u) * x(u)), 0, limit),
        2 * integral(lambda u: r(u) / x(u), 0, limit),
        -math.sqrt(impact**2 - 1),
    )


def lens_asymptotic_deflection(impact):
    """Nakajima–Asada elliptic integral evaluated using the arithmetic geometric mean."""
    a, b = 1.0, math.sqrt(1 - impact**-2)
    for _ in range(12):
        a, b = (a+b)/2, math.sqrt(a*b)
    return PI / a - PI


def budget():
    """Independent 70-digit decimal calculation with signed Casimir virtual work."""
    with localcontext() as ctx:
        ctx.prec = 70
        d = Decimal
        pi = d("3.1415926535897932384626433832795028841971693993751058209749445923078164")
        c, g, h = d(C), d("6.67430e-11"), d("6.62607015e-34")
        hbar = h / (2*pi)
        r, gap, coupling, wavelength = map(d, ("5.32e-7", "1e-7", "0.3", "1.064e-6"))
        stress = c**4 / (8*pi*g)
        # Integral tan substitution for the whole slice.
        energy = -4*pi*stress*r*pi
        nec = -2 * stress / r**2
        plate_energy_per_area = -pi**2*hbar*c/(720*gap**3)
        normal_nec = 4*plate_energy_per_area/gap
        matching = (normal_nec/nec).sqrt().sqrt() * gap
        # MMP 5.30 directly minimized in Planck units, then convert both terms.
        lp = (g*hbar/c**3).sqrt()
        q = coupling*r/(pi.sqrt()*lp)
        gravitational_coefficient = c**4*r**3/g
        casimir_coefficient = q*hbar*c/8
        length = 2*gravitational_coefficient/casimir_coefficient
        binding = gravitational_coefficient/length**2 - casimir_coefficient/length
        return (
            [float(x) for x in (energy, nec, normal_nec, matching)],
            [float(x) for x in (q, binding, pi*length/c, 2*r*c**4/g, h*c/wavelength)],
        )


def maxwell(diameter, wavelength, ell, extent, cells, a=0.0):
    """Independent optical-coordinate, exact-per-cell midpoint transfer integrator."""
    k = PI * diameter / wavelength
    width = 2*extent / cells
    u, v = 1.0+0j, 1j*k
    for i in range(cells):
        x = extent - (i+0.5)*width
        r = math.hypot(1, x)
        lapse = math.exp(a/r)
        dt = -width/lapse
        q = k*k - ell*(ell+1)*lapse*lapse/(r*r)
        w = math.sqrt(abs(q))
        if q > 0:
            co, si = math.cos(w*dt), math.sin(w*dt)/w
        elif q < 0:
            co, si = math.cosh(w*dt), math.sinh(w*dt)/w
        else:
            co, si = 1.0, dt
        u, v = co*u + si*v, -q*si*u + co*v
    incoming = (u+v/(1j*k))/2
    return 1/abs(incoming)**2, abs((u-v/(1j*k))/(2*incoming))**2


def maxwell_reflection_bound(diameter, wavelength, ell, a=0):
    """Single positive barrier bound using total variation of log optical wavenumber."""
    k = PI*diameter/wavelength
    top = math.exp(2*a)*ell*(ell+1)
    return (top/(2*k*k-top))**2
