//! AVX2 lane steps, with separate multiply and add operations.
use crate::batch::kernel;
use core::arch::x86_64::*;
macro_rules! kernels {
    ($t:ty, $n:expr, $r:ident, $ch:ident, $le:ident, $load:ident, $store:ident,
     $set:ident, $mul:ident, $add:ident, $sub:ident, $andnot:ident, $cmp:ident,
     $blend:ident, $movemask:ident, $toint:ident, $cast:ident, $iset:ident, $broadcast:ident, $icmp:ident, [$($bit:expr),+]) => {
        /// Runs one recurrence step.
        /// # Safety
        /// The processor must support AVX2.
        #[target_feature(enable = "avx2")]
        pub(super) unsafe fn $r(a: $t, b: $t, c: $t, xs: &[$t], p0: &mut [$t], p1: &mut [$t], done: &mut u64) {
            assert!(xs.len() <= 64 && p0.len() >= xs.len() && p1.len() >= xs.len());
            let (va, vb, vc) = ($set(a), $set(b), $set(c));
            let mut offset = 0;
            for ((x, q0), q1) in xs.chunks_exact($n).zip(p0.chunks_exact_mut($n)).zip(p1.chunks_exact_mut($n)) {
                // SAFETY: x contains exactly a full vector.
                let x = unsafe { $load(x.as_ptr()) };
                // SAFETY: q0 contains exactly a full vector.
                let old0 = unsafe { $load(q0.as_ptr()) };
                // SAFETY: q1 contains exactly a full vector.
                let old1 = unsafe { $load(q1.as_ptr()) };
                let p2 = $sub($mul($add($mul(va, x), vb), old1), $mul(vc, old0));
                let finite = $cmp::<_CMP_LT_OQ>($andnot($set(-0.0), p2), $set(<$t>::INFINITY));
                let bits = i32::try_from((*done >> offset) & ((1 << $n) - 1)).unwrap_or(0);
                let active = $cast($icmp(_mm256_and_si256($iset($($bit),+), $broadcast(bits.into())), _mm256_setzero_si256()));
                let update = $cast(_mm256_and_si256($toint(finite), $toint(active)));
                *done |= (u64::try_from($movemask(finite) ^ ((1 << $n) - 1)).unwrap_or(0)) << offset;
                // SAFETY: q0 contains exactly a full vector.
                unsafe { $store(q0.as_mut_ptr(), $blend(old0, old1, update)) };
                // SAFETY: q1 contains exactly a full vector.
                unsafe { $store(q1.as_mut_ptr(), $blend(old1, p2, update)) };
                offset += $n;
            }
            let mut tail_done = if offset == 64 { 0 } else { *done >> offset };
            kernel::recurrence_step(a, b, c, xs.get(offset..).unwrap_or(&[]), p0.get_mut(offset..).unwrap_or(&mut []), p1.get_mut(offset..).unwrap_or(&mut []), &mut tail_done);
            if offset < 64 { *done |= tail_done << offset; }
        }
        /// Runs one Chebyshev Clenshaw step.
        /// # Safety
        /// The processor must support AVX2.
        #[target_feature(enable = "avx2")]
        pub(super) unsafe fn $ch(c: $t, xs: &[$t], b1: &mut [$t], b2: &mut [$t]) {
            assert!(b1.len() >= xs.len() && b2.len() >= xs.len());
            let mut offset = 0;
            for ((x, q1), q2) in xs.chunks_exact($n).zip(b1.chunks_exact_mut($n)).zip(b2.chunks_exact_mut($n)) {
                // SAFETY: x contains exactly a full vector.
                let x = unsafe { $load(x.as_ptr()) };
                // SAFETY: q1 contains exactly a full vector.
                let old1 = unsafe { $load(q1.as_ptr()) };
                // SAFETY: q2 contains exactly a full vector.
                let old2 = unsafe { $load(q2.as_ptr()) };
                let next = $sub($add($set(c), $mul($set(2.0), $mul(x, old1))), old2);
                // SAFETY: q1 contains exactly a full vector.
                unsafe { $store(q1.as_mut_ptr(), next) };
                // SAFETY: q2 contains exactly a full vector.
                unsafe { $store(q2.as_mut_ptr(), old1) };
                offset += $n;
            }
            kernel::chebyshev_step(c, xs.get(offset..).unwrap_or(&[]), b1.get_mut(offset..).unwrap_or(&mut []), b2.get_mut(offset..).unwrap_or(&mut []));
        }
        /// Runs one Legendre Clenshaw step.
        /// # Safety
        /// The processor must support AVX2.
        #[target_feature(enable = "avx2")]
        pub(super) unsafe fn $le(c: $t, a: $t, cn: $t, xs: &[$t], b1: &mut [$t], b2: &mut [$t]) {
            assert!(b1.len() >= xs.len() && b2.len() >= xs.len());
            let mut offset = 0;
            for ((x, q1), q2) in xs.chunks_exact($n).zip(b1.chunks_exact_mut($n)).zip(b2.chunks_exact_mut($n)) {
                // SAFETY: x contains exactly a full vector.
                let x = unsafe { $load(x.as_ptr()) };
                // SAFETY: q1 contains exactly a full vector.
                let old1 = unsafe { $load(q1.as_ptr()) };
                // SAFETY: q2 contains exactly a full vector.
                let old2 = unsafe { $load(q2.as_ptr()) };
                let next = $sub($add($set(c), $mul($set(a), $mul(x, old1))), $mul($set(cn), old2));
                // SAFETY: q1 contains exactly a full vector.
                unsafe { $store(q1.as_mut_ptr(), next) };
                // SAFETY: q2 contains exactly a full vector.
                unsafe { $store(q2.as_mut_ptr(), old1) };
                offset += $n;
            }
            kernel::legendre_step(c, a, cn, xs.get(offset..).unwrap_or(&[]), b1.get_mut(offset..).unwrap_or(&mut []), b2.get_mut(offset..).unwrap_or(&mut []));
        }
    };
}
kernels!(
    f64,
    4,
    recurrence_step_f64,
    chebyshev_step_f64,
    legendre_step_f64,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_mul_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_andnot_pd,
    _mm256_cmp_pd,
    _mm256_blendv_pd,
    _mm256_movemask_pd,
    _mm256_castpd_si256,
    _mm256_castsi256_pd,
    _mm256_set_epi64x,
    _mm256_set1_epi64x,
    _mm256_cmpeq_epi64,
    [8, 4, 2, 1]
);
kernels!(
    f32,
    8,
    recurrence_step_f32,
    chebyshev_step_f32,
    legendre_step_f32,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_mul_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_andnot_ps,
    _mm256_cmp_ps,
    _mm256_blendv_ps,
    _mm256_movemask_ps,
    _mm256_castps_si256,
    _mm256_castsi256_ps,
    _mm256_set_epi32,
    _mm256_set1_epi32,
    _mm256_cmpeq_epi32,
    [128, 64, 32, 16, 8, 4, 2, 1]
);
#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    macro_rules! comparison {
        ($name:ident, $t:ty, $bits:ty, $mask:expr, $r:ident, $ch:ident, $le:ident) => {
            #[test]
            fn $name() {
                if !std::is_x86_feature_detected!("avx2") {
                    println!("SKIPPED: no avx2");
                    return;
                }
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
                for len in 1..=17 {
                    for state in 0..100_000 {
                        let mut xs = [0.0; 17];
                        let mut p0 = [0.0; 17];
                        let mut p1 = [0.0; 17];
                        for ((x, q0), q1) in xs.iter_mut().zip(&mut p0).zip(&mut p1) {
                            *x = random();
                            *q0 = random();
                            *q1 = random();
                        }
                        if state < 12 {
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
                            xs.fill(special[state]);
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
                                    // SAFETY: AVX2 was detected above; arrays hold all lanes.
                                    unsafe { $r(a, b, c, &xs[..len], &mut v0, &mut v1, &mut vd) };
                                }
                                1 => {
                                    kernel::chebyshev_step(c, &xs[..len], &mut q0, &mut q1);
                                    // SAFETY: AVX2 was detected above; arrays hold all lanes.
                                    unsafe { $ch(c, &xs[..len], &mut v0, &mut v1) };
                                }
                                _ => {
                                    kernel::legendre_step(c, a, b, &xs[..len], &mut q0, &mut q1);
                                    // SAFETY: AVX2 was detected above; arrays hold all lanes.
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
    comparison!(
        random_f64,
        f64,
        u64,
        0xffef_ffff_ffff_ffff,
        recurrence_step_f64,
        chebyshev_step_f64,
        legendre_step_f64
    );
    comparison!(
        random_f32,
        f32,
        u32,
        0xff7f_ffff,
        recurrence_step_f32,
        chebyshev_step_f32,
        legendre_step_f32
    );
}
