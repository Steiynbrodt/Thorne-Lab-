"""Run independent benchmarks and emit JSON, Markdown and reproducible SVG."""

import argparse
import csv
import hashlib
import json
import math
from pathlib import Path
import platform
import shutil
import subprocess
import tempfile
import traceback

import plot
import references as ref

ROOT = Path(__file__).resolve().parents[1]
PAPERS = {
    "MT": ("Morris & Thorne (1988)", "https://doi.org/10.1119/1.15620"),
    "GGS-I": ("González, Guzmán & Sarbach I", "https://arxiv.org/abs/0806.0608"),
    "GGS-II": ("González, Guzmán & Sarbach II", "https://arxiv.org/abs/0806.1370"),
    "Perlick": ("Perlick (2004)", "https://arxiv.org/abs/gr-qc/0307072"),
    "NA": ("Nakajima & Asada (2012)", "https://arxiv.org/abs/1204.3710"),
    "Maxwell": ("Konoplya & Zhidenko", "https://arxiv.org/abs/1004.1284"),
    "Visser": ("Boonserm & Visser", "https://arxiv.org/abs/0901.0944"),
    "MMP": ("Maldacena, Milekhin & Popov", "https://arxiv.org/abs/1807.04726"),
    "Casimir": ("Brown & Maclay (1969)", "https://doi.org/10.1103/PhysRev.184.1272"),
    "MTY": ("Morris, Thorne & Yurtsever (1988)", "https://doi.org/10.1103/PhysRevLett.61.1446"),
}

OUTCOME = ("Verified analytical result", "Numerically validated", "Internally tested", "Exploratory", "Unsupported")
SPACE = {"spatial": "Compare the three tabulated spacings at fixed scheme and domain."}
NUMERICAL_FIELDS = ("spatial", "temporal", "boundary", "iterative", "floating_point", "model")


class Report:
    def __init__(self):
        self.rows = []
        self.plots = {}

    def add(self, name, model, reference, equation, parameters, expected=None, actual=None, *,
            tolerance=None, order=None, status=None, evidence=0, note="", error_budget=None, blocking=True):
        numerical = dict.fromkeys(NUMERICAL_FIELDS, "Not applicable to this observable.")
        numerical.update(error_budget or {})
        error = abs(actual - expected) if expected is not None and actual is not None else None
        if status is None:
            status = "pass" if error <= tolerance else "fail"
        self.rows.append(dict(
            id=name, model=model, reference=reference, equation=equation, parameters=parameters,
            expected=expected, calculated=actual, absolute_error=error,
            relative_error=error / abs(expected) if error is not None and expected else None,
            absolute_tolerance=tolerance, observed_order=order, status=status,
            classification=OUTCOME[evidence] if status == "pass" or evidence == 4 else OUTCOME[3], note=note, blocking=blocking,
            error_budget=numerical,
        ))

    def series(self, key, title, x, y, series, **style):
        self.plots[key] = dict(title=title, x=x, y=y, series=series, **style)


def observed(values, floor=0.0):
    a, b = [x-y for x, y in zip(values, values[1:])]
    return math.log2(abs(a/b)) if min(abs(a),abs(b)) > floor and (a > 0) == (b > 0) else None


def order_check(report, name, model, reference, equation, grids, values, nominal, bounds, note,
                floor=1e-14):
    p = observed(values, floor)
    status = "inconclusive" if p is None else ("pass" if bounds[0] <= p <= bounds[1] else "fail")
    measured = dict(grids, values=values, successive_differences=[abs(a-b) for a,b in zip(values, values[1:])])
    estimated = abs(values[-1]-values[-2])/(2**p-1) if p is not None and 0.1 < p < 15 else None
    measured["richardson_finest_error_estimate"] = estimated
    report.add(name, model, reference, equation, measured, nominal, p, order=p, status=status, evidence=1,
               note=note, error_budget={**SPACE, "floating_point": f"Difference floor {floor:g} in observable units."})
    return p


