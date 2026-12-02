# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (system Python is enough; no virtual
environment). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `families.py` | The only Python text of the families: the recurrence coefficients (DLMF 18.9.1, 18.9.2), the monic coefficients and `beta_0`, the mpmath function values and derivatives, supports, zero bounds and closed-form moments. One text for every number type (mpmath for route O, numpy float64 and float32 for the tolerance measure). |
| `gen_fixtures.py` | Writes `eval`, `recurrence`, `gauss`, `moments`, `discrete` and `series` (each `.tsv` and `_f32.tsv`) and `MANIFEST`. Route O at 60 digits, cross-checked (mpmath functions against the recurrence; Gauss weights against the Christoffel sum and the moments); route X from scipy.special; the tolerance factors by the rules in each file header. |

Run from the repository root (about 2 minutes):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `families.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails until the
generator is run again. Function rows do not run it and do not edit this directory.

Use `--density K` (a positive integer, default `1`) to refine numeric grids independently between existing samples, retaining the original points and saturating finite integer ranges.
For `K > 1`, `--out DIR` is required and must be separate from `tests/fixtures/`, for example `nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD --density 10 --out /tmp/orthopoly-dense`; dense headers state the density and use the same oracle checks and tolerance rules.
