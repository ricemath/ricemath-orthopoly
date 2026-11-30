#[cfg(test)]
mod tests {
    use super::*;
    use std::{ffi::CStr, ptr::null_mut};
    use ricemath_orthopoly::MAX_ORDER;

    macro_rules! check {
        ($t:ty; $($module:ident, $p:ident, $d:ident, $a:ident => $fp:ident, $fd:ident, $fa:ident;)*) => {
            #[test]
            fn evaluations_and_errors() {
                $(
                use ricemath_orthopoly::$module::{$p, $d, $a};
                let mut detail = blank(99);
                let (mut value, mut derivative) = (17.0 as $t, 19.0 as $t);
                // SAFETY: all pointers below are null or refer to distinct live local storage.
                unsafe {
                    for n in [0, 1, 5, 20] {
                        for x in [-0.75 as $t, 0.3 as $t, 2.5 as $t] {
                            assert_eq!($fp(n, x, &mut value, &mut detail), 0);
                            assert_eq!(value.to_bits(), $p(n, x).unwrap().to_bits());
                            assert_eq!(detail, blank(0));
                            assert_eq!($fd(n, x, &mut value, &mut derivative, &mut detail), 0);
                            let (v, d) = $d(n, x).unwrap();
                            assert_eq!((value.to_bits(), derivative.to_bits()), (v.to_bits(), d.to_bits()));
                            let (mut out, mut expected) = ([0.0 as $t; 21], [0.0 as $t; 21]);
                            assert_eq!($fa(x, out.as_mut_ptr(), n + 1, &mut detail), 0);
                            $a(x, &mut expected[..=n]).unwrap();
                            for k in 0..=n { assert_eq!(out[k].to_bits(), expected[k].to_bits()); }
                            let mut without = 0.0 as $t;
                            assert_eq!($fp(n, x, &mut without, null_mut()), 0);
                            assert_eq!(without.to_bits(), value.to_bits());
                            assert_eq!($fd(n, x, &mut value, &mut derivative, null_mut()), 0);
                            assert_eq!($fa(x, out.as_mut_ptr(), n + 1, null_mut()), 0);
                        }
                    }
                    assert_eq!($fp(1, 0.3, null_mut(), &mut detail), 6);
                    assert_eq!(detail, blank(6));
                    assert_eq!($fd(1, 0.3, null_mut(), &mut derivative, &mut detail), 6);
                    assert_eq!($fd(1, 0.3, &mut value, null_mut(), &mut detail), 6);
                    assert_eq!($fa(0.3, null_mut(), 0, &mut detail), 4);
                    assert_eq!(detail.name, text_bytes("out"));
                    assert_eq!($fa(0.3, null_mut(), 3, &mut detail), 6);
                    value = 17.0;
                    assert_eq!($fp(1, <$t>::NAN, &mut value, &mut detail), 1);
                    assert_eq!(detail.name, text_bytes("x"));
                    assert_eq!(detail.reason, text_bytes("must be finite"));
                    assert_eq!(value, 17.0);
                    assert_eq!($fp(1, <$t>::NAN, &mut value, null_mut()), 1);
                    assert_eq!($fd(1, <$t>::NAN, &mut value, &mut derivative, &mut detail), 1);
                    assert_eq!(value, 17.0);
                    assert_eq!($fp(MAX_ORDER + 1, 0.3, &mut value, &mut detail), 2);
                    assert_eq!(detail.name, text_bytes("n"));
                    assert_eq!(detail.value, (MAX_ORDER + 1) as u64);
                    assert_eq!(detail.limit, MAX_ORDER as u64);
                }
                )*
            }
        };
    }
    mod f64_tests {
        use super::*;
        check!(f64;
            legendre, legendre_p, legendre_p_with_derivative, legendre_p_all => rm_orthopoly_legendre_p, rm_orthopoly_legendre_p_with_derivative, rm_orthopoly_legendre_p_all;
            chebyshev, chebyshev_t, chebyshev_t_with_derivative, chebyshev_t_all => rm_orthopoly_chebyshev_t, rm_orthopoly_chebyshev_t_with_derivative, rm_orthopoly_chebyshev_t_all;
            chebyshev, chebyshev_u, chebyshev_u_with_derivative, chebyshev_u_all => rm_orthopoly_chebyshev_u, rm_orthopoly_chebyshev_u_with_derivative, rm_orthopoly_chebyshev_u_all;
            hermite, hermite_h, hermite_h_with_derivative, hermite_h_all => rm_orthopoly_hermite_h, rm_orthopoly_hermite_h_with_derivative, rm_orthopoly_hermite_h_all;
            hermite, hermite_he, hermite_he_with_derivative, hermite_he_all => rm_orthopoly_hermite_he, rm_orthopoly_hermite_he_with_derivative, rm_orthopoly_hermite_he_all;
            laguerre, laguerre_l, laguerre_l_with_derivative, laguerre_l_all => rm_orthopoly_laguerre_l, rm_orthopoly_laguerre_l_with_derivative, rm_orthopoly_laguerre_l_all;
        );
    }
    mod f32_tests {
        use super::*;
        check!(f32;
            legendre, legendre_p, legendre_p_with_derivative, legendre_p_all => rm_orthopoly_legendre_p_f32, rm_orthopoly_legendre_p_with_derivative_f32, rm_orthopoly_legendre_p_all_f32;
            chebyshev, chebyshev_t, chebyshev_t_with_derivative, chebyshev_t_all => rm_orthopoly_chebyshev_t_f32, rm_orthopoly_chebyshev_t_with_derivative_f32, rm_orthopoly_chebyshev_t_all_f32;
            chebyshev, chebyshev_u, chebyshev_u_with_derivative, chebyshev_u_all => rm_orthopoly_chebyshev_u_f32, rm_orthopoly_chebyshev_u_with_derivative_f32, rm_orthopoly_chebyshev_u_all_f32;
            hermite, hermite_h, hermite_h_with_derivative, hermite_h_all => rm_orthopoly_hermite_h_f32, rm_orthopoly_hermite_h_with_derivative_f32, rm_orthopoly_hermite_h_all_f32;
            hermite, hermite_he, hermite_he_with_derivative, hermite_he_all => rm_orthopoly_hermite_he_f32, rm_orthopoly_hermite_he_with_derivative_f32, rm_orthopoly_hermite_he_all_f32;
            laguerre, laguerre_l, laguerre_l_with_derivative, laguerre_l_all => rm_orthopoly_laguerre_l_f32, rm_orthopoly_laguerre_l_with_derivative_f32, rm_orthopoly_laguerre_l_all_f32;
        );
    }
    #[test]
    fn metadata_layout_and_text() {
        for (status, name) in ["ok", "invalid_input", "order_too_large", "length_mismatch", "empty_slice", "no_convergence", "null_pointer", "panic", "unknown_error", "unknown_family"].iter().enumerate() {
            // SAFETY: status_name returns a static nul-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_orthopoly_status_name(status as i32)) }.to_str().unwrap(), *name);
        }
        // SAFETY: metadata exports return static nul-terminated strings.
        unsafe {
            assert_eq!(CStr::from_ptr(rm_orthopoly_status_name(99)).to_str().unwrap(), "unknown");
            assert_eq!(CStr::from_ptr(rm_orthopoly_version()).to_str().unwrap(), ricemath_orthopoly::VERSION);
        }
        assert_eq!(rm_orthopoly_max_order(), 1048576);
        assert_eq!(size_of::<RmOrthopolyError>(), 104);
        assert_eq!(core::mem::offset_of!(RmOrthopolyError, value), 0);
        assert_eq!(core::mem::offset_of!(RmOrthopolyError, limit), 8);
        assert_eq!(core::mem::offset_of!(RmOrthopolyError, status), 16);
        assert_eq!(core::mem::offset_of!(RmOrthopolyError, name), 20);
        assert_eq!(core::mem::offset_of!(RmOrthopolyError, reason), 40);
        let bytes = text_bytes::<20>("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
        assert_eq!(&bytes[..19], &[b'a' as c_char; 19]);
        assert_eq!(bytes[19], 0);
    }
}