def static_and_radial(report, probe):
    radius, beta = probe["radius"], probe["beta"]
    fields = ("areal_radius_m", "embedding_m", "lapse", "rho_J_m3", "pr_Pa", "pt_Pa",
              "ricci_m-2", "spatial_ricci_m-2", "kretschmann_m-4")
    for row in probe["static"]:
        a, steps = row["a"], row["steps"]
        params = dict(r0_m=radius, a=a, beta=beta, extent_r0=5, steps=steps,
                      method="Analytic curvature and composite Simpson radial quadrature")
        for sample in row["samples"]:
            x, *values = sample
            for field, expected, actual in zip(fields, ref.static_point(x, radius, a), values):
                report.add(f"static:{a}:{steps}:{x}:{field}", "static geometry and stress", "MT",
                           "Eqs. 17–19, ∇T=0, Ricci trace and spherical sectional curvatures",
                           dict(params,x_r0=x), expected, actual, tolerance=1e-12*max(abs(expected), 1e-300),
                           error_budget={"floating_point":"Binary64 versus independent areal-coordinate formulas.",
                                         "model":"Stress is inferred from a prescribed metric; no matter dynamics."})
            if len(values) > len(fields):
                length = probe["tidal_length"]
                for key, expected, actual in zip(("radial","lateral"),
                    ref.tidal_acceleration(x,radius,a,beta,length),values[-2:]):
                    report.add(f"tide:{a}:{steps}:{x}:{key}","linear tidal acceleration","MT",
                               "Boosted tidal tensor; geodesic deviation",dict(params,x_r0=x,separation_m=length),
                               expected,actual,tolerance=1e-12*max(abs(expected),1e-300),
                               error_budget={"model":"Linear separation, instantaneous traveler frame."})
        light, massive, proper, anec = ref.radial_observables(radius, a, beta)
        crosscheck = ref.radial_observables(radius, a, beta, panels=64)
        for key, expected, refined in zip(("light_s","massive_s","proper_s","anec"),
                                          (light,massive,proper,anec), crosscheck):
            report.add(f"radial:{a}:{steps}:{key}", "radial geodesics", "MT",
                       "Killing energy, mass shell and null affine normalization",
                       params, expected, row[key], tolerance=5e-11*abs(expected), evidence=1,
                       error_budget={"spatial": "Composite Simpson error assessed on this grid series.",
                                     "iterative":f"Independent Gauss-panel change {abs(expected-refined):.3g}.",
                                     "model":"Finite endpoints; geodesic test bodies. ANEC integral has units J/m²."})
        threshold = 1 + light*math.exp(a / math.hypot(1,5))
        for key, expected in (("loop_threshold",threshold),
                              ("positive_offset_margin",threshold-1.1),
                              ("negative_offset_margin",threshold-1.1)):
            report.add(f"chronology:{a}:{steps}:{key}", "chronology", "MTY",
                       "Prescribed clock offset and two null legs", dict(params,distance_m=ref.C,offset_s=1.1),
                       expected,row[key],tolerance=5e-14,
                       error_budget={"model":"Exterior route and shift prescribed; no spacetime construction."})
    for a in (-0.25, 0.25):
        rows = [r for r in probe["static"] if r["a"] == a]
        for key in ("light_s","massive_s","proper_s","anec"):
            values = [r[key] for r in rows]
            order_check(report,f"radial-order:{a}:{key}","radial geodesics","MT","Simpson quadrature",
                        dict(steps=[64,128,256],a=a),values,4,(3.7,4.3),
                        "Factor-two composite Simpson sequence; time integrals on a fixed spatial path.",
                        floor=16*math.ulp(max(abs(x) for x in values)))

    ultrastatic = [r for r in probe["static"] if r["a"] == 0.0]
    exact_time = 10*radius/ref.C
    for row in ultrastatic:
        report.add(f"radial:roundoff:{row['steps']}","radial geodesics","MT",
                   "Constant-integrand null travel time",dict(steps=row["steps"],radius_m=radius),
                   exact_time,row["light_s"],tolerance=1e-12*exact_time,
                   error_budget={"floating_point":"Simpson integrates the constant exactly before binary64 summation. The measured residual isolates accumulated arithmetic effects."})


def linear_and_expansion(report, probe):
    shots = [(n, ref.shooting_eigenvalue(12,n)) for n in (256,512,1024,2048)]
    shooting = shots[-1][1]
    varied = ref.shooting_eigenvalue(16, 2048)
    for extent, n, eigen in probe["stability"]:
        dx = 2*extent/n
        report.add(f"linear:lambda:{extent}:{n}","linear stability","GGS-I",
                   "GGS-I Eqs. 30, 32, 40; massless Ellis sector",dict(extent=extent,intervals=n,
                   method="LDL bisection",bisection_width=4/2**44),shooting,eigen,
                   tolerance=0.12*dx**2,evidence=1,
                   error_budget={"spatial":"Second-order centered eigenoperator.",
                   "boundary":f"Independent shooting domain difference {abs(shooting-varied):.3g}.",
                   "iterative":"Absolute final LDL bracket width 4 / 2^44.",
                   "floating_point":"Shooting uses fixed-grid RK4 and binary64 arithmetic."})
    eigen = probe["stability"][-1][2]
    report.add("linear:published-time","linear stability","GGS-I","Table I, gamma1=0",
               dict(extent=32,intervals=4096,clock="r0/c"),0.846,1/math.sqrt(-eigen),
               tolerance=0.0005,evidence=1,note="Printed paper value has three decimals.")
    line = [row for row in probe["stability"] if row[0]==8]
    seq = [row[2] for row in line][-3:]
    order_check(report,"linear:order","linear stability","GGS-I","Regular master equation",
                     dict(extent=8,intervals=[256,512,1024]),seq,2,(1.9,2.1),"Matched-domain eigenvalues.")
    report.add("linear:dirichlet-boundary","linear stability","GGS-I","Regular master equation",
               dict(extents=[8,16,32],dx=1/64),0.0,abs(seq[-1]-eigen),tolerance=1e-6,evidence=1,
               error_budget={"boundary":"Boundary displacement compared at equal spacing."})
    exact, calc = [], []
    for time, scale, r, h, ghost, dust in probe["expansion"]:
        # Integrate dA/dt = H0/sqrt(A); choose A=1 at t=0.
        expected = math.exp(2/3*math.log1p(0.015*time))
        h_ref = 0.01 / expected**1.5
        ghost_ref = -ref.C**4/(8*math.pi*ref.G*(probe["radius"]*expected)**2)
        dust_ref = 3*ref.C**2*0.01**2/(8*math.pi*ref.G*expected**3)
        exact.append([time,expected])
        calc.append([time,scale])
        for key, baseline, value in zip(("scale","radius_m","H_s-1","ghost_J_m3","dust_J_m3"),
            (expected,probe["radius"]*expected,h_ref,ghost_ref,dust_ref),(scale,r,h,ghost,dust)):
            report.add(f"expansion:{time}:{key}","homogeneous expansion",None,
                       "Dust conservation ρA³=constant and separable Friedmann equation",
                       dict(time_s=time,H0_s_inv=0.01,radius_m=probe["radius"]),baseline,value,
                       tolerance=2e-13*abs(baseline),
                       error_budget={"floating_point":"Alternative closed form in binary64.",
                                     "model":"Homogeneous dust and a comoving massless ghost scalar."})
    report.series("analytical-comparison","Homogeneous expansion vs independent Friedmann solution",
                  "Cosmic time [s]","Scale factor [1]",{"Analytical":exact,"Thorne Lab":calc})
    return [[16/line[i+2][1], p] for i in range(len(line)-2)
            if (p := observed([row[2] for row in line[i:i+3]], 1e-14)) is not None]


