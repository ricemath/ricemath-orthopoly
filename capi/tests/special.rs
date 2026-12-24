//! C exports for associated Legendre and Zernike: agree with the core and report errors.
use ricemath_orthopoly::{assoc_legendre as al, zernike as zk};
use ricemath_orthopoly_capi::special::*;
use ricemath_orthopoly_capi::{
    RM_ORTHOPOLY_INVALID_INPUT, RM_ORTHOPOLY_NULL_POINTER, RM_ORTHOPOLY_OK, RmOrthopolyError,
};

fn blank() -> RmOrthopolyError {
    // SAFETY: the struct is plain integers and byte arrays; zero is valid.
    unsafe { core::mem::zeroed() }
}

#[test]
fn legendre_matches_core_and_rejects_bad_phase() {
    let mut d = blank();
    let mut out = 0.0_f64;
    let want = al::assoc_legendre_p(5, 2, 0.3_f64, al::Phase::CondonShortley).unwrap();
    // SAFETY: pointers are valid locals.
    let st = unsafe { rm_orthopoly_assoc_legendre_p(5, 2, 0.3, 0, &raw mut out, &raw mut d) };
    assert_eq!(st, RM_ORTHOPOLY_OK);
    assert_eq!(out.to_bits(), want.to_bits());
    // SAFETY: as above.
    let st = unsafe { rm_orthopoly_assoc_legendre_p(5, 2, 0.3, 9, &raw mut out, &raw mut d) };
    assert_eq!(st, RM_ORTHOPOLY_INVALID_INPUT);
    assert_eq!(d.name[0].to_ne_bytes()[0], b'p');
    // SAFETY: a null output is allowed and gives status 6.
    let st =
        unsafe { rm_orthopoly_assoc_legendre_p(5, 2, 0.3, 0, core::ptr::null_mut(), &raw mut d) };
    assert_eq!(st, RM_ORTHOPOLY_NULL_POINTER);
}

#[test]
fn legendre_table_and_harmonics() {
    let mut d = blank();
    let mut t = [0.0_f32; 10];
    // SAFETY: t has (3+1)(3+2)/2 = 10 items.
    let st =
        unsafe { rm_orthopoly_assoc_legendre_p_all_f32(3, 0.5, 1, t.as_mut_ptr(), 10, &raw mut d) };
    assert_eq!(st, RM_ORTHOPOLY_OK);
    let want = al::assoc_legendre_p(3, 1, 0.5_f32, al::Phase::Omitted).unwrap();
    assert_eq!(t[3 * 4 / 2 + 1].to_bits(), want.to_bits());
    let (mut re, mut im) = (0.0_f64, 0.0_f64);
    // SAFETY: pointers are valid locals.
    let st = unsafe {
        rm_orthopoly_complex_spherical_harmonic(
            3,
            -2,
            0.7,
            1.1,
            0,
            &raw mut re,
            &raw mut im,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_ORTHOPOLY_OK);
    let (a, b) =
        al::complex_spherical_harmonic(3, -2, 0.7_f64, 1.1, al::Phase::CondonShortley).unwrap();
    assert_eq!((re.to_bits(), im.to_bits()), (a.to_bits(), b.to_bits()));
    // SAFETY: as above; l < |m| is invalid.
    let st =
        unsafe { rm_orthopoly_real_spherical_harmonic(1, 3, 0.7, 1.1, 0, &raw mut re, &raw mut d) };
    assert_ne!(st, RM_ORTHOPOLY_OK);
}

#[test]
fn zernike_matches_core_and_fit_round_trips() {
    let mut d = blank();
    let (mut v, mut gx, mut gy) = (0.0_f64, 0.0_f64, 0.0_f64);
    // SAFETY: pointers are valid locals.
    let st = unsafe {
        rm_orthopoly_zernike_with_gradient(
            4,
            -2,
            0.3,
            0.4,
            1,
            &raw mut v,
            &raw mut gx,
            &raw mut gy,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_ORTHOPOLY_OK);
    let (a, b, c) =
        zk::zernike_with_gradient(4, -2, 0.3_f64, 0.4, zk::Normalisation::Orthonormal).unwrap();
    assert_eq!(
        (v.to_bits(), gx.to_bits(), gy.to_bits()),
        (a.to_bits(), b.to_bits(), c.to_bits())
    );
    // Bad input: a point outside the disc.
    // SAFETY: as above.
    let st = unsafe {
        rm_orthopoly_zernike_with_gradient(
            4,
            -2,
            2.0,
            0.4,
            1,
            &raw mut v,
            &raw mut gx,
            &raw mut gy,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_ORTHOPOLY_INVALID_INPUT);
    // Index maps.
    let (mut n, mut m, mut j) = (0usize, 0isize, 0usize);
    // SAFETY: pointers are valid locals.
    let st = unsafe { rm_orthopoly_zernike_osa_to_nm(4, &raw mut n, &raw mut m, &raw mut d) };
    assert_eq!(st, RM_ORTHOPOLY_OK);
    assert_eq!((n, m), (2, 0));
    // SAFETY: as above.
    let st = unsafe { rm_orthopoly_zernike_nm_to_noll(n, m, &raw mut j, &raw mut d) };
    assert_eq!(st, RM_ORTHOPOLY_OK);
    assert_eq!(j, 4);
}

#[test]
fn zernike_fit_recovers_known_coefficients() {
    let mut d = blank();
    assert_eq!(rm_orthopoly_zernike_fit_work_len(6), 49);
    // Fit known coefficients on a grid.
    let known = [0.5_f64, -0.25, 0.75, 0.1, 0.2, -0.3];
    let (mut xs, mut ys, mut vals) = (vec![], vec![], vec![]);
    for a in -4..=4 {
        for b in -4..=4 {
            let (x, y) = (f64::from(a) / 5.0, f64::from(b) / 5.0);
            if x.hypot(y) <= 1.0 {
                xs.push(x);
                ys.push(y);
                vals.push(
                    zk::zernike_wavefront_with_gradient(
                        &known,
                        zk::IndexOrder::Osa,
                        zk::Normalisation::Unit,
                        x,
                        y,
                    )
                    .unwrap()
                    .0,
                );
            }
        }
    }
    let mut coeffs = [0.0_f64; 6];
    let mut work = vec![0.0_f64; 49];
    // SAFETY: slice lengths match the counts given.
    let st = unsafe {
        rm_orthopoly_zernike_fit(
            0,
            0,
            xs.as_ptr(),
            ys.as_ptr(),
            vals.as_ptr(),
            xs.len(),
            coeffs.as_mut_ptr(),
            6,
            work.as_mut_ptr(),
            49,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_ORTHOPOLY_OK);
    for (c, k) in coeffs.iter().zip(known) {
        assert!((c - k).abs() < 1e-9);
    }
}
