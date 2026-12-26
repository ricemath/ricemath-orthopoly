//! C exports for associated Legendre functions, spherical harmonics and Zernike polynomials.
//! Enum arguments are `int32_t`: phase 0 = Condon-Shortley, 1 = omitted; normalisation 0 = unit,
//! 1 = orthonormal; index order 0 = OSA, 1 = Noll. Any other value gives status 1 (name `phase`,
//! `norm` or `order`). Status, detail and null-pointer rules are those of the lib root.
use super::{RmOrthopolyError, guarded, output_slice};
use ricemath_orthopoly::Error;
use ricemath_orthopoly::assoc_legendre::{self as al, Phase};
use ricemath_orthopoly::zernike::{self as zk, IndexOrder, Normalisation};

fn phase(code: i32) -> Result<Phase, Error> {
    match code {
        0 => Ok(Phase::CondonShortley),
        1 => Ok(Phase::Omitted),
        _ => Err(Error::InvalidInput {
            name: "phase",
            reason: "unknown phase code",
        }),
    }
}
fn norm(code: i32) -> Result<Normalisation, Error> {
    match code {
        0 => Ok(Normalisation::Unit),
        1 => Ok(Normalisation::Orthonormal),
        _ => Err(Error::InvalidInput {
            name: "norm",
            reason: "unknown normalisation code",
        }),
    }
}
fn order(code: i32) -> Result<IndexOrder, Error> {
    match code {
        0 => Ok(IndexOrder::Osa),
        1 => Ok(IndexOrder::Noll),
        _ => Err(Error::InvalidInput {
            name: "order",
            reason: "unknown index order code",
        }),
    }
}
unsafe fn input_slice<'a, T>(p: *const T, len: usize) -> &'a [T] {
    if len == 0 {
        return &[];
    }
    // SAFETY: caller guarantees aligned storage valid for len items.
    unsafe { core::slice::from_raw_parts(p, len) }
}

macro_rules! export {
    ($name:ident($($arg:ident: $ty:ty),* $(,)?), $null:expr, $body:expr) => {
        /// C export; see `ricemath_orthopoly.h` for the arguments and statuses.
        /// # Safety
        /// Non-null pointers must be aligned, valid for their items and must not overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty,)* detail: *mut RmOrthopolyError) -> i32 {
            // SAFETY: pointers satisfy the documented C boundary contract.
            unsafe { guarded(detail, $null, || { $body }) }
        }
    };
}

// The three normalisations, written out so each C name is searchable.
macro_rules! legendre_fns {
    ($t:ty;
     $p:ident $pd:ident $pa:ident $pf:ident $pfd:ident $pfa:ident
     $o:ident $od:ident $oa:ident $of:ident $ofd:ident $ofa:ident
     $s:ident $sd:ident $sa:ident $sf:ident $sfd:ident $sfa:ident
     $c:ident $r:ident) => {
        legendre_one!($t; $p, $pd, $pa, al::$pf, al::$pfd, al::$pfa);
        legendre_one!($t; $o, $od, $oa, al::$of, al::$ofd, al::$ofa);
        legendre_one!($t; $s, $sd, $sa, al::$sf, al::$sfd, al::$sfa);
        export!($c(l: usize, m: isize, theta: $t, phi: $t, ph: i32, re: *mut $t, im: *mut $t),
            re.is_null() || im.is_null(), {
            let (a, b) = al::complex_spherical_harmonic(l, m, theta, phi, phase(ph)?)?;
            re.write(a);
            im.write(b);
            Ok(())
        });
        export!($r(l: usize, m: isize, theta: $t, phi: $t, ph: i32, out: *mut $t), out.is_null(), {
            out.write(al::real_spherical_harmonic(l, m, theta, phi, phase(ph)?)?);
            Ok(())
        });
    };
}
macro_rules! legendre_one {
    ($t:ty; $p:ident, $d:ident, $a:ident, $fp:path, $fd:path, $fa:path) => {
        export!(
            $p(l: usize, m: usize, x: $t, ph: i32, out: *mut $t),
            out.is_null(),
            {
                out.write($fp(l, m, x, phase(ph)?)?);
                Ok(())
            }
        );
        export!(
            $d(l: usize, m: usize, theta: $t, ph: i32, value: *mut $t, dtheta: *mut $t),
            value.is_null() || dtheta.is_null(),
            {
                let (v, t) = $fd(l, m, theta, phase(ph)?)?;
                value.write(v);
                dtheta.write(t);
                Ok(())
            }
        );
        export!(
            $a(lmax: usize, x: $t, ph: i32, out: *mut $t, len: usize),
            len > 0 && out.is_null(),
            { $fa(lmax, x, phase(ph)?, output_slice(out, len)) }
        );
    };
}
legendre_fns!(f64;
    rm_orthopoly_assoc_legendre_p rm_orthopoly_assoc_legendre_p_with_dtheta rm_orthopoly_assoc_legendre_p_all
        assoc_legendre_p assoc_legendre_p_with_dtheta assoc_legendre_p_all
    rm_orthopoly_assoc_legendre_p_orthonormal rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta rm_orthopoly_assoc_legendre_p_orthonormal_all
        assoc_legendre_p_orthonormal assoc_legendre_p_orthonormal_with_dtheta assoc_legendre_p_orthonormal_all
    rm_orthopoly_assoc_legendre_p_schmidt rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta rm_orthopoly_assoc_legendre_p_schmidt_all
        assoc_legendre_p_schmidt assoc_legendre_p_schmidt_with_dtheta assoc_legendre_p_schmidt_all
    rm_orthopoly_complex_spherical_harmonic rm_orthopoly_real_spherical_harmonic);
