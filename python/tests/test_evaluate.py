"""Independent Rust-core bit patterns and evaluation error contracts."""

import struct

import pytest
import ricemath_orthopoly as op

# Copied from one run of the Rust core's fixture_results example, not ctypes.
CASES = """
chebyshev_t f64 i4 xbff0000000000000|x3ff0000000000000
chebyshev_t_all f64 xbff0000000000000 i4|a3ff0000000000000,bff0000000000000,3ff0000000000000,bff0000000000000
chebyshev_t_all_f32 f32 xbf800000 i4|a3f800000,bf800000,3f800000,bf800000
chebyshev_t_f32 f32 i4 xbf800000|x3f800000
chebyshev_t_with_derivative f64 i4 xbff0000000000000|x3ff0000000000000 xc030000000000000
chebyshev_t_with_derivative_f32 f32 i4 xbf800000|x3f800000 xc1800000
chebyshev_u f64 i4 xbff0000000000000|x4014000000000000
chebyshev_u_all f64 xbff0000000000000 i4|a3ff0000000000000,c000000000000000,4008000000000000,c010000000000000
chebyshev_u_all_f32 f32 xbf800000 i4|a3f800000,c0000000,40400000,c0800000
chebyshev_u_f32 f32 i4 xbf800000|x40a00000
chebyshev_u_with_derivative f64 i4 xbff0000000000000|x4014000000000000 xc044000000000000
chebyshev_u_with_derivative_f32 f32 i4 xbf800000|x40a00000 xc2200000
gegenbauer_c f64 i4 xbfd0000000000000 xbff0000000000000|xbfa4000000000002
gegenbauer_c_all f64 xbfd0000000000000 xbff0000000000000 i4|a3ff0000000000000,3fe0000000000000,bfc0000000000000,3fb0000000000001
gegenbauer_c_all_f32 f32 xbe800000 xbf800000 i4|a3f800000,3f000000,be000000,3d7ffffe
gegenbauer_c_f32 f32 i4 xbe800000 xbf800000|xbd1ffffe
gegenbauer_c_with_derivative f64 i4 xbfd0000000000000 xbff0000000000000|xbfa4000000000002 x3ff17fffffffffff
gegenbauer_c_with_derivative_f32 f32 i4 xbe800000 xbf800000|xbd1ffffe x3f8c0001
gen_laguerre_l f64 i4 xbfe0000000000000 x0000000000000000|x3fd1800000000000
gen_laguerre_l_all f64 xbfe0000000000000 x0000000000000000 i4|a3ff0000000000000,3fe0000000000000,3fd8000000000000,3fd4000000000000
gen_laguerre_l_all_f32 f32 xbf000000 x00000000 i4|a3f800000,3f000000,3ec00000,3ea00000
gen_laguerre_l_f32 f32 i4 xbf000000 x00000000|x3e8c0000
gen_laguerre_l_with_derivative f64 i4 xbfe0000000000000 x0000000000000000|x3fd1800000000000 xc001800000000000
gen_laguerre_l_with_derivative_f32 f32 i4 xbf000000 x00000000|x3e8c0000 xc00c0000
hermite_h f64 i4 x0000000000000000|x4028000000000000
hermite_h_all f64 x0000000000000000 i4|a3ff0000000000000,0000000000000000,c000000000000000,8000000000000000
hermite_h_all_f32 f32 x00000000 i4|a3f800000,00000000,c0000000,80000000
hermite_h_f32 f32 i4 x00000000|x41400000
hermite_h_with_derivative f64 i4 x0000000000000000|x4028000000000000 x8000000000000000
hermite_h_with_derivative_f32 f32 i4 x00000000|x41400000 x80000000
hermite_he f64 i4 x0000000000000000|x4008000000000000
hermite_he_all f64 x0000000000000000 i4|a3ff0000000000000,0000000000000000,bff0000000000000,8000000000000000
hermite_he_all_f32 f32 x00000000 i4|a3f800000,00000000,bf800000,80000000
hermite_he_f32 f32 i4 x00000000|x40400000
hermite_he_with_derivative f64 i4 x0000000000000000|x4008000000000000 x8000000000000000
hermite_he_with_derivative_f32 f32 i4 x00000000|x40400000 x80000000
jacobi_p f64 i4 x0000000000000000 x0000000000000000 xbff0000000000000|x3ff0000000000000
jacobi_p_all f64 x0000000000000000 x0000000000000000 xbff0000000000000 i4|a3ff0000000000000,bff0000000000000,3ff0000000000000,bff0000000000000
jacobi_p_all_f32 f32 x00000000 x00000000 xbf800000 i4|a3f800000,bf800000,3f800000,bf7fffff
jacobi_p_f32 f32 i4 x00000000 x00000000 xbf800000|x3f7ffffe
jacobi_p_with_derivative f64 i4 x0000000000000000 x0000000000000000 xbff0000000000000|x3ff0000000000000 xc024000000000000
jacobi_p_with_derivative_f32 f32 i4 x00000000 x00000000 xbf800000|x3f7ffffe xc1200000
laguerre_l f64 i4 x0000000000000000|x3ff0000000000000
laguerre_l_all f64 x0000000000000000 i4|a3ff0000000000000,3ff0000000000000,3ff0000000000000,3ff0000000000000
laguerre_l_all_f32 f32 x00000000 i4|a3f800000,3f800000,3f800000,3f7fffff
laguerre_l_f32 f32 i4 x00000000|x3f7ffffe
laguerre_l_with_derivative f64 i4 x0000000000000000|x3ff0000000000000 xc010000000000001
laguerre_l_with_derivative_f32 f32 i4 x00000000|x3f7ffffe xc07ffffe
legendre_p f64 i4 xbff0000000000000|x3ff0000000000000
legendre_p_all f64 xbff0000000000000 i4|a3ff0000000000000,bff0000000000000,3ff0000000000000,bff0000000000000
legendre_p_all_f32 f32 xbf800000 i4|a3f800000,bf800000,3f800000,bf7fffff
legendre_p_f32 f32 i4 xbf800000|x3f7ffffe
legendre_p_with_derivative f64 i4 xbff0000000000000|x3ff0000000000000 xc024000000000000
legendre_p_with_derivative_f32 f32 i4 xbf800000|x3f7ffffe xc1200000
""".strip().splitlines()


