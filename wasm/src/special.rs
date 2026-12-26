//! WebAssembly exports for associated Legendre functions, spherical harmonics and Zernike polynomials.
//! Selectors: kind 0 plain, 1 orthonormal, 2 Schmidt (associated Legendre); harmonic 0 complex, 1 real;
//! rms 0 piston left out, 1 piston kept; radial 0 value, 1 value with derivative; index map 0 OSA to
//! (n, m), 1 Noll to (n, m), 2 (n, m) to OSA, 3 (n, m) to Noll. Phase, norm and order codes are those of
//! the C API. Results go to the array `out` that the caller owns (1 to 3 items); only success writes it.
//! Unknown selectors return 100 without calling the C API.
use super::{BUFFERS, RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE, blank};
use ricemath_orthopoly_capi as capi;

macro_rules! aliases {
    ($m:ident; $($name:ident => $c:ident;)*) => {
        mod $m { $(pub(super) use super::capi::$c as $name;)* }
    };
}
aliases! { c64;
    al => rm_orthopoly_assoc_legendre_p; al_o => rm_orthopoly_assoc_legendre_p_orthonormal; al_s => rm_orthopoly_assoc_legendre_p_schmidt;
    dt => rm_orthopoly_assoc_legendre_p_with_dtheta; dt_o => rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta; dt_s => rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta;
    all => rm_orthopoly_assoc_legendre_p_all; all_o => rm_orthopoly_assoc_legendre_p_orthonormal_all; all_s => rm_orthopoly_assoc_legendre_p_schmidt_all;
    complex => rm_orthopoly_complex_spherical_harmonic; real => rm_orthopoly_real_spherical_harmonic;
    radial => rm_orthopoly_zernike_radial; radial_d => rm_orthopoly_zernike_radial_with_derivative;
    zern => rm_orthopoly_zernike; grad => rm_orthopoly_zernike_with_gradient;
    wave => rm_orthopoly_zernike_wavefront; wave_g => rm_orthopoly_zernike_wavefront_with_gradient;
    fit => rm_orthopoly_zernike_fit; rms => rm_orthopoly_zernike_rms; rms_t => rm_orthopoly_zernike_rms_total;
}
aliases! { c32;
    al => rm_orthopoly_assoc_legendre_p_f32; al_o => rm_orthopoly_assoc_legendre_p_orthonormal_f32; al_s => rm_orthopoly_assoc_legendre_p_schmidt_f32;
    dt => rm_orthopoly_assoc_legendre_p_with_dtheta_f32; dt_o => rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32; dt_s => rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32;
    all => rm_orthopoly_assoc_legendre_p_all_f32; all_o => rm_orthopoly_assoc_legendre_p_orthonormal_all_f32; all_s => rm_orthopoly_assoc_legendre_p_schmidt_all_f32;
    complex => rm_orthopoly_complex_spherical_harmonic_f32; real => rm_orthopoly_real_spherical_harmonic_f32;
    radial => rm_orthopoly_zernike_radial_f32; radial_d => rm_orthopoly_zernike_radial_with_derivative_f32;
    zern => rm_orthopoly_zernike_f32; grad => rm_orthopoly_zernike_with_gradient_f32;
    wave => rm_orthopoly_zernike_wavefront_f32; wave_g => rm_orthopoly_zernike_wavefront_with_gradient_f32;
    fit => rm_orthopoly_zernike_fit_f32; rms => rm_orthopoly_zernike_rms_f32; rms_t => rm_orthopoly_zernike_rms_total_f32;
}
macro_rules! unknown {
    ($detail:ident) => {{
        $detail.write(blank(RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE));
        return RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE;
    }};
}
macro_rules! special {
    ($t:ty, $c:ident; $al:ident, $dt:ident, $all:ident, $harm:ident, $rad:ident, $zern:ident, $grad:ident, $wave:ident, $fit:ident, $rms:ident) => {
        boundary!($al(kind: u32, l: usize, m: usize, x: $t, phase: i32, out: *mut $t); "Associated Legendre value; kind 0 plain, 1 orthonormal, 2 Schmidt; 100 for another kind."; detail; {
            match kind {
                0 => $c::al(l, m, x, phase, out, detail),
                1 => $c::al_o(l, m, x, phase, out, detail),
                2 => $c::al_s(l, m, x, phase, out, detail),
                _ => unknown!(detail),
            }
        });
        boundary!($dt(kind: u32, l: usize, m: usize, theta: $t, phase: i32, out: *mut $t); "Associated Legendre value and derivative in theta into `out[0..2]`."; detail; {
            let d = out.wrapping_add(1);
            match kind {
                0 => $c::dt(l, m, theta, phase, out, d, detail),
                1 => $c::dt_o(l, m, theta, phase, out, d, detail),
                2 => $c::dt_s(l, m, theta, phase, out, d, detail),
                _ => unknown!(detail),
            }
        });
        boundary!($all(kind: u32, lmax: usize, x: $t, phase: i32, out: *mut $t, len: usize); "Associated Legendre table of all degrees up to lmax."; detail; {
            match kind {
                0 => $c::all(lmax, x, phase, out, len, detail),
                1 => $c::all_o(lmax, x, phase, out, len, detail),
                2 => $c::all_s(lmax, x, phase, out, len, detail),
                _ => unknown!(detail),
            }
        });
        boundary!($harm(kind: u32, l: usize, m: isize, theta: $t, phi: $t, phase: i32, out: *mut $t); "Spherical harmonic; kind 0 complex (re, im in `out[0..2]`), 1 real (`out[0]`)."; detail; {
            match kind {
                0 => $c::complex(l, m, theta, phi, phase, out, out.wrapping_add(1), detail),
                1 => $c::real(l, m, theta, phi, phase, out, detail),
                _ => unknown!(detail),
            }
        });
        boundary!($rad(deriv: u32, n: usize, m: isize, rho: $t, out: *mut $t); "Radial Zernike polynomial; deriv 1 adds the slope in `out[1]`."; detail; {
            match deriv {
                0 => $c::radial(n, m, rho, out, detail),
                1 => $c::radial_d(n, m, rho, out, out.wrapping_add(1), detail),
                _ => unknown!(detail),
            }
        });
        boundary!($zern(n: usize, m: isize, rho: $t, theta: $t, norm: i32, out: *mut $t); "Zernike polynomial at polar coordinates."; detail; {
            $c::zern(n, m, rho, theta, norm, out, detail)
        });
        boundary!($grad(n: usize, m: isize, x: $t, y: $t, norm: i32, out: *mut $t); "Zernike value and Cartesian gradient into `out[0..3]`."; detail; {
            $c::grad(n, m, x, y, norm, out, out.wrapping_add(1), out.wrapping_add(2), detail)
        });
        boundary!($wave(coeffs: *const $t, len: usize, order: i32, norm: i32, rho: $t, theta: $t, out: *mut $t, gradient: u32); "Wavefront sum; gradient 1 reads (rho, theta) as (x, y) and writes value, dx, dy to `out[0..3]`."; detail; {
            match gradient {
                0 => $c::wave(coeffs, len, order, norm, rho, theta, out, detail),
                1 => $c::wave_g(coeffs, len, order, norm, rho, theta, out, out.wrapping_add(1), out.wrapping_add(2), detail),
                _ => unknown!(detail),
            }
        });
        boundary!($fit(order: i32, norm: i32, xs: *const $t, ys: *const $t, values: *const $t, npoints: usize, coeffs: *mut $t, ncoeffs: usize, work: *mut $t, nwork: usize); "Least-squares Zernike fit."; detail; {
            $c::fit(order, norm, xs, ys, values, npoints, coeffs, ncoeffs, work, nwork, detail)
        });
        boundary!($rms(total: u32, coeffs: *const $t, len: usize, order: i32, norm: i32, out: *mut $t); "Rms wavefront error; total 1 keeps the piston."; detail; {
            match total {
                0 => $c::rms(coeffs, len, order, norm, out, detail),
                1 => $c::rms_t(coeffs, len, order, norm, out, detail),
                _ => unknown!(detail),
            }
        });
    };
}
special!(f64, c64; rm_orthopoly_wasm_assoc, rm_orthopoly_wasm_assoc_dtheta, rm_orthopoly_wasm_assoc_all, rm_orthopoly_wasm_harmonic, rm_orthopoly_wasm_zernike_radial, rm_orthopoly_wasm_zernike, rm_orthopoly_wasm_zernike_gradient, rm_orthopoly_wasm_zernike_wavefront, rm_orthopoly_wasm_zernike_fit, rm_orthopoly_wasm_zernike_rms);
special!(f32, c32; rm_orthopoly_wasm_assoc_f32, rm_orthopoly_wasm_assoc_dtheta_f32, rm_orthopoly_wasm_assoc_all_f32, rm_orthopoly_wasm_harmonic_f32, rm_orthopoly_wasm_zernike_radial_f32, rm_orthopoly_wasm_zernike_f32, rm_orthopoly_wasm_zernike_gradient_f32, rm_orthopoly_wasm_zernike_wavefront_f32, rm_orthopoly_wasm_zernike_fit_f32, rm_orthopoly_wasm_zernike_rms_f32);

