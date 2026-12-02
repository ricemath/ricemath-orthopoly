#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Strict Rust transcript reader and adapters shared by Python binding replays."""

import math
import os
import re
import struct
from dataclasses import dataclass
from pathlib import Path
from types import ModuleType

EVALUATIONS = (
    "legendre_p",
    "chebyshev_t",
    "chebyshev_u",
    "hermite_h",
    "hermite_he",
    "laguerre_l",
    "gen_laguerre_l",
    "gegenbauer_c",
    "jacobi_p",
)
# Values describe the argument adapter; all functions are resolved on the supplied module.
ADAPTERS = {
    name + suffix: "direct" for name in EVALUATIONS for suffix in ("", "_with_derivative", "_all")
}
ADAPTERS |= {
    "family_check": "family",
    "family_support": "family",
    "family_is_symmetric": "family",
    "recurrence_coefficients": "recurrence",
    "recurrence_table": "recurrence",
    "chebyshev_series": "direct",
    "legendre_series": "direct",
    "gauss_legendre": "direct",
    "gauss_chebyshev_t": "direct",
    "gauss_chebyshev_u": "direct",
    "gauss_lobatto_legendre": "direct",
    "gauss_radau_legendre": "direct",
    "gauss_hermite": "direct",
    "gauss_hermite_e": "direct",
    "gauss_laguerre": "direct",
    "gauss_gen_laguerre": "direct",
    "gauss_gegenbauer": "direct",
    "gauss_jacobi": "direct",
    "gauss_from_recurrence": "direct",
    "stieltjes": "discrete",
    "lanczos": "discrete",
}
FAMILIES = {
    "legendre": ("LEGENDRE", 0),
    "chebyshev_t": ("CHEBYSHEV_T", 0),
    "chebyshev_u": ("CHEBYSHEV_U", 0),
    "hermite_h": ("HERMITE_H", 0),
    "hermite_he": ("HERMITE_HE", 0),
    "laguerre": ("LAGUERRE", 1),
    "gegenbauer": ("GEGENBAUER", 1),
    "jacobi": ("JACOBI", 2),
}
VARIABLE = "RICEMATH_ORTHOPOLY_TRANSCRIPT"


def transcript_path() -> Path:
    """Require the transcript location supplied by the gate."""
    value = os.environ.get(VARIABLE)
    if not value or not Path(value).is_file():
        message = f"{VARIABLE} must name an existing transcript file; got {value!r}"
        raise ValueError(message)
    return Path(value)


@dataclass(frozen=True)
class Codec:
    """Convert numeric bit strings without changing precision or byte order."""

    precision: str

    def decode(self, text: str) -> float:
        """Decode the big-endian hex spelling of a float's integer bits."""
        if text == "nan":
            return math.nan
        width, code = (16, "<d") if self.precision == "f64" else (8, "<f")
        if not re.fullmatch(f"[0-9a-f]{{{width}}}", text):
            message = f"invalid {self.precision} bits: {text!r}"
            raise ValueError(message)
        return struct.unpack(code, bytes.fromhex(text)[::-1])[0]

    def bits(self, value: float) -> str:
        """Encode results with canonical NaN spelling and preserved signed zero."""
        if math.isnan(value):
            return "nan"
        code = "<d" if self.precision == "f64" else "<f"
        return struct.pack(code, value)[::-1].hex()

    def token(self, token: str) -> object:
        """Decode and validate one scalar, array, integer or family argument."""
        tag, text = token[:1], token[1:]
        if tag == "i" and re.fullmatch(r"[0-9]+", text):
            return int(text)
        if tag == "x":
            return self.decode(text)
        if tag == "a":
            return [self.decode(v) for v in text.split(",")] if text else []
        if tag == "F":
            name, *params = text.split(":")
            if name in FAMILIES and len(params) == FAMILIES[name][1]:
                return (name, *[self.decode(v) for v in params])
        message = f"invalid token: {token!r}"
        raise ValueError(message)

    def output(self, value: object) -> str:
        """Encode the public package's scalar, pair, array or two-array result."""
        if value is None:
            return ""
        if isinstance(value, bool):
            return f"i{int(value)}"
        if isinstance(value, float):
            return "x" + self.bits(value)
        if isinstance(value, list):
            return "a" + ",".join(self.bits(v) for v in value)
        if isinstance(value, tuple):
            return " ".join(self.output(part) for part in value)
        message = f"unexpected output type: {type(value).__name__}"
        raise TypeError(message)


