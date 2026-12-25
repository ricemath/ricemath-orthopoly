# Contributing

Run `tools/gate.sh` before each change. A green run ends with the line `GATE GREEN`. The run is offline.

## Function coverage check

`tools/check_function_coverage.py` compares the function list of the C headers in `capi/include/` with
the sources of `cobol/`, `fortran/` and `r/`. The gate runs it. It reads only source files of the
repository.

- A C function that a language lacks needs a one-line reason in the constant `REASONS` of the tool.
- The check fails for a missing function with no reason, for a stale reason (the function now exists),
  and for a reason that names a function that is not in the C headers.
- To add a function to a language, write it and delete its reason entry in the same change.
- `python3 -I tools/check_function_coverage.py --self-test` runs the rules on a made-up tree.