/// Index maps; kind 0 OSA to (n, m), 1 Noll to (n, m), 2 (n, m) to OSA, 3 (n, m) to Noll.
/// Kinds 0 and 1 write `out[0..2]`; kinds 2 and 3 write `out[0]`; other kinds return 100.
/// # Safety
/// Serialize calls; `out` must hold two f64 items.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orthopoly_wasm_zernike_index(
    kind: u32,
    a: usize,
    b: isize,
    out: *mut f64,
) -> i32 {
    let detail = BUFFERS.error.get();
    if kind > 3 {
        // SAFETY: the error record is the module buffer.
        unsafe { detail.write(blank(RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE)) };
        return RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE;
    }
    let (mut n, mut m, mut j) = (0_usize, 0_isize, 0_usize);
    let (pn, pm, pj) = (&raw mut n, &raw mut m, &raw mut j);
    let status = match kind {
        // SAFETY: the outputs are local and exclusive; the error record is the module buffer.
        0 => unsafe { capi::rm_orthopoly_zernike_osa_to_nm(a, pn, pm, detail) },
        // SAFETY: as above.
        1 => unsafe { capi::rm_orthopoly_zernike_noll_to_nm(a, pn, pm, detail) },
        // SAFETY: as above.
        2 => unsafe { capi::rm_orthopoly_zernike_nm_to_osa(a, b, pj, detail) },
        // SAFETY: as above.
        _ => unsafe { capi::rm_orthopoly_zernike_nm_to_noll(a, b, pj, detail) },
    };
    if status == 0 && !out.is_null() {
        let small = |v: usize| f64::from(u32::try_from(v).unwrap_or(u32::MAX));
        if kind < 2 {
            // SAFETY: the caller supplies two writable items.
            unsafe { out.write(small(n)) };
            // SAFETY: as above.
            unsafe {
                out.wrapping_add(1)
                    .write(f64::from(i32::try_from(m).unwrap_or(0)));
            }
        } else {
            // SAFETY: the caller supplies two writable items.
            unsafe { out.write(small(j)) };
        }
    }
    status
}
/// Work length of the Zernike fit for `ncoeffs` coefficients.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orthopoly_wasm_zernike_fit_work_len(ncoeffs: usize) -> usize {
    capi::rm_orthopoly_zernike_fit_work_len(ncoeffs)
}
