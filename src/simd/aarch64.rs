//! NEON lane steps, with separate multiply and add operations.
use crate::batch::kernel;
use core::arch::aarch64 as arch;
macro_rules! kernels {
    ($t:ty, $u:ty, $n:expr, $r:ident, $ch:ident, $le:ident,
     $load:ident, $store:ident, $set:ident, $mul:ident, $add:ident, $sub:ident,
     $abs:ident, $lt:ident, $select:ident, $iload:ident, $istore:ident, $and:ident;) => {
        /// Runs one recurrence step.
        /// # Safety
        /// The processor must support NEON.
        #[target_feature(enable = "neon")]
        pub(super) unsafe fn $r(
            a: $t,
            b: $t,
            c: $t,
            xs: &[$t],
            p0: &mut [$t],
            p1: &mut [$t],
            done: &mut u64,
        ) {
            assert!(xs.len() <= 64 && p0.len() >= xs.len() && p1.len() >= xs.len());
            let (va, vb, vc) = (arch::$set(a), arch::$set(b), arch::$set(c));
            let mut offset = 0;
            for ((x, q0), q1) in xs
                .chunks_exact($n)
                .zip(p0.chunks_exact_mut($n))
                .zip(p1.chunks_exact_mut($n))
            {
                // SAFETY: x contains exactly a full vector.
                let x = unsafe { arch::$load(x.as_ptr()) };
                // SAFETY: q0 contains exactly a full vector.
                let old0 = unsafe { arch::$load(q0.as_ptr()) };
                // SAFETY: q1 contains exactly a full vector.
                let old1 = unsafe { arch::$load(q1.as_ptr()) };
                let p2 = arch::$sub(
                    arch::$mul(arch::$add(arch::$mul(va, x), vb), old1),
                    arch::$mul(vc, old0),
                );
                let finite = arch::$lt(arch::$abs(p2), arch::$set(<$t>::INFINITY));
                let active: [$u; $n] = core::array::from_fn(|lane| {
                    if *done & (1_u64 << (offset + lane)) == 0 {
                        <$u>::MAX
                    } else {
                        0
                    }
                });
                // SAFETY: active contains exactly a full integer vector.
                let active = unsafe { arch::$iload(active.as_ptr()) };
                let update = arch::$and(finite, active);
                let mut finite_lanes = [0; $n];
                // SAFETY: finite_lanes holds exactly a full integer vector.
                unsafe { arch::$istore(finite_lanes.as_mut_ptr(), finite) };
                for (lane, mask) in finite_lanes.into_iter().enumerate() {
                    if mask == 0 {
                        *done |= 1_u64 << (offset + lane);
                    }
                }
                // SAFETY: q0 contains exactly a full vector.
                unsafe { arch::$store(q0.as_mut_ptr(), arch::$select(update, old1, old0)) };
                // SAFETY: q1 contains exactly a full vector.
                unsafe { arch::$store(q1.as_mut_ptr(), arch::$select(update, p2, old1)) };
                offset += $n;
            }
            let mut tail_done = if offset == 64 { 0 } else { *done >> offset };
            kernel::recurrence_step(
                a,
                b,
                c,
                xs.get(offset..).unwrap_or(&[]),
                p0.get_mut(offset..).unwrap_or(&mut []),
                p1.get_mut(offset..).unwrap_or(&mut []),
                &mut tail_done,
            );
            if offset < 64 {
                *done |= tail_done << offset;
            }
        }
        /// Runs one Chebyshev Clenshaw step.
        /// # Safety
        /// The processor must support NEON.
        #[target_feature(enable = "neon")]
        pub(super) unsafe fn $ch(c: $t, xs: &[$t], b1: &mut [$t], b2: &mut [$t]) {
            assert!(b1.len() >= xs.len() && b2.len() >= xs.len());
            let mut offset = 0;
            for ((x, q1), q2) in xs
                .chunks_exact($n)
                .zip(b1.chunks_exact_mut($n))
                .zip(b2.chunks_exact_mut($n))
            {
                // SAFETY: x contains exactly a full vector.
                let x = unsafe { arch::$load(x.as_ptr()) };
                // SAFETY: q1 contains exactly a full vector.
                let old1 = unsafe { arch::$load(q1.as_ptr()) };
                // SAFETY: q2 contains exactly a full vector.
                let old2 = unsafe { arch::$load(q2.as_ptr()) };
                let next = arch::$sub(
                    arch::$add(
                        arch::$set(c),
                        arch::$mul(arch::$set(2.0), arch::$mul(x, old1)),
                    ),
                    old2,
                );
                // SAFETY: q1 contains exactly a full vector.
                unsafe { arch::$store(q1.as_mut_ptr(), next) };
                // SAFETY: q2 contains exactly a full vector.
                unsafe { arch::$store(q2.as_mut_ptr(), old1) };
                offset += $n;
            }
            kernel::chebyshev_step(
                c,
                xs.get(offset..).unwrap_or(&[]),
                b1.get_mut(offset..).unwrap_or(&mut []),
                b2.get_mut(offset..).unwrap_or(&mut []),
            );
        }
        /// Runs one Legendre Clenshaw step.
        /// # Safety
        /// The processor must support NEON.
        #[target_feature(enable = "neon")]
        pub(super) unsafe fn $le(c: $t, a: $t, cn: $t, xs: &[$t], b1: &mut [$t], b2: &mut [$t]) {
            assert!(b1.len() >= xs.len() && b2.len() >= xs.len());
            let mut offset = 0;
            for ((x, q1), q2) in xs
                .chunks_exact($n)
                .zip(b1.chunks_exact_mut($n))
                .zip(b2.chunks_exact_mut($n))
            {
                // SAFETY: x contains exactly a full vector.
                let x = unsafe { arch::$load(x.as_ptr()) };
                // SAFETY: q1 contains exactly a full vector.
                let old1 = unsafe { arch::$load(q1.as_ptr()) };
                // SAFETY: q2 contains exactly a full vector.
                let old2 = unsafe { arch::$load(q2.as_ptr()) };
                let next = arch::$sub(
                    arch::$add(
                        arch::$set(c),
                        arch::$mul(arch::$set(a), arch::$mul(x, old1)),
                    ),
                    arch::$mul(arch::$set(cn), old2),
                );
                // SAFETY: q1 contains exactly a full vector.
                unsafe { arch::$store(q1.as_mut_ptr(), next) };
                // SAFETY: q2 contains exactly a full vector.
                unsafe { arch::$store(q2.as_mut_ptr(), old1) };
                offset += $n;
            }
            kernel::legendre_step(
                c,
                a,
                cn,
                xs.get(offset..).unwrap_or(&[]),
                b1.get_mut(offset..).unwrap_or(&mut []),
                b2.get_mut(offset..).unwrap_or(&mut []),
            );
        }
    };
}
kernels!(f64, u64, 2, recurrence_step_f64, chebyshev_step_f64, legendre_step_f64,
    vld1q_f64, vst1q_f64, vdupq_n_f64, vmulq_f64, vaddq_f64, vsubq_f64,
    vabsq_f64, vcltq_f64, vbslq_f64, vld1q_u64, vst1q_u64, vandq_u64;);