@pytest.mark.parametrize("row", CASES)
def test_core_bits(row: str) -> None:
    """Given a Rust call, when evaluated, then every output bit agrees."""
    call, expected = row.split("|")
    name, precision, *tokens = call.split()
    code = "<f" if precision == "f32" else "<d"
    args = [
        int(t[1:]) if t[0] == "i" else struct.unpack(code, bytes.fromhex(t[1:])[::-1])[0]
        for t in tokens
    ]
    result = getattr(op, name)(*args)
    values = result if isinstance(result, list | tuple) else [result]
    assert [struct.pack(code, v)[::-1].hex() for v in values] == [
        v for token in expected.split() for v in token[1:].split(",")
    ]


def test_examples_and_errors() -> None:
    """Given documented calls and invalid inputs, then values and details agree."""
    assert op.legendre_p(2, 0.5) == -0.125
    assert op.chebyshev_t(3, 0.5) == -1.0
    assert op.hermite_h(2, 1.0) == 2.0
    assert op.legendre_p_with_derivative(2, 1.0) == (1.0, 3.0)
    assert op.hermite_h_with_derivative(2, 1.0) == (2.0, 8.0)
    assert op.legendre_p_all(0.5, 3) == [1.0, 0.5, -0.125]
    assert op.chebyshev_t(2000, 3.0) == float("inf")
    with pytest.raises(op.OrderTooLargeError) as caught:
        op.legendre_p(op.max_order() + 1, 0.5)
    assert (caught.value.name, caught.value.value, caught.value.limit) == (
        "n",
        op.max_order() + 1,
        op.max_order(),
    )
    for call, args, error, name in (
        (op.legendre_p, (2, float("nan")), op.InvalidInputError, "x"),
        (op.legendre_p_all, (0.5, 0), op.EmptySliceError, "out"),
        (op.gen_laguerre_l, (2, -1.0, 0.5), op.InvalidInputError, "alpha"),
    ):
        with pytest.raises(error) as caught:
            call(*args)
        assert caught.value.name == name
    for invalid in (-1, 1.5, "2"):
        with pytest.raises(ValueError, match="nonnegative integers"):
            op.legendre_p(invalid, 0.5)
        with pytest.raises(ValueError, match="nonnegative integers"):
            op.legendre_p_all(0.5, invalid)
