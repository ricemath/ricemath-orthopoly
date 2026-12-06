//! Discrete-measure replay and input-contract checks.

mod common;

use ricemath_orthopoly::Float;
use ricemath_orthopoly::discrete::{lanczos, stieltjes};

#[test]
fn stieltjes_replays_the_fixtures() {
    assert_eq!(
        common::tables::replay_discrete::<f64, _>("stieltjes", |x, w, a, b| {
            let mut work = vec![f64::ZERO; 2 * x.len()];
            stieltjes(x, w, a, b, &mut work)
        }),
        1300
    );
    assert_eq!(
        common::tables::replay_discrete::<f32, _>("stieltjes", |x, w, a, b| {
            let mut work = vec![f32::ZERO; 2 * x.len()];
            stieltjes(x, w, a, b, &mut work)
        }),
        1300
    );
}

#[test]
fn lanczos_replays_the_fixtures() {
    assert_eq!(
        common::tables::replay_discrete::<f64, _>("lanczos", |x, w, a, b| {
            let mut work = vec![f64::ZERO; 2 * x.len()];
            lanczos(x, w, a, b, &mut work)
        }),
        1300
    );
    assert_eq!(
        common::tables::replay_discrete::<f32, _>("lanczos", |x, w, a, b| {
            let mut work = vec![f32::ZERO; 2 * x.len()];
            lanczos(x, w, a, b, &mut work)
        }),
        1300
    );
}

fn edge_cases<T: Float>() {
    use ricemath_orthopoly::Error;
    for method in [stieltjes::<T>, lanczos::<T>] {
        let sentinel = T::from_f64(7.0);
        let (mut a, mut b, mut work) = ([sentinel; 2], [sentinel; 2], [sentinel; 4]);
        let x = [-T::ONE, T::ONE];
        let w = [T::ONE; 2];
        // Simultaneous faults verify the specified order of validation.
        assert_eq!(
            method(&[], &[], &mut a, &mut b, &mut []),
            Err(Error::EmptySlice { name: "nodes" })
        );
        assert_eq!(
            method(&x, &[], &mut a, &mut [], &mut []),
            Err(Error::LengthMismatch {
                name: "weights",
                expected: 2,
                found: 0
            })
        );
        assert_eq!(
            method(&x, &w, &mut a, &mut [], &mut []),
            Err(Error::LengthMismatch {
                name: "beta",
                expected: 2,
                found: 0
            })
        );
        assert_eq!(
            method(&x, &w, &mut [], &mut [], &mut []),
            Err(Error::LengthMismatch {
                name: "alpha",
                expected: 2,
                found: 0
            })
        );
        assert_eq!(
            method(&x, &w, &mut a, &mut b, &mut []),
            Err(Error::LengthMismatch {
                name: "work",
                expected: 4,
                found: 0
            })
        );
        for bad in [T::ZERO, -T::ONE, T::INFINITY, T::from_f64(f64::NAN)] {
            assert!(matches!(
                method(&[T::INFINITY; 2], &[bad, T::ONE], &mut a, &mut b, &mut work),
                Err(Error::InvalidInput {
                    name: "weights",
                    ..
                })
            ));
        }
        for bad in [T::INFINITY, T::from_f64(f64::NAN)] {
            assert!(matches!(
                method(&[bad, T::ONE], &w, &mut a, &mut b, &mut work),
                Err(Error::InvalidInput { name: "nodes", .. })
            ));
        }
        assert_eq!(a, [sentinel; 2]);
        assert_eq!(b, [sentinel; 2]);
        assert_eq!(work, [sentinel; 4]);

    }
}

fn small_measures<T: Float>() {
    for method in [stieltjes::<T>, lanczos::<T>] {
        let (mut a, mut b, mut work) = ([T::ZERO; 2], [T::ZERO; 2], [T::ZERO; 4]);
        method(
            &[T::HALF],
            &[T::ONE],
            &mut a[..1],
            &mut b[..1],
            &mut work[..2],
        )
        .unwrap();
        assert_eq!(a[0], T::HALF);
        assert_eq!(b[0], T::ONE);

        // Reverse node order and unequal weights; compare full and prefix results.
        let x = [T::ONE, -T::ONE];
        let w = [T::ONE, T::from_f64(3.0)];
        method(&x, &w, &mut a, &mut b, &mut work).unwrap();
        let tol = T::from_f64(32.0) * T::EPSILON;
        assert!((a[0] + T::HALF).abs() <= tol);
        assert!((a[1] - T::HALF).abs() <= tol);
        assert_eq!(b[0], T::from_f64(4.0));
        assert!((b[1] - T::from_f64(0.75)).abs() <= tol);
        let (mut ap, mut bp) = ([T::ZERO], [T::ZERO]);
        method(&x, &w, &mut ap, &mut bp, &mut work).unwrap();
        assert_eq!((ap[0], bp[0]), (a[0], b[0]));
    }
}

#[test]
fn discrete_input_contract_and_small_measures() {
    edge_cases::<f32>();
    edge_cases::<f64>();
    small_measures::<f32>();
    small_measures::<f64>();
}
