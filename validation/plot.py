"""Small deterministic SVG renderer for saved validation series."""

import html
import math


def allocate_directory(path):
    """Create a fresh export directory without overwriting an earlier result."""
    path.parent.mkdir(parents=True, exist_ok=True)
    try:
        path.mkdir()
        return path
    except FileExistsError:
        pass
    base, separator, suffix = path.name.rpartition("-")
    if not separator or not suffix.isascii() or not suffix.isdecimal():
        base, suffix = path.name, "0"
    number = int(suffix)
    while True:
        number += 1
        candidate = path.with_name(f"{base}-{number}")
        try:
            candidate.mkdir()
            return candidate
        except FileExistsError:
            continue

def render(spec):
    esc = html.escape
    width, height = 780, 445
    left, top, right, bottom = 105, 50, 725, 325
    log_x, log_y = spec.get("log_x", False), spec.get("log_y", False)
    transform = lambda v, log: math.log10(v) if log else v
    valid = lambda v, log: math.isfinite(v) and (not log or v > 0)
    series = [
        (name, [(transform(x, log_x), transform(y, log_y)) for x, y in values
                if valid(x, log_x) and valid(y, log_y)])
        for name, values in spec["series"].items()
    ]
    values = [point for _, points in series for point in points]
    if not values:
        raise ValueError(f"No valid samples for {spec['title']}")
    limits = []
    for axis in (0, 1):
        lo, hi = min(v[axis] for v in values), max(v[axis] for v in values)
        if lo == hi:
            lo, hi = lo - 0.5, hi + 0.5
        limits.append((lo, hi))
    (x0, x1), (y0, y1) = limits
    px = lambda x: left + (x-x0)/(x1-x0)*(right-left)
    py = lambda y: bottom - (y-y0)/(y1-y0)*(bottom-top)
    fmt = lambda value, log: f"{(10**value if log else value):.3g}"
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">',
        '<rect width="100%" height="100%" fill="white"/>',
        '<g font-family="sans-serif" font-size="12" fill="#172533">',
        f'<text x="{width/2}" y="25" text-anchor="middle" font-size="17">{esc(spec["title"])}</text>',
    ]
    for i in range(6):
        x, y = x0+(x1-x0)*i/5, y0+(y1-y0)*i/5
        xx, yy = px(x), py(y)
        out += [
            f'<path d="M {xx:.2f} {top} V {bottom} M {left} {yy:.2f} H {right}" stroke="#dce4ec"/>',
            f'<text x="{xx:.2f}" y="{bottom+20}" text-anchor="middle">{fmt(x,log_x)}</text>',
            f'<text x="{left-10}" y="{yy+4:.2f}" text-anchor="end">{fmt(y,log_y)}</text>',
        ]
    out += [
        f'<path d="M {left} {top} V {bottom} H {right}" fill="none" stroke="#172533"/>',
        f'<text x="{(left+right)/2}" y="{bottom+47}" text-anchor="middle">{esc(spec["x"])}</text>',
        f'<text transform="translate(24 {(top+bottom)/2}) rotate(-90)" text-anchor="middle">{esc(spec["y"])}</text>',
    ]
    colors = ("#006699", "#b54416", "#19864b", "#743b9a", "#ba7b00", "#334155")
    for number, (name, points) in enumerate(series):
        color = colors[number % len(colors)]
        coords = [(px(x), py(y)) for x, y in points]
        if len(coords) > 1:
            pairs = " ".join(f"{x:.2f},{y:.2f}" for x, y in coords)
            out.append(f'<polyline points="{pairs}" fill="none" stroke="{color}" stroke-width="1.7"/>')
        for x, y in coords[::max(1, len(coords)//24)]:
            out.append(f'<circle cx="{x:.2f}" cy="{y:.2f}" r="2" fill="{color}"/>')
        lx, ly = left + (number % 3)*207, 396 + (number//3)*19
        out.append(f'<text x="{lx}" y="{ly}" fill="{color}">{esc(name)}</text>')
    return "\n".join(out + ["</g></svg>", ""])


if __name__ == "__main__":
    import argparse
    import json
    from pathlib import Path

    parser = argparse.ArgumentParser(description="Regenerate SVGs from validation results.json.")
    parser.add_argument("data", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    output = allocate_directory(args.output)
    for name, spec in json.loads(args.data.read_text())["plots"].items():
        (output / (name + ".svg")).write_text(render(spec))
