"""Reproduce the spherical validation tables using a built Thorne Lab binary."""

import argparse
import csv
import io
import json
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from tempfile import TemporaryDirectory


def read_trace(binary, path):
    trace = subprocess.run(
        [binary, "collapse-trace", str(path), "--emitter=-1", "--receiver=1", "--launch=0.25"],
        check=True, capture_output=True, text=True,
    )
    status = trace.stderr.split(" · ", 1)[0].strip()
    samples = list(csv.DictReader(io.StringIO(trace.stdout)))
    frequency = samples[-1]["frequency_ratio"] if status == "Received" else ""
    return status, frequency


def run_case(binary, case):
    kind, order, extent, intervals, amplitude, duration, boundary = case
    command = [
        binary, "collapse", "--spatial-order", order, "--extent", str(extent),
        "--intervals", str(intervals), "--amplitude", str(amplitude), "--duration",
        str(duration), "--boundary", boundary,
    ]
    if kind == "gaussian":
        command += ["--profile", "gaussian-log-radius", "--width", "0.5"]
    if kind == "incoming":
        command += ["--pulse-mode", "incoming", "--pulse-amplitude", "0.008",
                    "--pulse-width", "0.9", "--pulse-center=-2"]
    with TemporaryDirectory() as temporary:
        path = Path(temporary) / "record.json"
        process = subprocess.run(command + ["--record", str(path)], capture_output=True, text=True)
        if not path.exists():
            raise RuntimeError(process.stderr)
        run = json.loads(path.read_text())
        frames = run["frames"]
        first, last = frames[0], frames[-1]
        trace = read_trace(binary, path) if kind in ("incoming", "control") else ("", "")
    return (
        *case, run["stop"], run["stop_time"],
        min(point["radius"] for point in first["points"]),
        min(point["radius"] for point in last["points"]),
        first["max_hamiltonian"], first["max_momentum"],
        max(frame["max_hamiltonian"] for frame in frames),
        max(frame["max_momentum"] for frame in frames), *trace,
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", default="target/debug/thorne-lab")
    parser.add_argument("--jobs", default=3, type=int)
    parser.add_argument("output", type=Path)
    option = parser.parse_args()
    binary = str(Path(option.binary).resolve())
    cases = [
        ("static", order, 8, n, 0, 0.8, "fixed")
        for order in ("second", "fourth") for n in (256, 512, 1024)
    ]
    cases += [
        ("gaussian", "fourth", 16, n, amplitude, 8, "fixed")
        for amplitude in (-0.001, 0.001) for n in (1024, 2048, 4096)
    ]
    cases += [
        (kind, "fourth", extent, n, 0, 3.0, boundary)
        for extent, grids in ((8, (512, 1024, 2048)), (12, (768, 1536, 3072)))
        for n in grids for kind in ("control", "incoming")
        for boundary in (("fixed", "outgoing") if kind == "incoming" else ("fixed",))
    ]
    cases += [("static", "fourth", 8, n, 0, 0.1, "fixed") for n in (8192, 16384)]
    header = (
        "case", "spatial_order", "half_domain_r0", "intervals", "radius_profile_amplitude",
        "requested_duration_r0_over_c", "boundary", "stop", "stop_time_r0_over_c",
        "initial_min_radius_r0", "final_min_radius_r0", "initial_max_H", "initial_max_M",
        "peak_max_H", "peak_max_M", "radial_reception", "receiver_frequency_ratio",
    )
    with option.output.open("x", newline="") as stream, ThreadPoolExecutor(option.jobs) as pool:
        out = csv.writer(stream)
        out.writerow(header)
        for row in pool.map(lambda case: run_case(binary, case), cases):
            out.writerow(row)
            stream.flush()


if __name__ == "__main__":
    main()