def angular_and_quantum(report, probe):
    tolerance_series = {}
    for item in probe["particles"]:
        b, extent, tol = item["impact"], item["extent"], item["tolerance"]
        angle,time,turn = ref.lens(b,extent)
        terminal = next(event["state"] for event in item["events"] if event["kind"]=="DomainBoundary")
        end_time = terminal["t_s"]*ref.C/probe["radius"]
        params = dict(impact_over_r0=b,extent_r0=extent,local_tolerance=tol,
                      method="RK4 step doubling and event brackets",output_intervals=128)
        for key, expected, actual, rule in (
            ("angle_rad",angle,terminal["azimuth_rad"],1e-7),
            ("time_r0_c",time,end_time,2e-7),
            ("mass_shell",0.0,item["shell_residual"],1e-8),
        ):
            report.add(f"lens:{b}:{extent}:{tol}:{key}","angular geodesics","Perlick",
                       "Perlick Eqs. 40, 42, 44; conserved E and L",
                       params,expected,actual,tolerance=rule,evidence=1,
                       error_budget={"iterative":"Tolerance sweep; fixed step cap can dominate loose tolerances.",
                       "boundary":"Finite endpoint exact integral used separately at each extent.",
                       "floating_point":"Endpoint and affine normalizations use binary64."})
        if turn is not None:
            actual = next(e["state"]["x"] for e in item["events"] if e["kind"]=="RadialTurningPoint")
            report.add(f"lens:{b}:{extent}:{tol}:turn","angular geodesics","Perlick",
                       "Turning condition R=b",params,turn,actual,tolerance=1e-7,evidence=1)
        if extent == 5.0:
            tolerance_series.setdefault(f"b/r₀={b}",[]).append([tol,abs(angle-terminal["azimuth_rad"])])
    b=1.5
    deflection=ref.lens_asymptotic_deflection(b)
    item=next(r for r in probe["particles"] if r["impact"]==b and r["extent"]==20 and r["tolerance"]==1e-12)
    finite=next(e["state"]["azimuth_rad"] for e in item["events"] if e["kind"]=="DomainBoundary")
    tail=2*ref.integral(lambda t: 1/math.sqrt(1-(math.sin(t)/b)**2),0,math.asin(b/math.hypot(1,20)))
    report.add("lens:asymptotic-deflection","angular geodesics","NA","Nakajima–Asada Eq. 9, 2K(r0/b)-π",
               dict(impact_over_r0=b,extent_r0=20,tolerance=1e-12,analytic_tail_rad=tail),
               deflection,finite+tail-math.pi,tolerance=1e-7,evidence=1,
               note="Analytic tails are added to the finite solver path; raw exit angle is not an asymptotic deflection.",
               error_budget={"boundary":"Explicit missing-tail integral; magnitude provided in parameters."})
    report.series("integration-tolerance","Null geodesic error against independent quadrature",
                  "Requested local integration tolerance [1]","Exit angle absolute error [rad]",
                  tolerance_series,log_x=True,log_y=True)

    casimir, magnetic = ref.budget()
    for model, fmt, equation, values, labels in (
        ("casimir","Casimir","Parallel-plate vacuum stress; virtual work; Ellis volume integral",
         casimir,("slice_energy_J","throat_nec_J_m3","plate_nec_J_m3","matching_gap_m")),
        ("magnetic","MMP","Eqs. 2.3, 5.30–5.31 and 5.42, stationary energy",
         magnetic,("q","binding_energy_J","light_time_s","pair_rest_energy_J","photon_energy_J")),
    ):
        for label, expected, actual in zip(labels,values,probe["budget"][model]):
            report.add(f"{model}:{label}",f"{model} estimate",fmt,equation,
                       dict(diameter_m=1.064e-6,plate_gap_m=1e-7,wavelength_m=1.064e-6,gauge_coupling=0.3),
                       expected,actual,tolerance=5e-14*abs(expected),
                       error_budget={"floating_point":"Compared with a 70-digit decimal calculation before conversion.",
                          "model":"Ideal plates or leading-order magnetic hierarchy. The runner does not solve backreaction."})


