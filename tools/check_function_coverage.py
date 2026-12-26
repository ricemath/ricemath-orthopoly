# Copyright 2026 Kevin J. Rice
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Function coverage check: COBOL, Fortran, R and Ada against the C headers.

Reads only source files of the repository (no logfile, no state file). A C function that a
language lacks needs an entry in REASONS (one line of reason). The check fails for a missing
function without a reason, for a stale reason (the function now exists), and for a reason that
names a function that is not in the C headers. Standard library only.
Run: python3 -I tools/check_function_coverage.py
Self-test: python3 -I tools/check_function_coverage.py --self-test
"""

import re
import sys
import tempfile
from pathlib import Path

LANGS = ("cobol", "fortran", "r", "ada")
NAME = r"rm_[a-z0-9_]+"

R_COBOL_U = "listed under 'Not in this language' in cobol/README.md"
R_R_F32 = "R has no 32-bit float type; the double call serves the same use (r/README.md)"
R_R_U = "listed under 'Not in this language' in r/README.md: see r/R/uncertain.R"
R_FORTRAN_U = (
    "recurrence_coefficients has no measured or propagate call in Fortran "
    "(docs/uncertainty-scope.md)"
)

R_ADA_FAMILY = (
    "a method of the Rust type Family; the Ada functions check the family inside each call "
    "(docs/ada.md, Not in the Ada library)"
)
R_ADA_C_ONLY = (
    "a C library helper (text or number of the build); Ada has the type Base.Error and "
    "Base.Max_Order and needs no call"
)

R_ADA_NOT_YET = (
    "Ada is not in the language list of the Legendre and Zernike binding task; "
    "a later task adds this function to the Ada library"
)

# Static reasons: language -> C function -> one-line reason.
REASONS = {
    "ada": {
        "rm_orthopoly_family_check": R_ADA_FAMILY,
        "rm_orthopoly_family_check_f32": R_ADA_FAMILY,
        "rm_orthopoly_family_is_symmetric": R_ADA_FAMILY,
        "rm_orthopoly_family_is_symmetric_f32": R_ADA_FAMILY,
        "rm_orthopoly_family_support": R_ADA_FAMILY,
        "rm_orthopoly_family_support_f32": R_ADA_FAMILY,
        "rm_orthopoly_max_order": R_ADA_C_ONLY,
        "rm_orthopoly_note_text": R_ADA_C_ONLY,
        "rm_orthopoly_status_name": R_ADA_C_ONLY,
        "rm_orthopoly_version": R_ADA_C_ONLY,
        "rm_orthopoly_assoc_legendre_p": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_all": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_all_f32": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_f32": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_orthonormal": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_orthonormal_all": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_orthonormal_all_f32": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_orthonormal_f32": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_schmidt": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_schmidt_all": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_schmidt_all_f32": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_schmidt_f32": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_with_dtheta": R_ADA_NOT_YET,
        "rm_orthopoly_assoc_legendre_p_with_dtheta_f32": R_ADA_NOT_YET,
        "rm_orthopoly_complex_spherical_harmonic": R_ADA_NOT_YET,
        "rm_orthopoly_complex_spherical_harmonic_f32": R_ADA_NOT_YET,
        "rm_orthopoly_real_spherical_harmonic": R_ADA_NOT_YET,
        "rm_orthopoly_real_spherical_harmonic_f32": R_ADA_NOT_YET,
        "rm_orthopoly_zernike": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_f32": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_fit": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_fit_f32": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_fit_work_len": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_nm_to_noll": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_nm_to_osa": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_noll_to_nm": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_osa_to_nm": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_radial": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_radial_f32": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_radial_with_derivative": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_radial_with_derivative_f32": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_rms": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_rms_f32": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_rms_total": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_rms_total_f32": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_wavefront": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_wavefront_f32": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_wavefront_with_gradient": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_wavefront_with_gradient_f32": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_with_gradient": R_ADA_NOT_YET,
        "rm_orthopoly_zernike_with_gradient_f32": R_ADA_NOT_YET,
    },
    "cobol": {
        "rm_orthopoly_chebyshev_t_f32_u": R_COBOL_U,
        "rm_orthopoly_chebyshev_t_u": R_COBOL_U,
        "rm_orthopoly_chebyshev_t_with_derivative_f32_u": R_COBOL_U,
        "rm_orthopoly_chebyshev_t_with_derivative_u": R_COBOL_U,
        "rm_orthopoly_chebyshev_u_f32_u": R_COBOL_U,
        "rm_orthopoly_chebyshev_u_u": R_COBOL_U,
        "rm_orthopoly_chebyshev_u_with_derivative_f32_u": R_COBOL_U,
        "rm_orthopoly_chebyshev_u_with_derivative_u": R_COBOL_U,
        "rm_orthopoly_gegenbauer_c_f32_u": R_COBOL_U,
        "rm_orthopoly_gegenbauer_c_u": R_COBOL_U,
        "rm_orthopoly_gegenbauer_c_with_derivative_f32_u": R_COBOL_U,
        "rm_orthopoly_gegenbauer_c_with_derivative_u": R_COBOL_U,
        "rm_orthopoly_gen_laguerre_l_f32_u": R_COBOL_U,
        "rm_orthopoly_gen_laguerre_l_u": R_COBOL_U,
        "rm_orthopoly_gen_laguerre_l_with_derivative_f32_u": R_COBOL_U,
        "rm_orthopoly_gen_laguerre_l_with_derivative_u": R_COBOL_U,
        "rm_orthopoly_hermite_h_f32_u": R_COBOL_U,
        "rm_orthopoly_hermite_h_u": R_COBOL_U,
        "rm_orthopoly_hermite_h_with_derivative_f32_u": R_COBOL_U,
        "rm_orthopoly_hermite_h_with_derivative_u": R_COBOL_U,
        "rm_orthopoly_hermite_he_f32_u": R_COBOL_U,
        "rm_orthopoly_hermite_he_u": R_COBOL_U,
        "rm_orthopoly_hermite_he_with_derivative_f32_u": R_COBOL_U,
        "rm_orthopoly_hermite_he_with_derivative_u": R_COBOL_U,
        "rm_orthopoly_jacobi_p_f32_u": R_COBOL_U,
        "rm_orthopoly_jacobi_p_u": R_COBOL_U,
        "rm_orthopoly_jacobi_p_with_derivative_f32_u": R_COBOL_U,
        "rm_orthopoly_jacobi_p_with_derivative_u": R_COBOL_U,
        "rm_orthopoly_laguerre_l_f32_u": R_COBOL_U,
        "rm_orthopoly_laguerre_l_u": R_COBOL_U,
        "rm_orthopoly_laguerre_l_with_derivative_f32_u": R_COBOL_U,
        "rm_orthopoly_laguerre_l_with_derivative_u": R_COBOL_U,
        "rm_orthopoly_legendre_p_f32_u": R_COBOL_U,
        "rm_orthopoly_recurrence_coefficients_f32_u": R_COBOL_U,
        "rm_orthopoly_recurrence_coefficients_u": R_COBOL_U,
        "rm_orthopoly_legendre_p_u": R_COBOL_U,
        "rm_orthopoly_legendre_p_with_derivative_f32_u": R_COBOL_U,
        "rm_orthopoly_legendre_p_with_derivative_u": R_COBOL_U,
    },
    "fortran": {
        "rm_orthopoly_recurrence_coefficients_f32_u": R_FORTRAN_U,
        "rm_orthopoly_recurrence_coefficients_propagate": R_FORTRAN_U,
        "rm_orthopoly_recurrence_coefficients_propagate_f32": R_FORTRAN_U,
        "rm_orthopoly_recurrence_coefficients_u": R_FORTRAN_U,
    },
    "r": {
        "rm_orthopoly_chebyshev_series_f32": R_R_F32,
        "rm_orthopoly_chebyshev_t_all_f32": R_R_F32,
        "rm_orthopoly_chebyshev_t_f32": R_R_F32,
        "rm_orthopoly_chebyshev_t_f32_u": R_R_F32,
        "rm_orthopoly_chebyshev_t_propagate_f32": R_R_F32,
        "rm_orthopoly_chebyshev_t_u": R_R_U,
        "rm_orthopoly_chebyshev_t_with_derivative_f32": R_R_F32,
        "rm_orthopoly_chebyshev_t_with_derivative_f32_u": R_R_F32,
        "rm_orthopoly_chebyshev_t_with_derivative_propagate_f32": R_R_F32,
        "rm_orthopoly_chebyshev_t_with_derivative_u": R_R_U,
        "rm_orthopoly_chebyshev_u_all_f32": R_R_F32,
        "rm_orthopoly_chebyshev_u_f32": R_R_F32,
        "rm_orthopoly_chebyshev_u_f32_u": R_R_F32,
        "rm_orthopoly_chebyshev_u_propagate_f32": R_R_F32,
        "rm_orthopoly_chebyshev_u_u": R_R_U,
        "rm_orthopoly_chebyshev_u_with_derivative_f32": R_R_F32,
        "rm_orthopoly_chebyshev_u_with_derivative_f32_u": R_R_F32,
        "rm_orthopoly_chebyshev_u_with_derivative_propagate_f32": R_R_F32,
        "rm_orthopoly_chebyshev_u_with_derivative_u": R_R_U,
        "rm_orthopoly_family_check_f32": R_R_F32,
        "rm_orthopoly_family_is_symmetric_f32": R_R_F32,
        "rm_orthopoly_family_support_f32": R_R_F32,
        "rm_orthopoly_gauss_chebyshev_t_f32": R_R_F32,
        "rm_orthopoly_gauss_chebyshev_u_f32": R_R_F32,
        "rm_orthopoly_gauss_from_recurrence_f32": R_R_F32,
        "rm_orthopoly_gauss_gegenbauer_f32": R_R_F32,
        "rm_orthopoly_gauss_gen_laguerre_f32": R_R_F32,
        "rm_orthopoly_gauss_hermite_e_f32": R_R_F32,
        "rm_orthopoly_gauss_hermite_f32": R_R_F32,
        "rm_orthopoly_gauss_jacobi_f32": R_R_F32,
        "rm_orthopoly_gauss_laguerre_f32": R_R_F32,
        "rm_orthopoly_gauss_legendre_f32": R_R_F32,
        "rm_orthopoly_gauss_lobatto_legendre_f32": R_R_F32,
        "rm_orthopoly_gauss_radau_legendre_f32": R_R_F32,
        "rm_orthopoly_gegenbauer_c_all_f32": R_R_F32,
        "rm_orthopoly_gegenbauer_c_f32": R_R_F32,
        "rm_orthopoly_gegenbauer_c_f32_u": R_R_F32,
        "rm_orthopoly_gegenbauer_c_propagate_f32": R_R_F32,
        "rm_orthopoly_gegenbauer_c_u": R_R_U,
        "rm_orthopoly_gegenbauer_c_with_derivative_f32": R_R_F32,
        "rm_orthopoly_gegenbauer_c_with_derivative_f32_u": R_R_F32,
        "rm_orthopoly_gegenbauer_c_with_derivative_propagate_f32": R_R_F32,
        "rm_orthopoly_gegenbauer_c_with_derivative_u": R_R_U,
        "rm_orthopoly_gen_laguerre_l_all_f32": R_R_F32,
        "rm_orthopoly_gen_laguerre_l_f32": R_R_F32,
        "rm_orthopoly_gen_laguerre_l_f32_u": R_R_F32,
        "rm_orthopoly_gen_laguerre_l_propagate_f32": R_R_F32,
        "rm_orthopoly_gen_laguerre_l_u": R_R_U,
        "rm_orthopoly_gen_laguerre_l_with_derivative_f32": R_R_F32,
        "rm_orthopoly_gen_laguerre_l_with_derivative_f32_u": R_R_F32,
        "rm_orthopoly_gen_laguerre_l_with_derivative_propagate_f32": R_R_F32,
        "rm_orthopoly_gen_laguerre_l_with_derivative_u": R_R_U,
        "rm_orthopoly_hermite_h_all_f32": R_R_F32,
        "rm_orthopoly_hermite_h_f32": R_R_F32,
        "rm_orthopoly_hermite_h_f32_u": R_R_F32,
        "rm_orthopoly_hermite_h_propagate_f32": R_R_F32,
        "rm_orthopoly_hermite_h_u": R_R_U,
        "rm_orthopoly_hermite_h_with_derivative_f32": R_R_F32,
        "rm_orthopoly_hermite_h_with_derivative_f32_u": R_R_F32,
        "rm_orthopoly_hermite_h_with_derivative_propagate_f32": R_R_F32,
        "rm_orthopoly_hermite_h_with_derivative_u": R_R_U,
        "rm_orthopoly_hermite_he_all_f32": R_R_F32,
        "rm_orthopoly_hermite_he_f32": R_R_F32,
        "rm_orthopoly_hermite_he_f32_u": R_R_F32,
        "rm_orthopoly_hermite_he_propagate_f32": R_R_F32,
        "rm_orthopoly_hermite_he_u": R_R_U,
        "rm_orthopoly_hermite_he_with_derivative_f32": R_R_F32,
        "rm_orthopoly_hermite_he_with_derivative_f32_u": R_R_F32,
        "rm_orthopoly_hermite_he_with_derivative_propagate_f32": R_R_F32,
        "rm_orthopoly_hermite_he_with_derivative_u": R_R_U,
        "rm_orthopoly_jacobi_p_all_f32": R_R_F32,
        "rm_orthopoly_jacobi_p_f32": R_R_F32,
        "rm_orthopoly_jacobi_p_f32_u": R_R_F32,
        "rm_orthopoly_jacobi_p_propagate_f32": R_R_F32,
        "rm_orthopoly_jacobi_p_u": R_R_U,
        "rm_orthopoly_jacobi_p_with_derivative_f32": R_R_F32,
        "rm_orthopoly_jacobi_p_with_derivative_f32_u": R_R_F32,
        "rm_orthopoly_jacobi_p_with_derivative_propagate_f32": R_R_F32,
        "rm_orthopoly_jacobi_p_with_derivative_u": R_R_U,
        "rm_orthopoly_laguerre_l_all_f32": R_R_F32,
        "rm_orthopoly_laguerre_l_f32": R_R_F32,
        "rm_orthopoly_laguerre_l_f32_u": R_R_F32,
        "rm_orthopoly_laguerre_l_propagate_f32": R_R_F32,
        "rm_orthopoly_laguerre_l_u": R_R_U,
        "rm_orthopoly_laguerre_l_with_derivative_f32": R_R_F32,
        "rm_orthopoly_laguerre_l_with_derivative_f32_u": R_R_F32,
        "rm_orthopoly_laguerre_l_with_derivative_propagate_f32": R_R_F32,
        "rm_orthopoly_laguerre_l_with_derivative_u": R_R_U,
        "rm_orthopoly_lanczos_f32": R_R_F32,
        "rm_orthopoly_legendre_p_all_f32": R_R_F32,
        "rm_orthopoly_legendre_p_f32": R_R_F32,
        "rm_orthopoly_legendre_p_f32_u": R_R_F32,
        "rm_orthopoly_legendre_p_propagate_f32": R_R_F32,
        "rm_orthopoly_legendre_p_u": R_R_U,
        "rm_orthopoly_legendre_p_with_derivative_f32": R_R_F32,
        "rm_orthopoly_legendre_p_with_derivative_f32_u": R_R_F32,
        "rm_orthopoly_legendre_p_with_derivative_propagate_f32": R_R_F32,
        "rm_orthopoly_legendre_p_with_derivative_u": R_R_U,
        "rm_orthopoly_legendre_series_f32": R_R_F32,
        "rm_orthopoly_recurrence_coefficients_f32": R_R_F32,
        "rm_orthopoly_recurrence_coefficients_f32_u": R_R_F32,
        "rm_orthopoly_recurrence_coefficients_propagate": R_R_U,
        "rm_orthopoly_recurrence_coefficients_propagate_f32": R_R_F32,
        "rm_orthopoly_recurrence_coefficients_u": R_R_U,
        "rm_orthopoly_recurrence_table_f32": R_R_F32,
        "rm_orthopoly_stieltjes_f32": R_R_F32,
    },
}


def header_names(root: Path) -> set[str]:
    """Return the function names of every header in capi/include."""
    names = set()
    for path in sorted((root / "capi" / "include").glob("*.h")):
        names |= set(re.findall(r"\b(" + NAME + r")\s*\(", path.read_text(encoding="utf-8")))
    return names


def expand_macros(text: str) -> set[str]:
    """Names that a C macro builds with ## from its arguments, for each use of the macro."""
    found = set(re.findall(r"\b" + NAME, text))
    for m in re.finditer(r"#define\s+(\w+)\(([^)]*)\)((?:[^\n]*\\\n)*[^\n]*)", text):
        macro = m.group(1)
        params = [p.strip() for p in m.group(2).split(",")]
        body = m.group(3).replace("\\\n", " ")
        patterns = re.findall(r"\brm_[a-z0-9_]*(?:##\w+(?:##)?[a-z0-9_]*)+", body)
        for use in re.finditer(r"\b" + macro + r"\(([^()]*)\)", text):
            if use.start() == m.start() + len("#define "):
                continue
            args = [a.strip() for a in use.group(1).split(",")]
            if len(args) != len(params):
                continue
            table = dict(zip(params, args, strict=False))
            found.update(
                re.sub(
                    r"##(\w+?)(?=##|$|[^\w])",
                    lambda k, table=table: table.get(k.group(1), k.group(1)),
                    pat,
                ).replace("##", "")
                for pat in patterns
            )
    return found