kernels!(f32, u32, 4, recurrence_step_f32, chebyshev_step_f32, legendre_step_f32,
    vld1q_f32, vst1q_f32, vdupq_n_f32, vmulq_f32, vaddq_f32, vsubq_f32,
    vabsq_f32, vcltq_f32, vbslq_f32, vld1q_u32, vst1q_u32, vandq_u32;);
#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    macro_rules! special {
        ($t:ty, $state:expr) => {{
            let one: $t = 1.0;
            let special = [
                -0.0,
                <$t>::from_bits(1),
                -<$t>::from_bits(1),
                <$t>::MAX,
                -<$t>::MAX,
                <$t>::from_bits(one.to_bits() - 1),
                <$t>::from_bits(one.to_bits() + 1),
                -<$t>::from_bits(one.to_bits() - 1),
                -<$t>::from_bits(one.to_bits() + 1),
                <$t>::INFINITY,
                <$t>::NEG_INFINITY,
                <$t>::NAN,
            ];
            special[$state]
        }};
    }
    macro_rules! comparison {
        ($name:ident, $t:ty, $bits:ty, $mask:expr, $r:ident, $ch:ident, $le:ident;) => {
            #[test]
            fn $name() {
                let mut seed = 0x8d26_ef45_138b_973a_u64;
                let mut random = || {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    let bytes = seed.to_ne_bytes();
                    <$t>::from_bits(
                        <$bits>::from_ne_bytes(
                            bytes[..core::mem::size_of::<$bits>()].try_into().unwrap(),
                        ) & $mask,
                    )
                };
                for state in 0..100_108 {
                    let len = state % 9 + 1;
                    {
                        let mut xs = [0.0; 9];
                        let mut p0 = [0.0; 9];
                        let mut p1 = [0.0; 9];
                        for ((x, q0), q1) in xs.iter_mut().zip(&mut p0).zip(&mut p1) {
                            *x = random();
                            *q0 = random();
                            *q1 = random();
                        }
                        if state < 108 {
                            xs.fill(special!($t, state / 9));
                        }
                        let (a, b, c) = (random(), random(), random());
                        for kind in 0..3 {
                            let (mut q0, mut q1) = (p0, p1);
                            let (mut v0, mut v1) = (p0, p1);
                            let mut done = u64::try_from(state % 257).unwrap() << (state % 8);
                            let mut vd = done;
                            match kind {
                                0 => {
                                    kernel::recurrence_step(
                                        a,
                                        b,
                                        c,
                                        &xs[..len],
                                        &mut q0,
                                        &mut q1,
                                        &mut done,
                                    );
                                    // SAFETY: NEON is enabled for this module; arrays hold all lanes.
                                    unsafe { $r(a, b, c, &xs[..len], &mut v0, &mut v1, &mut vd) };
                                }
                                1 => {
                                    kernel::chebyshev_step(c, &xs[..len], &mut q0, &mut q1);
                                    // SAFETY: NEON is enabled for this module; arrays hold all lanes.
                                    unsafe { $ch(c, &xs[..len], &mut v0, &mut v1) };
                                }
                                _ => {
                                    kernel::legendre_step(c, a, b, &xs[..len], &mut q0, &mut q1);
                                    // SAFETY: NEON is enabled for this module; arrays hold all lanes.
                                    unsafe { $le(c, a, b, &xs[..len], &mut v0, &mut v1) };
                                }
                            }
                            assert_eq!(done, vd);
                            for (x, y) in q0.iter().chain(&q1).zip(v0.iter().chain(&v1)) {
                                assert_eq!(
                                    x.to_bits(),
                                    y.to_bits(),
                                    "length={len}, state={state}, kind={kind}"
                                );
                            }
                        }
                    }
                }
            }
        };
    }
    comparison!(random_f64, f64, u64, 0xffef_ffff_ffff_ffff, recurrence_step_f64, chebyshev_step_f64, legendre_step_f64;);
    comparison!(random_f32, f32, u32, 0xff7f_ffff, recurrence_step_f32, chebyshev_step_f32, legendre_step_f32;);
}