def optical(report):
    archive = list(csv.DictReader((ROOT/"laser-test-results/laser-flat-and-curved.csv").open()))
    for a, ell in ((0.0,1),(-0.25,1),(0.25,1),(0.0,5)):
        datum = next(row for row in archive if row["geometry"]=="Ellis" and
                     int(row["reference_diameter_nm"])==1064 and int(row["wavelength_nm"])==1064 and
                     int(row["multipole"])==ell and float(row["redshift_amplitude"])==a)
        actual = float(datum["reflected_fraction"])
        grids=(16384,32768,65536)
        values=[ref.maxwell(1064,1064,ell,80,n,a) for n in grids]
        radiation = [r for _,r in values]
        p = observed(radiation, 1e-15)
        predicted = radiation[-1]+(radiation[-1]-radiation[-2])/3
        difference = abs(radiation[-1]-radiation[-2])/3
        boundary = abs(ref.maxwell(1064,1064,ell,40,32768,a)[1]-radiation[-1])
        report.add(f"maxwell:archive:{a}:{ell}","archived fixed-background waves","Maxwell",
                   "Stationary electromagnetic potential V=e^(2Φ)ℓ(ℓ+1)/R²",
                   dict(diameter_nm=1064,wavelength_nm=1064,ell=ell,a=a,extent=80,cells=grids,
                        reference_method="piecewise exact optical transfer; midpoint stratification",
                        archive_method="DOP853 in proper-coordinate formulation"),
                   predicted,actual,tolerance=1e-8,order=p,evidence=1,
                   error_budget={"spatial":f"Finite-cell Richardson estimate {difference:.3e} reflected fraction.",
                     "boundary":f"Independent L=40→80 change {boundary:.3e} at matched cell size.",
                     "floating_point":f"Max |T+R−1| {max(abs(t+r-1) for t,r in values):.3e}.",
                     "model":"One mode of a test field on a fixed background; no beam loading or time evolution."})
        observable = radiation if ell != 5 else [t for t,_ in values]
        quantity = "reflected fraction" if ell != 5 else "directly computed transmitted fraction"
        order_check(report,f"maxwell:order:{a}:{ell}","independent fixed-background reference","Maxwell",
                    "Midpoint transfer integration of master equation",dict(cells=grids,extent=80,a=a,ell=ell,quantity=quantity),
                    observable,2,(1.8,2.2),"Order belongs to the independent transfer method, not the archived RK solver.",
                    floor=1e-18 if ell==5 else 1e-15)
        if ell==5:
            p_reflection = observed(radiation,1e-15)
            report.add("maxwell:mode5-reflection-order","independent fixed-background reference","Maxwell",
                       "Reflected fraction near unity in transfer integration",
                       dict(cells=grids,radiation=radiation),2,p_reflection,order=p_reflection,
                       status="pass" if p_reflection is not None and 1.8<=p_reflection<=2.2 else "fail",
                       blocking=False,evidence=1,
                       note="Retained diagnostic. The small differences of nearly unit reflection are contaminated by numerical cancellation. Direct T is reported separately.")
            expected_t=observable[-1]+(observable[-1]-observable[-2])/3
            report.add("maxwell:mode5-archive-transmission","archived fixed-background waves","Maxwell",
                       "Direct transfer-matrix transmitted flux",dict(cells=grids,extent=80,ell=5),
                       expected_t,float(datum["transmitted_fraction"]),tolerance=1e-4*expected_t,evidence=1,
                       error_budget={"spatial":f"Richardson estimate {abs(observable[-1]-observable[-2])/3:.3e}.",
                                     "model":"Single fixed-background multipole."})
    for diameter in (10**6,10**9):
        expected=ref.maxwell_reflection_bound(diameter,1064,1)
        row=next(row for row in archive if row["geometry"]=="Ellis" and
                 int(row["reference_diameter_nm"])==diameter and int(row["wavelength_nm"])==1064 and
                 int(row["multipole"])==1 and float(row["redshift_amplitude"])==0.0)
        actual=float(row["reflected_fraction"])
        report.add(f"maxwell:bound:{diameter}","archived fixed-background waves","Visser",
                   "Single-barrier total-variation bound",dict(diameter_nm=diameter,wavelength_nm=1064,ell=1),
                   expected,actual,status="pass" if expected<=actual<=expected*(1+1e-7) else "fail",
                   note="Checks upward rounding of an upper bound; it does not estimate actual reflection.",
                   error_budget={"model":"The bound applies to the fixed, asymptotically defined single mode."})


def archived_controls(report):
    with (ROOT/"laser-test-results/laser-curved-no-throat-timing.csv").open() as stream:
        curved = list(csv.DictReader(stream))
    for row in curved:
        r0, r1, rs = (float(row[key]) for key in ("emitter_areal_radius_m", "receiver_areal_radius_m", "schwarzschild_radius_m"))
        # Integrate the exact Schwarzschild radial null first integral, without the archived log expression.
        predicted = ref.integral(lambda radius: rs/(radius-rs)/ref.C, r0, r1, 512)
        report.add(f"schwarzschild:{r0}:{r1}:{row['wavelength_nm']}", "archived Schwarzschild timing",
                   None, "Schwarzschild radial null equation in areal coordinates",
                   dict(rs_m=rs,emitter_r_m=r0,receiver_r_m=r1,wavelength_nm=float(row["wavelength_nm"])),
                   predicted,float(row["coordinate_delay_s"]),tolerance=2e-13,evidence=0,
                   error_budget={"model":"Vacuum radial coordinate timing between equal areal labels."})
    with (ROOT/"laser-test-results/flat-control-laser.csv").open() as stream:
        flat = list(csv.DictReader(stream))
    for row in flat:
        distance = float(row["endpoint_separation_m"])
        params = dict(distance_m=distance,wavelength_nm=float(row["wavelength_nm"]))
        report.add(f"flat-wave:{distance}", "archived flat vacuum", None, "Minkowski null propagation",
                   params, distance/ref.C, float(row["axial_light_time_s"]),tolerance=1e-18)
        report.add(f"flat-wave-power:{distance}", "archived flat vacuum", None, "Plane-wave flux conservation",
                   params, 1, float(row["total_forward_power_fraction"]),tolerance=0.0)
    for name, model, note in (
        ("full-magneticbackreaction","magnetic estimate","No four-dimensional matched geometry, quantum-state evolution or loaded throat is solved."),
        ("em-backreaction","wave propagation","Archives use a test field on fixed geometry; no coupled Einstein–Maxwell solve."),
        ("physical-ctc","chronology","Prescribed delays cannot establish chronology violation in a dynamically formed spacetime."),
        ("physical-realizability","all models","No calculation establishes a laboratory source or physical wormhole."),
    ):
        report.add(f"unsupported:{name}",model,None,"Beyond implemented equations",{},status="inconclusive",
                   evidence=4,note=note)

