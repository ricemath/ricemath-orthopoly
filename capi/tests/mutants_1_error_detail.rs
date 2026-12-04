//! Regression coverage for the `NoConvergence` error-detail match arm.
use core::ffi::CStr;
use core::ptr::null_mut;
use ricemath_orthopoly::Error;
use ricemath_orthopoly_capi as capi;

fn poisoned_detail() -> capi::RmOrthopolyError {
    capi::RmOrthopolyError {
        value: u64::MAX,
        limit: u64::MAX,
        status: -1,
        name: [1; 20],
        reason: [1; 64],
    }
}

fn check_no_convergence(status: i32, detail: &capi::RmOrthopolyError, error: Error) {
    assert!(matches!(error, Error::NoConvergence { .. }), "{error:?}");
    let Error::NoConvergence { reason } = error else {
        return;
    };
    assert_eq!(status, 5);
    assert_eq!(status, capi::RM_ORTHOPOLY_NO_CONVERGENCE);
    assert_eq!(detail.status, status);
    assert_eq!(detail.value, 0);
    assert_eq!(detail.limit, 0);
    assert_eq!(detail.name, [0; 20]);
    let expected = reason.bytes().take(63).chain(core::iter::repeat(0));
    for (&actual, expected) in detail.reason.iter().zip(expected) {
        assert_eq!(u8::try_from(actual), Ok(expected));
    }
    // SAFETY: the exported status helper returns a static nul-terminated string.
    let name = unsafe { CStr::from_ptr(capi::rm_orthopoly_status_name(status)) };
    assert_eq!(name.to_bytes_with_nul(), b"no_convergence\0");
}

macro_rules! recurrence_error_test {
    ($test:ident, $float:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given finite extreme coefficients, when QL overflows, then the C
            // status and complete detail match the core NoConvergence error.
            let alpha = [-<$float>::MAX, <$float>::MAX];
            let beta: [$float; 2] = [1.0; 2];
            let (mut nodes, mut weights, mut work) = ([<$float>::default(); 2], [0.0; 2], [0.0; 2]);
            let (mut core_nodes, mut core_weights, mut core_work) = (nodes, weights, work);
            let error = ricemath_orthopoly::gauss_from_recurrence(
                &alpha,
                &beta,
                &mut core_nodes,
                &mut core_weights,
                &mut core_work,
            )
            .unwrap_err();
            let mut detail = poisoned_detail();
            // SAFETY: inputs and distinct output arrays each hold two aligned
            // elements; detail is valid exclusive storage for one error struct.
            let status = unsafe {
                capi::$export(
                    alpha.as_ptr(),
                    beta.as_ptr(),
                    nodes.as_mut_ptr(),
                    weights.as_mut_ptr(),
                    work.as_mut_ptr(),
                    2,
                    &mut detail,
                )
            };
            check_no_convergence(status, &detail, error);
            // Failed calls leave output arrays undefined; only the error is contractual.
            // Given an optional null detail, when the same overflow occurs, then
            // the exported function still returns the exact NoConvergence status.
            // SAFETY: arrays satisfy the same contract; null detail is permitted.
            let status = unsafe {
                capi::$export(
                    alpha.as_ptr(),
                    beta.as_ptr(),
                    nodes.as_mut_ptr(),
                    weights.as_mut_ptr(),
                    work.as_mut_ptr(),
                    2,
                    null_mut(),
                )
            };
            assert_eq!(status, 5);

            // Given the largest finite diagonal and order one, when no iteration
            // is needed, then the boundary succeeds and output bits match the core.
            let alpha = [<$float>::MAX];
            let beta: [$float; 1] = [1.0];
            ricemath_orthopoly::gauss_from_recurrence(
                &alpha,
                &beta,
                &mut core_nodes[..1],
                &mut core_weights[..1],
                &mut core_work[..1],
            )
            .unwrap();
            // SAFETY: inputs hold one element; distinct output arrays have space
            // for that element, and detail is valid exclusive storage.
            let status = unsafe {
                capi::$export(
                    alpha.as_ptr(),
                    beta.as_ptr(),
                    nodes.as_mut_ptr(),
                    weights.as_mut_ptr(),
                    work.as_mut_ptr(),
                    1,
                    &mut detail,
                )
            };
            assert_eq!(status, 0);
            assert_eq!(
                detail,
                capi::RmOrthopolyError {
                    value: 0,
                    limit: 0,
                    status: 0,
                    name: [0; 20],
                    reason: [0; 64],
                }
            );
            assert_eq!(nodes[0].to_bits(), core_nodes[0].to_bits());
            assert_eq!(weights[0].to_bits(), core_weights[0].to_bits());
        }
    };
}

recurrence_error_test!(
    recurrence_overflow_error_detail_f64,
    f64,
    rm_orthopoly_gauss_from_recurrence
);
recurrence_error_test!(
    recurrence_overflow_error_detail_f32,
    f32,
    rm_orthopoly_gauss_from_recurrence_f32
);
