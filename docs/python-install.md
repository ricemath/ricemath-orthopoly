# Install pyrmathorthopoly

## Install from PyPI

Run this command:

```sh
pip install pyrmathorthopoly
```

The package needs Python 3.11 or later.
It has no runtime dependency.
Each wheel has the tag `cp311-abi3`.
One wheel works with Python 3.11 and with later versions on the same platform.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathorthopoly
```

On Windows:

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmathorthopoly
```

## Check the install

Run this code.
It uses the example of the package README.

```python
import pyrmathorthopoly as op

value, derivative = op.legendre_p_with_derivative(3, 0.5)
print(f"P_3(0.5) = {value}, derivative = {derivative:.4f}")
```

It prints this line:

```text
P_3(0.5) = -0.4375, derivative = 0.3750
```

## Build from source

Use this procedure when no wheel matches your platform.
The steps are for Linux.

1. Install the Rust version that `rust-toolchain.toml` names (the `stable` channel).
2. Install `maturin`.
3. Build the wheel in the root folder of the repository.
   Use the command of `tools/gate.sh`:

   ```sh
   CARGO_TARGET_DIR="$PWD/target/pyo3" maturin build --offline --locked --release -m python/pyo3/Cargo.toml -i python3 -o target/wheels
   ```

4. Install the wheel:

   ```sh
   pip install target/wheels/pyrmathorthopoly-*.whl
   ```

The option `--offline` stops network use.
Fetch the Rust crates before you run the command.
The build makes the compiled pyo3 module `pyrmathorthopoly._native_pyo3`.
The wheel does not hold a C library.

## Use your own C library

The package has a ctypes layer.
It uses this layer only when it cannot import the compiled module.
For example, you can use the `python/` folder of the repository without a build.
The ctypes layer needs the C library of the repository.

Build the C library in the root folder of the repository:

```sh
cargo build --release --locked -p ricemath-orthopoly-capi
```

The package looks for the library in this order:

1. The file that the environment variable `RICEMATH_ORTHOPOLY_LIB` names.
2. The folder `_lib/` next to `_native.py`.
3. The folder `target/release/` of the repository.

When `RICEMATH_ORTHOPOLY_LIB` is set, the package tries only that file.
The file is `libricemath_orthopoly_capi.so` on Linux and `libricemath_orthopoly_capi.dylib` on macOS.
On Windows the file is `ricemath_orthopoly_capi.dll`.
Set the variable to the path of a library that you built:

```sh
PYTHONPATH=python RICEMATH_ORTHOPOLY_LIB=target/release/libricemath_orthopoly_capi.so python3 -c "import pyrmathorthopoly"
```

## Error when no library is found

The ctypes layer raises `LibraryNotFoundError` when it loads no C library.
The `import pyrmathorthopoly` statement raises it in that case.
This error is a subclass of `OSError`.
The message names the value of `RICEMATH_ORTHOPOLY_LIB`, the `_lib/` file and the repository file.
It has this form:

```text
Cannot load RICEMATH_ORTHOPOLY_LIB=None; installed library: <path of _lib/ file>; repository library: <path of target/release/ file> (<system messages>)
```

## Uninstall

Run this command:

```sh
pip uninstall pyrmathorthopoly
```