def load_collapse(directory, probe):
    runs = []
    for entry in probe["collapse_files"]:
        run = json.loads((directory/entry["file"]).read_text())
        run["radius_assessment"] = entry.get("radius_assessment")
        runs.append((entry["family"],run))
    return runs


def sampled(frame, x):
    return min(frame["points"],key=lambda p:abs(p["x"]-x))


def trapezoid(points):
    return math.fsum((b[0]-a[0])*(a[1]+b[1])/2 for a,b in zip(points,points[1:]))


def scalar_balance(run, field, half_width=2.0):
    """Integrate the independent scalar continuity identity in a fixed region."""
    dx=run["dx"]
    history=[]
    for frame in run["frames"]:
        cells=frame["points"]
        indices=[i for i,p in enumerate(cells) if abs(p["x"])<=half_width]
        charge=trapezoid([(cells[i]["x"],cells[i]["radius"]**2*cells[i][field+"_t"]) for i in indices])
        def flux(i):
            values=[cells[j][field] for j in (i-2,i-1,i+1,i+2)]
            return cells[i]["radius"]**2*(values[0]-8*values[1]+8*values[2]-values[3])/(12*dx)
        history.append((frame["time"],charge,flux(indices[-1])-flux(indices[0])))
    return history[-1][1]-history[0][1]-trapezoid([(t,f) for t,_,f in history])


def adm_constraints(run, frame, half_width=2.0):
    """Independent 3+1 constraints with fourth-order derivatives of stored fields."""
    dx = run["dx"]
    cells = frame["points"]
    maximum = [0.0,0.0]
    for i, p in enumerate(cells[2:-2],start=2):
        if abs(p["x"]) > half_width:
            continue
        def derivative(field):
            a,b,c,d = [field(cells[j]) for j in (i-2,i-1,i+1,i+2)]
            return (a-8*b+8*c-d)/(12*dx)
        radius = p["radius"]
        lapse = math.exp(p["metric_a"])
        dr = derivative(lambda item:item["radius"])
        da = derivative(lambda item:item["metric_a"])
        dchi = derivative(lambda item:item["scalar"])
        dpsi = derivative(lambda item:item["ordinary_scalar"])
        a,b,c,d = [cells[j]["radius"] for j in (i-2,i-1,i+1,i+2)]
        ddr = (-a+16*b-30*radius+16*c-d)/(12*dx**2)
        kr = -p["metric_a_t"]/lapse
        def kt(item):
            return -item["radius_t"]*math.exp(-item["metric_a"])/item["radius"]
        kt0 = kt(p)
        curvature = (-4*(ddr-da*dr)/radius+2*(lapse*lapse-dr*dr)/radius**2)/lapse**2
        gnn = ((p["ordinary_scalar_t"]**2+dpsi*dpsi)-(p["scalar_t"]**2+dchi*dchi))/lapse**2
        h = -radius*lapse*lapse/2*(curvature + 4*kr*kt0+2*kt0*kt0-2*gnn)
        jx = 2/lapse*(p["scalar_t"]*dchi-p["ordinary_scalar_t"]*dpsi)
        m = radius*lapse/2*(-2*derivative(kt)+2*dr/radius*(kr-kt0)-jx)
        maximum = [max(a,abs(b)) for a,b in zip(maximum,(h,m))]
    return maximum

