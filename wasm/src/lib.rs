#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_orthopoly::*;
    use std::ffi::CStr;
    macro_rules! check {
        ($t:ty, $ptr:ident; $v:ident, $d:ident, $all:ident, $check:ident, $support:ident, $sym:ident, $rc:ident, $rt:ident, $series:ident, $gauss:ident, $from:ident, $discrete:ident) => {{
            let (a,b,x): ($t,$t,$t) = (0.5,-0.25,0.3);
            let bits = |xs: &[$t]| xs.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
            let result = || *$ptr();
            let pair = || [$ptr().read(), $ptr().add(1).read()];
            // Given each routine code, when evaluated, then all three forms match core bits.
            for code in 0..9 {
                let (expected, derivative) = match code {
                    0 => legendre_p_with_derivative(5,x),
                    1 => chebyshev_t_with_derivative(5,x),
                    2 => chebyshev_u_with_derivative(5,x),
                    3 => hermite_h_with_derivative(5,x),
                    4 => hermite_he_with_derivative(5,x),
                    5 => laguerre_l_with_derivative(5,x),
                    6 => gen_laguerre_l_with_derivative(5,a,x),
                    7 => gegenbauer_c_with_derivative(5,a,x),
                    8 => jacobi_p_with_derivative(5,a,b,x),
                    _ => unreachable!(),
                }.unwrap();
                assert_eq!($v(code,5,a,b,x),0); assert_eq!(result().to_bits(),expected.to_bits());
                assert_eq!($d(code,5,a,b,x),0); assert_eq!(bits(&pair()),bits(&[expected,derivative]));
                let mut out = [0.0;6]; let mut expected = [0.0;6];
                match code {
                    0 => legendre_p_all(x,&mut expected),
                    1 => chebyshev_t_all(x,&mut expected),
                    2 => chebyshev_u_all(x,&mut expected),
                    3 => hermite_h_all(x,&mut expected),
                    4 => hermite_he_all(x,&mut expected),
                    5 => laguerre_l_all(x,&mut expected),
                    6 => gen_laguerre_l_all(a,x,&mut expected),
                    7 => gegenbauer_c_all(a,x,&mut expected),
                    8 => jacobi_p_all(a,b,x,&mut expected),
                    _ => unreachable!(),
                }.unwrap();
                assert_eq!($all(code,a,b,x,out.as_mut_ptr(),6),0); assert_eq!(bits(&out),bits(&expected));
            }
            for code in 0..8 {
                let f = match code { 0=>Family::Legendre,1=>Family::ChebyshevT,2=>Family::ChebyshevU,3=>Family::HermiteH,4=>Family::HermiteHe,5=>Family::Laguerre{alpha:a},6=>Family::Gegenbauer{lambda:a},_=>Family::Jacobi{alpha:a,beta:b} };
                f.check().unwrap(); assert_eq!($check(code,a,b),0);
                assert_eq!($support(code,a,b),0); let (lo,hi) = f.support(); assert_eq!(bits(&pair()),bits(&[lo,hi]));
                assert_eq!($sym(code,a,b),0); assert_eq!(result(),if f.is_symmetric(){1.0}else{0.0});
                let (al,be) = recurrence_coefficients(f,3).unwrap();
                assert_eq!($rc(code,a,b,3),0); assert_eq!(bits(&pair()),bits(&[al,be]));
                let (mut al,mut be,mut ea,mut eb) = ([0.0;8],[0.0;8],[0.0;8],[0.0;8]);
                recurrence_table(f,&mut ea,&mut eb).unwrap();
                assert_eq!($rt(code,a,b,al.as_mut_ptr(),be.as_mut_ptr(),8),0);
                assert_eq!(bits(&al),bits(&ea)); assert_eq!(bits(&be),bits(&eb));
            }
            for kind in 0..2 {
                let coeffs: [$t;3] = [1.0,2.0,3.0];
                let expected = if kind==0 {chebyshev_series(&coeffs,0.5)} else {legendre_series(&coeffs,0.5)}.unwrap();
                assert_eq!($series(kind,coeffs.as_ptr(),3,0.5),0); assert_eq!(result().to_bits(),expected.to_bits());
            }
            let (mut nodes,mut weights,mut work,mut en,mut ew,mut scratch) = ([0.0;5],[0.0;5],[0.0;5],[0.0;5],[0.0;5],[0.0;5]);
            for rule in 0..11 {
                match rule {
                    0 => gauss_legendre(&mut en,&mut ew),
                    1 => gauss_chebyshev_t(&mut en,&mut ew),
                    2 => gauss_chebyshev_u(&mut en,&mut ew),
                    3 => gauss_lobatto_legendre(&mut en,&mut ew),
                    4 => gauss_radau_legendre(&mut en,&mut ew),
                    5 => gauss_hermite(&mut en,&mut ew,&mut scratch),
                    6 => gauss_hermite_e(&mut en,&mut ew,&mut scratch),
                    7 => gauss_laguerre(&mut en,&mut ew,&mut scratch),
                    8 => gauss_gen_laguerre(a,&mut en,&mut ew,&mut scratch),
                    9 => gauss_gegenbauer(a,&mut en,&mut ew,&mut scratch),
                    10 => gauss_jacobi(a,b,&mut en,&mut ew,&mut scratch),
                    _ => unreachable!(),
                }.unwrap();
                let wp = if rule<5 { core::ptr::null_mut() } else {work.as_mut_ptr()};
                assert_eq!($gauss(rule,a,b,nodes.as_mut_ptr(),weights.as_mut_ptr(),wp,5),0);
                assert_eq!(bits(&nodes),bits(&en)); assert_eq!(bits(&weights),bits(&ew));
            }
            let (mut al,mut be) = ([0.0;5],[0.0;5]);
            recurrence_table(Family::Legendre,&mut al,&mut be).unwrap();
            gauss_from_recurrence(&al,&be,&mut en,&mut ew,&mut scratch).unwrap();
            assert_eq!($from(al.as_ptr(),be.as_ptr(),nodes.as_mut_ptr(),weights.as_mut_ptr(),work.as_mut_ptr(),5),0);
            assert_eq!(bits(&nodes),bits(&en)); assert_eq!(bits(&weights),bits(&ew));
            gauss_legendre(&mut nodes,&mut weights).unwrap();
            for method in 0..2 {
                let (mut ea,mut eb,mut work,mut scratch) = ([0.0;5],[0.0;5],[0.0;10],[0.0;10]);
                if method==0 {stieltjes(&nodes,&weights,&mut ea,&mut eb,&mut scratch)} else {lanczos(&nodes,&weights,&mut ea,&mut eb,&mut scratch)}.unwrap();
                assert_eq!($discrete(method,nodes.as_ptr(),weights.as_ptr(),5,al.as_mut_ptr(),be.as_mut_ptr(),5,work.as_mut_ptr()),0);
                assert_eq!(bits(&al),bits(&ea)); assert_eq!(bits(&be),bits(&eb));
            }
            // Given rejected selectors or NaN, then results persist and details describe the failure.
            let old = bits(&pair());
            for status in [$v(9,5,a,b,x),$d(9,5,a,b,x),$all(9,a,b,x,core::ptr::null_mut(),0),$series(2,core::ptr::null(),0,x),$gauss(11,a,b,core::ptr::null_mut(),core::ptr::null_mut(),core::ptr::null_mut(),5),$discrete(2,core::ptr::null(),core::ptr::null(),5,core::ptr::null_mut(),core::ptr::null_mut(),5,core::ptr::null_mut())] {
                assert_eq!(status,100); assert_eq!(bits(&pair()),old);
                assert_eq!(*rm_orthopoly_wasm_error_ptr(),blank(100));
            }
            assert_eq!($v(0,5,a,b,<$t>::NAN),1); assert_eq!(bits(&pair()),old);
            assert_eq!((*rm_orthopoly_wasm_error_ptr()).status,1);
            assert_eq!(CStr::from_ptr((*rm_orthopoly_wasm_error_ptr()).name.as_ptr()).to_bytes(),b"x");
        }};
    }
    #[test]
    fn exports_match_core_and_boundary_contract() {
        // SAFETY: this single test serializes buffers and uses distinct, valid arrays.
        unsafe {
            check!(f64, rm_orthopoly_wasm_result_ptr; rm_orthopoly_wasm_value, rm_orthopoly_wasm_value_with_derivative, rm_orthopoly_wasm_value_all, rm_orthopoly_wasm_family_check, rm_orthopoly_wasm_family_support, rm_orthopoly_wasm_family_is_symmetric, rm_orthopoly_wasm_recurrence_coefficients, rm_orthopoly_wasm_recurrence_table, rm_orthopoly_wasm_series, rm_orthopoly_wasm_gauss, rm_orthopoly_wasm_gauss_from_recurrence, rm_orthopoly_wasm_discrete);
            check!(f32, rm_orthopoly_wasm_result_ptr_f32; rm_orthopoly_wasm_value_f32, rm_orthopoly_wasm_value_with_derivative_f32, rm_orthopoly_wasm_value_all_f32, rm_orthopoly_wasm_family_check_f32, rm_orthopoly_wasm_family_support_f32, rm_orthopoly_wasm_family_is_symmetric_f32, rm_orthopoly_wasm_recurrence_coefficients_f32, rm_orthopoly_wasm_recurrence_table_f32, rm_orthopoly_wasm_series_f32, rm_orthopoly_wasm_gauss_f32, rm_orthopoly_wasm_gauss_from_recurrence_f32, rm_orthopoly_wasm_discrete_f32);
            let p = rm_orthopoly_wasm_alloc(64); assert!(!p.is_null()); assert_eq!(p as usize % 8,0);
            core::ptr::write_bytes(p,0xa5,64); assert_eq!(p.add(63).read(),0xa5); rm_orthopoly_wasm_free(p,64);
            assert!(rm_orthopoly_wasm_alloc(0).is_null()); rm_orthopoly_wasm_free(core::ptr::null_mut(),64); rm_orthopoly_wasm_free(core::ptr::null_mut(),0);
            for (status,name) in [(0,"ok"),(1,"invalid_input"),(100,"unknown_routine")] {
                assert_eq!(CStr::from_ptr(rm_orthopoly_wasm_status_name(status)).to_str().unwrap(),name);
            }
            assert_eq!(CStr::from_ptr(rm_orthopoly_wasm_version()).to_str().unwrap(),VERSION);
            assert_eq!(rm_orthopoly_wasm_max_order(),1048576);
        }
    }
}