legendre_fns!(f32;
    rm_orthopoly_assoc_legendre_p_f32 rm_orthopoly_assoc_legendre_p_with_dtheta_f32 rm_orthopoly_assoc_legendre_p_all_f32
        assoc_legendre_p assoc_legendre_p_with_dtheta assoc_legendre_p_all
    rm_orthopoly_assoc_legendre_p_orthonormal_f32 rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32 rm_orthopoly_assoc_legendre_p_orthonormal_all_f32
        assoc_legendre_p_orthonormal assoc_legendre_p_orthonormal_with_dtheta assoc_legendre_p_orthonormal_all
    rm_orthopoly_assoc_legendre_p_schmidt_f32 rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32 rm_orthopoly_assoc_legendre_p_schmidt_all_f32
        assoc_legendre_p_schmidt assoc_legendre_p_schmidt_with_dtheta assoc_legendre_p_schmidt_all
    rm_orthopoly_complex_spherical_harmonic_f32 rm_orthopoly_real_spherical_harmonic_f32);

macro_rules! zernike_fns {
    ($t:ty; $rad:ident $radd:ident $z:ident $zg:ident $w:ident $wg:ident $fit:ident $rms:ident $rmst:ident) => {
        export!(
            $rad(n: usize, m: isize, rho: $t, out: *mut $t),
            out.is_null(),
            {
                out.write(zk::zernike_radial(n, m, rho)?);
                Ok(())
            }
        );
        export!(
            $radd(n: usize, m: isize, rho: $t, value: *mut $t, derivative: *mut $t),
            value.is_null() || derivative.is_null(),
            {
                let (v, d) = zk::zernike_radial_with_derivative(n, m, rho)?;
                value.write(v);
                derivative.write(d);
                Ok(())
            }
        );
        export!(
            $z(n: usize, m: isize, rho: $t, theta: $t, nm: i32, out: *mut $t),
            out.is_null(),
            {
                out.write(zk::zernike(n, m, rho, theta, norm(nm)?)?);
                Ok(())
            }
        );
        export!(
            $zg(
                n: usize,
                m: isize,
                x: $t,
                y: $t,
                nm: i32,
                value: *mut $t,
                dx: *mut $t,
                dy: *mut $t,
            ),
            value.is_null() || dx.is_null() || dy.is_null(),
            {
                let (v, a, b) = zk::zernike_with_gradient(n, m, x, y, norm(nm)?)?;
                value.write(v);
                dx.write(a);
                dy.write(b);
                Ok(())
            }
        );
        export!(
            $w(
                coeffs: *const $t,
                ncoeffs: usize,
                ord: i32,
                nm: i32,
                rho: $t,
                theta: $t,
                out: *mut $t,
            ),
            out.is_null() || (ncoeffs > 0 && coeffs.is_null()),
            {
                out.write(zk::zernike_wavefront(
                    input_slice(coeffs, ncoeffs),
                    order(ord)?,
                    norm(nm)?,
                    rho,
                    theta,
                )?);
                Ok(())
            }
        );
        export!(
            $wg(
                coeffs: *const $t,
                ncoeffs: usize,
                ord: i32,
                nm: i32,
                x: $t,
                y: $t,
                value: *mut $t,
                dx: *mut $t,
                dy: *mut $t,
            ),
            value.is_null() || dx.is_null() || dy.is_null() || (ncoeffs > 0 && coeffs.is_null()),
            {
                let (v, a, b) = zk::zernike_wavefront_with_gradient(
                    input_slice(coeffs, ncoeffs),
                    order(ord)?,
                    norm(nm)?,
                    x,
                    y,
                )?;
                value.write(v);
                dx.write(a);
                dy.write(b);
                Ok(())
            }
        );
        export!(
            $fit(
                ord: i32,
                nm: i32,
                xs: *const $t,
                ys: *const $t,
                values: *const $t,
                npoints: usize,
                coeffs: *mut $t,
                ncoeffs: usize,
                work: *mut $t,
                nwork: usize,
            ),
            (npoints > 0 && (xs.is_null() || ys.is_null() || values.is_null()))
                || (ncoeffs > 0 && coeffs.is_null())
                || (nwork > 0 && work.is_null()),
            {
                zk::zernike_fit(
                    order(ord)?,
                    norm(nm)?,
                    input_slice(xs, npoints),
                    input_slice(ys, npoints),
                    input_slice(values, npoints),
                    output_slice(coeffs, ncoeffs),
                    output_slice(work, nwork),
                )
            }
        );
        export!(
            $rms(coeffs: *const $t, ncoeffs: usize, ord: i32, nm: i32, out: *mut $t),
            out.is_null() || (ncoeffs > 0 && coeffs.is_null()),
            {
                out.write(zk::zernike_rms(
                    input_slice(coeffs, ncoeffs),
                    order(ord)?,
                    norm(nm)?,
                )?);
                Ok(())
            }
        );
        export!(
            $rmst(coeffs: *const $t, ncoeffs: usize, ord: i32, nm: i32, out: *mut $t),
            out.is_null() || (ncoeffs > 0 && coeffs.is_null()),
            {
                out.write(zk::zernike_rms_total(
                    input_slice(coeffs, ncoeffs),
                    order(ord)?,
                    norm(nm)?,
                )?);
                Ok(())
            }
        );
    };
}
zernike_fns!(f64; rm_orthopoly_zernike_radial rm_orthopoly_zernike_radial_with_derivative rm_orthopoly_zernike
    rm_orthopoly_zernike_with_gradient rm_orthopoly_zernike_wavefront rm_orthopoly_zernike_wavefront_with_gradient
    rm_orthopoly_zernike_fit rm_orthopoly_zernike_rms rm_orthopoly_zernike_rms_total);