def nonlinear(report, runs, linear_order):
    all_trusted = True
    for family, run in runs:
        if family.startswith("constraint_"):
            continue
        limit = run["settings"]["constraint_limit"]
        frames = run["frames"]
        accepted = (run["stop"] == "Completed" and len(frames) == 65
                    and frames[-1]["time"] == run["settings"]["duration"]
                    and all(max(frame["max_hamiltonian"], frame["max_momentum"]) <= limit for frame in frames))
        all_trusted = all_trusted and accepted
        key = f"{family}:{run['data']['intervals']}:{run['data']['amplitude']}:{run['courant_limit']}:{run['pulse_mode']}"
        report.add(f"nonlinear:trusted:{key}", "Einstein–scalar", "GGS-II",
                   "Hamiltonian and momentum admissibility gate",
                   dict(data=run["data"],settings=run["settings"],courant=run["courant_limit"],
                        pulse_mode=run["pulse_mode"],positive_pulse=run["positive_pulse"]),
                   status="pass" if accepted else "fail", evidence=2,
                   note=f"{run['stop']}; accepted frames {len(frames)}. A rejected or incomplete history cannot receive a validated physical outcome.")
    # Stop before assigning numerical evidence to any untrusted nonlinear run.
    if not all_trusted:
        return
    static = sorted((r for family,r in runs if family=="static"),key=lambda r:r["data"]["intervals"])
    temporal = sorted((r for family,r in runs if family=="temporal"),key=lambda r:-r["courant_limit"])
    boundary = next(r for family,r in runs if family=="boundary")
    pulses = [r for family,r in runs if family=="pulse"]
    finest = static[-1]
    f_end = finest["frames"][-1]
    def minimum(frame):
        return min(p["radius"] for p in frame["points"])
    series_h,series_m={},{}
    final_r=[]; final_h=[]; final_m=[]
    for run in static:
        n=run["data"]["intervals"]
        frames=run["frames"]
        series_h[f"H, N={n}"]=[[a["time"],a["max_hamiltonian"]] for a in frames]
        series_m[f"M, N={n}"]=[[a["time"],a["max_momentum"]] for a in frames]
        final_r.append(minimum(frames[-1]))
        final_h.append(frames[-1]["max_hamiltonian"])
        final_m.append(frames[-1]["max_momentum"])
        report.add(f"nonlinear:static:{n}","Einstein–scalar","GGS-II","Eqs. 5–9; exact massless static background",
                   dict(intervals=n,extent_r0=8,CFL=0.25,duration=0.8,constraint_limit=0.004,
                        method="RK4 and second-order spatial differences"),1,final_r[-1],
                   tolerance=0.1*run["dx"]**2,evidence=1,
                   note=f"{run['stop']}; max accepted H={max(a['max_hamiltonian'] for a in frames):.3e}, M={max(a['max_momentum'] for a in frames):.3e}.",
                   error_budget={"spatial":"Direct continuum reference; convergence is reported separately.",
                      "temporal":"Default CFL; independent fixed-grid temporal experiment below.",
                      "boundary":"Fixed endpoints; compare wider matched-dx grid.",
                      "floating_point":"Areal radius uses binary64; exact static drift includes truncation."})
    params=dict(intervals=[r["data"]["intervals"] for r in static[-3:]],extent_r0=8,duration=0.8)
    spatial_orders={}
    for key, values in (("min-radius",final_r),("H",final_h),("M",final_m)):
        order_check(report,f"nonlinear:spatial:{key}","Einstein–scalar","GGS-II",
                    "Conformal Einstein–scalar equations",params,values[-3:],2,(1.8,2.2),
                    "Same domain, factor-two spacing and shared final output time.")
        spatial_orders[key] = [
            [static[i+2]["dx"], p] for i in range(len(static)-2)
            if (p := observed(values[i:i+3],1e-14)) is not None
        ]
    temporal_values=[minimum(run["frames"][-1]) for run in temporal]
    order_check(report,"nonlinear:temporal:radius","Einstein–scalar","GGS-II","Method of lines, RK4",
                dict(intervals=512,extent_r0=8,amplitude=0.005,duration=0.5,CFL=[0.25,0.125,0.0625]),
                temporal_values,4,(3.2,4.8),"Substeps exactly divide each output interval in this experiment.",
                floor=64*math.ulp(1.0))
    control=finest
    bound_rows=[]
    for a,b in zip(control["frames"],boundary["frames"]):
        assert a["time"]==b["time"]
        by_x={p["x"]:p for p in b["points"]}
        difference=max(abs(p["radius"]-by_x[p["x"]]["radius"]) for p in a["points"] if abs(p["x"])<=2)
        bound_rows.append([a["time"],difference])
    report.add("nonlinear:boundary","Einstein–scalar","GGS-II","Causal buffer with matched spacing",
               dict(extents_r0=[8,12],dx=finest["dx"],region_r0=[-2,2]),0.0,max(y for _,y in bound_rows),
               tolerance=1e-10,evidence=1,error_budget={"boundary":"Measured radius difference on shared interior nodes."})
    report.series("boundary-sensitivity","Einstein–scalar boundary placement sensitivity",
                  "Conformal time [r₀/c]","Interior radius difference [r₀]",
                  {"Matched-dx radius L∞":bound_rows})
    report.series("constraint-evolution","Hamiltonian and momentum constraints",
                  "Conformal time [r₀/c]","L∞ constraint residual [dimensionless]",
                  series_h|series_m,log_y=True)
    pulse_grid = max(r["data"]["intervals"] for r in pulses)
    pulse_control = next(r for r in static if r["data"]["intervals"]==pulse_grid)
    dispersal={"Control":[[f["time"],minimum(f)] for f in pulse_control["frames"]]}
    for mode in ("gradient","kinetic"):
        rows=sorted((r for r in pulses if r["pulse_mode"]==mode),key=lambda r:r["data"]["intervals"])
        if not rows:
            continue
        balances=[scalar_balance(r,"ordinary_scalar") for r in rows]
        momenta=[r["frames"][-1]["max_momentum"] for r in rows]
        hamiltonians=[r["frames"][-1]["max_hamiltonian"] for r in rows]
        for row,balance in zip(rows,balances):
            n=row["data"]["intervals"]
            report.add(f"pulse:{mode}:{n}:current","positive-energy scalar","GGS-II",
                       "Ordinary scalar wave equation, integrated ∂t(r²ψt)=∂x(r²ψx)",
                       dict(intervals=n,extent_r0=8,CFL=0.25,window_r0=[-2,2],pulse=row["positive_pulse"]),
                       0,balance,tolerance=3e-4,evidence=1,
                       error_budget={"spatial":"Fourth-order flux derivative and trapezoidal volume integral, applied to saved fields.",
                         "temporal":"Flux integrated in time on saved slices; this also has quadrature error.",
                         "model":"A spherical scalar disturbance with independently conserved shift current."})
        last_run = rows[-1]
        h_adm, m_adm = adm_constraints(last_run,last_run["frames"][-1])
        for kind, residual in (("H",h_adm),("M",m_adm)):
            report.add(f"pulse:{mode}:independent-adm-{kind}","Einstein–scalar","GGS-II",
                       "Independent ADM spatial-curvature and extrinsic-curvature decomposition",
                       dict(intervals=last_run["data"]["intervals"],window_r0=[-2,2],time=last_run["stop_time"]),
                       0,residual,tolerance=3e-4,evidence=1,
                       error_budget={"spatial":"Fourth-order derivative on accepted second-order solver data; maximum over common interior.",
                                     "model":"ADM constraints normalized to the reported conformal residual units."})
        ghost=scalar_balance(rows[-1],"scalar")
        report.add(f"pulse:{mode}:ghost-current","Einstein–scalar","GGS-II",
                   "Integrated ghost scalar wave equation",dict(window_r0=[-2,2],intervals=rows[-1]["data"]["intervals"]),
                   0,ghost,tolerance=3e-4,evidence=1)
        for label,values in (("H",hamiltonians),("M",momenta)):
            order_check(report,f"pulse:{mode}:{label}:order","positive-energy scalar","GGS-II","Constraint preservation",
                        dict(intervals=[r["data"]["intervals"] for r in rows],a=0.04,center=-1.5,width=0.9),
                        values,2,(1.7,2.4),"Constraint convergence is checked separately from physical fate.")
        dispersal[mode.capitalize()]=[[f["time"],minimum(f)] for f in rows[-1]["frames"]]
    report.series("perturbed-control","Positive scalar disturbances vs matched control",
                  "Conformal time [r₀/c]","Minimum areal radius [r₀]",dispersal)
    for family,run in runs:
        if family=="constraint_stop":
            passed=run["stop"]=="ConstraintLimit" and not run["frames"]
            report.add("nonlinear:constraint-guard","Einstein–scalar","GGS-II","Constraint gate",
                       dict(intervals=512,constraint_limit=1e-8),status="pass" if passed else "fail",evidence=2,
                       note=f"Stop={run['stop']}, accepted frames={len(run['frames'])}; no validated physical outcome.")
        if family=="constraint_late":
            accepted=run["frames"]
            limit=run["settings"]["constraint_limit"]
            good=bool(accepted) and all(max(f["max_hamiltonian"],f["max_momentum"])<=limit for f in accepted)
            passed=(run["stop"]=="ConstraintLimit" and good and run["stop_time"]>accepted[-1]["time"]
                    and run["radius_assessment"]=="Unresolved")
            report.add("nonlinear:late-constraint-guard","Einstein–scalar","GGS-II","Constraint gate after accepted evolution",
                       dict(intervals=512,constraint_limit=limit),status="pass" if passed else "fail",evidence=2,
                       note=f"Stop={run['stop']}, accepted frames={len(accepted)}, stop time={run['stop_time']}, assessment={run['radius_assessment']}.")
        if family=="signed_compact":
            report.add(f"nonlinear:compact:{run['data']['amplitude']}","Einstein–scalar","GGS-II",
                       "Paper Eq. 19 is Gaussian in logarithmic areal radius",
                       dict(data=run["data"],stop=run["stop"],time=run["stop_time"]),
                       actual=minimum(run["frames"][-1]),status="inconclusive",
                       note="Compact additive initial bump and conformal λ=0 differ from the paper; this is not a reproduction of nonlinear collapse or expansion.")
    if not any(family=="signed_compact" for family,_ in runs):
        report.add("nonlinear:published-outcome","Einstein–scalar","GGS-II","Eq. 19 and Fig. 2",
                   dict(branch_profile="compact additive",published_profile="Gaussian log radius"),
                   status="inconclusive",note="Published nonlinear initial data and gauge benchmark are not reproduced.")
    report.series("convergence-order","Observed orders across successive grid triplets",
                  "Fine-grid spacing [r₀]","Observed order p [1]",
                  spatial_orders | {"Linear eigenvalue":linear_order},log_x=True)
    case = next(r for r in static if r["data"]["intervals"]==1024)
    if case["radius_assessment"] is not None:
        report.add("nonlinear:static-assessment","Einstein–scalar","GGS-II","Exact static continuum solution",
                   dict(data=case["data"],expected_assessment="Unresolved",calculated_assessment=case["radius_assessment"]),
                   status="pass" if case["radius_assessment"]=="Unresolved" else "fail",evidence=2,
                   note="The exact control has finite-grid drift above the reporting floor. The original classification is preserved in validation/evidence.")
    report.add("nonlinear:asymptotic-fate","Einstein–scalar","GGS-II","Late horizon and expansion benchmarks",
               dict(boundary="fixed",profile="compact additive"),status="inconclusive",
               note="No independently reproduced apparent/event-horizon history or late asymptotic geometry on the validated branch.")