def read_all(root: Path, patterns: list[str]) -> str:
    """Return the text of every file that matches a pattern."""
    text = ""
    for pat in patterns:
        for path in sorted(root.glob(pat)):
            if path.is_file():
                text += path.read_text(encoding="utf-8") + "\n"
    return text


def language_names(root: Path, lang: str) -> set[str]:
    """Return the C function names that the sources of a language use or define."""
    if lang == "cobol":
        return set(
            re.findall(
                r"\b" + NAME,
                read_all(
                    root, ["cobol/**/*.cob", "cobol/**/*.cpy", "cobol/**/*.h", "cobol/**/*.md"]
                ),
            )
        )
    if lang == "fortran":
        found = set(re.findall(r"\b" + NAME, read_all(root, ["fortran/src/*.f90"])))
        # The Fortran wrapper for a C `_u` call is named `_measured`.
        return found | {n[: -len("_measured")] + "_u" for n in found if n.endswith("_measured")}
    if lang == "ada":
        # An Ada subprogram has the C name without the prefix, the suffix _f32 (the type is
        # a generic parameter) and, for a measured call, without the suffix _u or _propagate
        # (these are overloads of the same name).
        idents = {
            m.lower()
            for m in re.findall(
                r"^\s+(?:procedure|function)\s+(\w+)",
                read_all(root, ["ada/src/*.ads"]),
                re.MULTILINE | re.IGNORECASE,
            )
        }
        found = set()
        for name in header_names(root):
            base = name[len("rm_orthopoly_") :].replace("_f32", "")
            if base in idents or re.sub(r"_(u|propagate)$", "", base) in idents:
                found.add(name)
        return found
    return expand_macros(read_all(root, ["r/src/*.c"])) | expand_macros(read_all(root, ["r/R/*.R"]))


