# Copyright 2026 Kevin J. Rice
"""Build hook: put the C library of capi/ into a platform wheel of pyrmorthopoly."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1 keeps the command in wheel
    from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CRATE = "ricemath-orthopoly-capi"


def library_name() -> str:
    """Return the file name of the C shared library on this platform."""
    if sys.platform == "win32":
        return "ricemath_orthopoly_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_orthopoly_capi.dylib"
    return "libricemath_orthopoly_capi.so"


class BuildPyWithLibrary(build_py):
    """Build the C library with cargo and copy it into pyrmorthopoly/_lib/."""

    def run(self) -> None:
        """Run cargo in the repository root, then copy the library into the build tree."""
        super().run()
        cargo = os.environ.get("CARGO") or shutil.which("cargo")
        if cargo is None:
            message = "cargo is required to build the pyrmorthopoly wheel"
            raise RuntimeError(message)
        command: list[str | os.PathLike[str] | bytes] = [
            cargo,
            "build",
            "--release",
            "--locked",
            "-p",
            CRATE,
        ]
        here = Path.cwd()
        os.chdir(ROOT)
        try:
            self.spawn(command)
        finally:
            os.chdir(here)
        triple = os.environ.get("CARGO_BUILD_TARGET")
        target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
        release = (target / triple if triple else target) / "release"
        source = release / library_name()
        if not source.is_file():
            message = f"cargo did not produce {source}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / "pyrmorthopoly" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: any Python 3, one platform."""

    def finalize_options(self) -> None:
        """Mark the wheel as not pure."""
        super().finalize_options()
        self.root_is_pure = False

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag, drop the interpreter and ABI tags."""
        return ("py3", "none", super().get_tag()[2])


class BinaryDistribution(Distribution):
    """A distribution that holds a native library."""

    def has_ext_modules(self) -> bool:
        """Report a native part, so no tool calls the wheel pure."""
        return True


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
)