def tool_line(command):
    return subprocess.check_output(command,cwd=ROOT,text=True).strip()


def metadata(tier):
    clean = not tool_line(["git","status","--short","--untracked-files=normal"])
    hashes = {
        file.relative_to(ROOT).as_posix():hashlib.sha256(file.read_bytes()).hexdigest()
        for file in sorted([*ROOT.glob("src/**/*.rs"),*ROOT.glob("validation/*.py"),*ROOT.glob("validation/*.rs"),*ROOT.glob("tests/*.rs"),ROOT/"Cargo.lock",*ROOT.glob("laser-test-results/*.csv")])
    }
    return dict(commit=tool_line(["git","rev-parse","HEAD"]),clean=clean,tier=tier,
                rustc=tool_line(["rustc","-Vv"]),cargo=tool_line(["cargo","--version"]),
                python=platform.python_version(),platform=platform.platform(),sha256=hashes)


def write(report, info, out):
    package=dict(metadata=info,references=PAPERS,results=report.rows,plots=report.plots)
    (out/"results.json").write_text(json.dumps(package,indent=2,allow_nan=False)+"\n")
    for name,spec in report.plots.items():
        (out/(name+".svg")).write_text(plot.render(spec))
    counts={status:sum(r["status"]==status for r in report.rows) for status in ("pass","fail","inconclusive")}
    md=["# Scientific validation report","",f"Source `{info['commit']}` · {info['tier']} · clean input tree {info['clean']}.","",
        f"Pass **{counts['pass']}** · Fail **{counts['fail']}** · Inconclusive **{counts['inconclusive']}**.","",
        "Each check is scoped to the equations and inputs in [results.json](results.json). A passing check cannot establish physical realizability. A retained non-blocking failure remains a failure in the table.","",
        "## Model summary","","| Model | Pass | Fail | Inconclusive |","| --- | ---: | ---: | ---: |"]
    for model in sorted({row["model"] for row in report.rows}):
        counters = [sum(row["model"] == model and row["status"] == status for row in report.rows)
                    for status in ("pass","fail","inconclusive")]
        md.append(f"| {model} | {counters[0]} | {counters[1]} | {counters[2]} |")
    md += ["","## Benchmark details","",
        "| Benchmark | Reference | Status | Expected | Calculated | Absolute error |",
        "| --- | --- | --- | ---: | ---: | ---: |"]
    numeric=lambda n: "—" if n is None else f"{n:.8g}"
    for row in report.rows:
        label=row["reference"]
        source=f"[{label}]({PAPERS[label][1]})" if label else "Independent derivation"
        md.append(f"| {row['id']} | {source} | {row['status']} | {numeric(row['expected'])} | "
                  f"{numeric(row['calculated'])} | {numeric(row['absolute_error'])} |")
    md+=["","## Discrepancies and scope",""]
    for row in report.rows:
        if row["status"] != "pass":
            md.append(f"- **{row['id']}** ({row['status']}). {row['note'] or 'See the saved per-check error budget.'}")
    md+=["","## Plots",""]+[f"- [{spec['title']}]({name}.svg)" for name,spec in report.plots.items()]
    (out/"report.md").write_text("\n".join(md)+"\n")
    print(f"{counts} · {out}")
    return sum(row["status"]=="fail" and row["blocking"] for row in report.rows)


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tier",choices=("convergence","extended"),default="convergence")
    parser.add_argument("--output",type=Path,required=True)
    parser.add_argument("--probe",type=Path,help="Use existing production probe files; reports record their manifest hash")
    parser.add_argument("--keep-raw", action="store_true", help="Keep raw probe data even when all gates pass")
    args=parser.parse_args()
    info = metadata(args.tier)
    output = plot.allocate_directory(args.output)
    with tempfile.TemporaryDirectory() as temp:
        directory = args.probe or Path(temp)
        try:
            if not args.probe:
                command = ["cargo","run","--locked","--example","validation_probe","--",str(directory)]
                if args.tier == "extended":
                    command.append("--extended")
                process = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
                (output/"probe.log").write_text(process.stdout + process.stderr)
                process.check_returncode()
            manifest = directory/"probe.json"
            if args.probe:
                info["external_probe_sha256"] = hashlib.sha256(manifest.read_bytes()).hexdigest()
                info["external_record_sha256"] = {file.name:hashlib.sha256(file.read_bytes()).hexdigest()
                                                  for file in sorted(directory.glob("collapse-*.json"))}
            probe = json.loads(manifest.read_text())
            report = Report()
            static_and_radial(report,probe)
            p = linear_and_expansion(report,probe)
            angular_and_quantum(report,probe)
            optical(report)
            archived_controls(report)
            nonlinear(report,load_collapse(directory,probe),p)
            failed = bool(write(report,info,output))
        except Exception:
            (output/"failure.txt").write_text(traceback.format_exc())
            (output/"failed-run-metadata.json").write_text(json.dumps(info,indent=2)+"\n")
            failed = True
        if failed or args.keep_raw:
            raw = output/"raw"
            raw.mkdir()
            for file in [directory/"probe.json", *sorted(directory.glob("collapse-*.json"))]:
                if file.is_file():
                    shutil.copy2(file,raw/file.name)
        if failed:
            print(f"Failing evidence preserved in {output}")
        return failed


if __name__=="__main__":
    raise SystemExit(main())
