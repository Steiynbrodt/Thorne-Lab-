# Independent scientific validation

See the [physics audit](../docs/physics-validation.md), [numerical methods and error budgets](../docs/numerical-methods.md), and [limitations](../docs/known-limitations.md). The validation branch is based on checkpoint `5749be0`. New physical models are outside this framework.

## Run locally

Reference environment is Rust/Cargo 1.99.1, CPython 3.14.10, Linux x86-64, and the checked-in Cargo lockfile. The runner and SVG generation use only Python's standard library. The probe uses existing Rust dependencies.

```sh
cargo test --locked --lib --bins
cargo test --locked --test scientific_validation
python validation/run.py --tier convergence --output validation/out/convergence
python validation/run.py --tier extended --output validation/out/extended
python validation/plot.py validation/out/extended/results.json validation/out/replotted
```

Set `CARGO_NET_OFFLINE=true` when dependencies are already cached. To retain raw accepted collapse frames for diagnosis, run the production probe separately.

```sh
cargo run --locked --example validation_probe -- validation/out/probe --extended
python validation/run.py --tier extended --probe validation/out/probe --output validation/out/reused
```

The runner records Git revision, input tree cleanliness, source and archive SHA-256 hashes, dependency lock, compiler, Python and platform. Using a saved probe also records the input recording hashes. Each result includes model and benchmark identifiers, parameters, source and equation, errors, convergence order where applicable, numerical controls, classification, and an error budget. The JSON contains all plot samples, including the underlying constraint time series. SVGs are generated directly from that data.

## Test stages and failure policy

- **Fast correctness** runs the existing library and application unit tests.
- **Analytical benchmarks** runs the separate Rust integration suite with independent equations and a published e-fold anchor.
- **Numerical convergence** runs the production probe and the independent Python references. It emits machine-readable results, a readable report and six plots.
- **Extended research validation** adds early signed nonlinear cases and explicit constraint-rejection cases. It is dispatched separately or scheduled in GitHub Actions.

A failing gate returns nonzero after saving the results. The historical mode-5 reflected-fraction order is explicitly reported as a non-blocking failure because it diagnoses conditioning in an independent reference method. The tested tolerance is unchanged. Direct transmitted power is a separate check. Inconclusive results remain in the report. CI uploads completed reports even when a gate fails. A passing test does not certify physical realizability.

## Discrepancy policy

When a benchmark fails, preserve the original inputs, source revision,
outputs, residuals, and comparison criterion before investigating. Check
coordinates, normalization, initial and boundary conditions, discretization,
and conditioning against the source paper. Record the explanation, or mark
it unresolved if evidence is insufficient. A failed gate does not rewrite
the physics or adjust a tolerance. Change implementation only after an
independent check establishes a defect, and keep the original evidence with
the regression test and correction.

An unexpected failure retains the production probe files in the result's
`raw/` folder. Use `--keep-raw` to retain them on successful runs too.
Repeating a report destination selects a new numbered directory, preserving
earlier evidence and figures. The CLI and desktop use the same naming
convention for simulation exports, such as `run.csv`, `run-1.csv`,
`run-2.csv`. The console or GUI reports the actual output path.
