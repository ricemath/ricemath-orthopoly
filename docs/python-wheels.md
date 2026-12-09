# pyrmathorthopoly wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel for each line below.
It uses `PyO3/maturin-action`.
Each wheel is an abi3 wheel for Python 3.11 and later.
The Python tag is `cp311` and the ABI tag is `abi3`.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-latest` | `manylinux_*_x86_64` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux_*_aarch64` |
| Linux | x86_64 | `ubuntu-latest` | `musllinux_1_2_x86_64` |
| macOS | x86_64 | `macos-15-intel` | `macosx_*_x86_64` |
| macOS | arm64 | `macos-15` | `macosx_*_arm64` |
| Windows | x64 | `windows-latest` | `win_amd64` |

The workflow sets `manylinux: auto` for the manylinux wheels.
It sets `manylinux: musllinux_1_2` for the musllinux wheel.
The workflow sets no minimum macOS version.
No musllinux wheel is built for aarch64.
A wheel with `py3-none` tags is not built.

## What is inside a wheel

Here is the list of a wheel that the gate command built:

- The compiled pyo3 module `pyrmathorthopoly/_native_pyo3.abi3.so`.
- The ctypes layer: `_ctypes_api.py`, `_native.py`, `_errors.py`, `_evaluate.py` and `_rules.py`.
- `__init__.py` and the stub files `__init__.pyi` and `_native_pyo3.pyi`.
- The marker file `py.typed`.
- The files `LICENSE-MIT` and `LICENSE-APACHE` in the `.dist-info` folder.
- A software bill of materials in the `.dist-info/sboms` folder.

The wheel does not hold a C library.
`import pyrmathorthopoly` uses the compiled module.
It uses the ctypes layer only when it cannot import the compiled module.
The ctypes layer then needs a C library that you built.
To see which one is in use, see [python-notes.md](python-notes.md).

## Dependencies

The package has no runtime dependency.
The `dependencies` list in `python/pyproject.toml` is empty.
The build needs `maturin` 1.16 or later and before 2.

## Source distribution

No workflow step builds a source distribution.
To build from source, see [python-install.md](python-install.md).

## How the workflow runs

The workflow starts on a tag that begins with `v` and on a manual start.
Each job installs Rust 1.100.1.
Before the build, a step makes the Rust results with the `fixture_results` example.
Then maturin builds the wheel.
On each runner except the musllinux runner, a step installs the wheel.
That step checks that `pyrmathorthopoly.BACKEND` is `"pyo3"`.
It then runs `python/tests/test_replay.py` against the installed wheel.
The workflow keeps the wheels as workflow artifacts.
The workflow has no step that uploads to PyPI, and it uses no secret.