@dataclass(frozen=True)
class Call:
    """One validated CALL with its source location and expected result."""

    line: int
    precision: str
    routine: str
    args: str
    status: int
    output: str


CALL_FIELDS = 6
END_FIELDS = 2


def parse_call(number: int, fields: list[str]) -> Call:
    """Validate one CALL and all its numeric tokens."""
    if (
        len(fields) != CALL_FIELDS
        or fields[0] != "CALL"
        or fields[1] not in {"f64", "f32"}
        or not re.fullmatch(r"[a-z][a-z_0-9]*", fields[2])
        or fields[4] not in {"0", "1", "2", "3", "4", "5"}
    ):
        message = "malformed CALL"
        raise ValueError(message)
    _, precision, routine, args, status, output = fields
    codec = Codec(precision)
    for token in args.split(" ") if args else []:
        codec.token(token)
    if status == "0":
        for token in output.split(" ") if output else []:
            if token[:1] not in {"x", "a", "i"}:
                message = "invalid output token"
                raise ValueError(message)
            codec.token(token)
    elif output != "-":
        message = "error output must be '-'"
        raise ValueError(message)
    return Call(number, precision, routine, args, int(status), output)


def read_transcript(path: Path) -> list[Call]:
    """Read every CALL and require exactly one final, accurate END count."""
    calls = []
    ended = False
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        fields = line.split("\t")
        if ended:
            message = f"line {number}: data after END"
            raise ValueError(message)
        if fields[0] == "END":
            if len(fields) != END_FIELDS or fields[1] != str(len(calls)):
                message = f"line {number}: END count mismatch"
                raise ValueError(message)
            ended = True
            continue
        try:
            call = parse_call(number, fields)
        except ValueError as exc:
            message = f"line {number}: {exc}"
            raise ValueError(message) from exc
        calls.append(call)
    if not ended:
        message = "missing END line"
        raise ValueError(message)
    return calls


def arguments(module: ModuleType, call: Call, codec: Codec) -> list[object]:
    """Adapt Rust family arguments and discrete output lengths to the Python API."""
    args = [codec.token(token) for token in call.args.split()] if call.args else []
    adapter = ADAPTERS[call.routine]
    if adapter in {"family", "recurrence"}:
        name, *params = args[0]
        family = getattr(module.Family, FAMILIES[name][0])
        return [family, *args[1:], *params]
    if adapter == "discrete" and call.status == 0:
        # The last integer is the Rust output length; recover m from that output too.
        m = len(codec.token(call.output.split(" ")[0]))
        if m != args[-1]:
            message = "discrete output length differs from requested length"
            raise ValueError(message)
        return [*args[:-1], m]
    return args


def replay(module: ModuleType, path: Path) -> list[str]:
    """Replay all calls through module functions, collecting located failures."""
    failures = []
    for call in read_transcript(path):
        codec = Codec(call.precision)
        at = f"line {call.line}: {call.precision} {call.routine}"
        try:
            function = getattr(module, call.routine + ("_f32" if call.precision == "f32" else ""))
            args = arguments(module, call, codec)
            try:
                output, status = codec.output(function(*args)), 0
            except module.OrthopolyError as exc:
                output, status = "-", exc.status
            if status != call.status or output != call.output:
                comparison = "equal" if output == call.output else "differs"
                failures.append(f"{at}: status {status}/{call.status}, output {comparison}")
        except (AttributeError, KeyError, TypeError, ValueError, RuntimeError) as exc:
            failures.append(f"{at}: {type(exc).__name__}: {exc}")
    return failures


if __name__ == "__main__":
    read_transcript(transcript_path())