def check(root: Path, reasons: dict[str, dict[str, str]]) -> list[str]:
    """Return the error lines of the coverage check."""
    errors = []
    header = header_names(root)
    for lang in LANGS:
        have = language_names(root, lang) & header
        table = reasons.get(lang, {})
        errors.extend(
            f"{lang}: missing function {name} has no reason entry"
            for name in sorted(header - have)
            if name not in table
        )
        for name, why in sorted(table.items()):
            if name not in header:
                errors.append(f"{lang}: reason entry {name} is not in the C header")
            elif name in have:
                errors.append(f"{lang}: stale reason for {name}: the function now exists")
            elif not why.strip() or "\n" in why:
                errors.append(f"{lang}: reason for {name} must be one non-empty line")
    return errors


def self_test() -> None:
    """Check each rule on a made-up tree in a temporary folder."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "capi" / "include").mkdir(parents=True)
        (root / "capi" / "include" / "a.h").write_text(
            "int rm_orthopoly_a(int);\nint rm_orthopoly_b(int);\n"
        )
        (root / "cobol").mkdir()
        (root / "cobol" / "x.cob").write_text('CALL "rm_orthopoly_a"\nCALL "rm_orthopoly_b"\n')
        (root / "fortran" / "src").mkdir(parents=True)
        (root / "fortran" / "src" / "m.f90").write_text("rm_orthopoly_a\nrm_orthopoly_b\n")
        (root / "r" / "src").mkdir(parents=True)
        (root / "r" / "src" / "o.c").write_text("#define F(n) rm_orthopoly_##n\nF(a)\nF(b)\n")
        (root / "ada" / "src").mkdir(parents=True)
        (root / "ada" / "src" / "p.ads").write_text(
            "   procedure A;\n   function B return Integer;\n"
        )
        none = {}
        assert not check(root, none), "complete coverage passes"
        (root / "r" / "src" / "o.c").write_text("#define F(n) rm_orthopoly_##n\nF(a)\n")
        errs = check(root, none)
        assert errs == ["r: missing function rm_orthopoly_b has no reason entry"], errs
        assert not check(root, {"r": {"rm_orthopoly_b": "why"}}), "reason accepted"
        errs = check(root, {"r": {"rm_orthopoly_b": "why", "rm_orthopoly_a": "why"}})
        assert errs == ["r: stale reason for rm_orthopoly_a: the function now exists"], errs
        errs = check(root, {"r": {"rm_orthopoly_b": "why", "rm_orthopoly_zz": "why"}})
        assert errs == ["r: reason entry rm_orthopoly_zz is not in the C header"], errs
        # Given a copy of the Ada folder without one function, then the check names it.
        (root / "ada" / "src" / "p.ads").write_text("   procedure A;\n")
        errs = [e for e in check(root, none) if e.startswith("ada:")]
        assert errs == ["ada: missing function rm_orthopoly_b has no reason entry"], errs
    print("check_function_coverage: self-test passed")


def main(argv: list[str]) -> int:
    """Run the check, or the self-test."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    root = Path(__file__).resolve().parent.parent
    errors = check(root, REASONS)
    for line in errors:
        print(f"check_function_coverage: {line}", file=sys.stderr)
    if errors:
        return 1
    print(
        "check_function_coverage: each C function is in COBOL, Fortran, R and Ada or has a reason"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
