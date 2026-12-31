# Assistant discovery

`functions.json` describes the plain functions exported by the source Python package.
Typed and uncertainty forms are listed in `forms`. `questions.tsv` checks searches with
plain-language questions from every group. Spreadsheet aliases use the `ORTHOPOLY` namespace
and the names in `excel/generated/functions.json`.

Inputs and return shapes follow `docs/python.md`, the Python signatures and
`docs/pages/functions.md`. Mathematical definitions and units follow the function pages,
`spec/` and `docs/methods/`. A unit of `1` means dimensionless. Caller-defined units are
written as `variable unit`, `mass unit`, `coefficient unit` or `wavefront unit`, rather than
assuming a physical unit. Angles are in radians; disc coordinates are divided by the radius.
Multiple outputs describe the elements of the returned tuple in order. A table or vector is
one output. `family_check` returns `None` on success and raises on invalid parameters.

`source` follows `docs/bibliography/functions.toml`, resolving its `same-as` records and the
Python names of family helpers and index conversions. Work keys refer to
`docs/bibliography/works.toml`. `derivation` denotes a repository method rather than a work;
`definition` denotes a definition or a simple API helper. These labels do not close the gaps
in `docs/missing-citations.txt` or assert that an unread reference was read. See the register
and method pages for read status and missing sources, including the endpoint rules.

`whole_task` means that one call returns the quantity described in the summary. Integration
rules supply nodes and weights; the caller still evaluates and sums the integrand, so those
entries have `whole_task: false`. Discrete recurrence construction also feeds further work.

After changing descriptions or example arguments, run:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathorthopoly --write
PYTHONPATH=python python3 tools/check_assistant.py pyrmathorthopoly --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathorthopoly
```

The source checkout needs the compiled C library, as described in `docs/python.md`.
`--write` evaluates examples and writes both catalogs with one entry per line to keep the
catalog copies small in line count. It then runs all checks. The checker binds example
arguments through the public signature because some ctypes wrappers accept positional
arguments only. It retains the supplied word search, tolerances and negative self-tests.

The gate runs both checker modes. The Python package test opens the catalog through
`importlib.resources.files`, including during installed-wheel testing; the wheel payload
test also compares the archive member directly with the documentation catalog.