zernike_fns!(f32; rm_orthopoly_zernike_radial_f32 rm_orthopoly_zernike_radial_with_derivative_f32 rm_orthopoly_zernike_f32
    rm_orthopoly_zernike_with_gradient_f32 rm_orthopoly_zernike_wavefront_f32 rm_orthopoly_zernike_wavefront_with_gradient_f32
    rm_orthopoly_zernike_fit_f32 rm_orthopoly_zernike_rms_f32 rm_orthopoly_zernike_rms_total_f32);

/// Work length for `rm_orthopoly_zernike_fit`: (ncoeffs + 1)^2. No status return.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orthopoly_zernike_fit_work_len(ncoeffs: usize) -> usize {
    zk::zernike_fit_work_len(ncoeffs)
}
export!(
    rm_orthopoly_zernike_osa_to_nm(j: usize, n: *mut usize, m: *mut isize),
    n.is_null() || m.is_null(),
    {
        let (a, b) = zk::osa_to_nm(j)?;
        n.write(a);
        m.write(b);
        Ok(())
    }
);
export!(
    rm_orthopoly_zernike_noll_to_nm(j: usize, n: *mut usize, m: *mut isize),
    n.is_null() || m.is_null(),
    {
        let (a, b) = zk::noll_to_nm(j)?;
        n.write(a);
        m.write(b);
        Ok(())
    }
);
export!(
    rm_orthopoly_zernike_nm_to_osa(n: usize, m: isize, j: *mut usize),
    j.is_null(),
    {
        j.write(zk::nm_to_osa(n, m)?);
        Ok(())
    }
);
export!(
    rm_orthopoly_zernike_nm_to_noll(n: usize, m: isize, j: *mut usize),
    j.is_null(),
    {
        j.write(zk::nm_to_noll(n, m)?);
        Ok(())
    }
);
