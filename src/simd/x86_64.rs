//! AVX2 lane steps, with separate multiply and add operations.
use core::arch::x86_64::*;
use crate::batch::kernel;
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
            kernel::recurrence_step(a, b, c, &xs[offset..], &mut p0[offset..], &mut p1[offset..], &mut tail_done);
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
            kernel::chebyshev_step(c, &xs[offset..], &mut b1[offset..], &mut b2[offset..]);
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
            kernel::legendre_step(c, a, cn, &xs[offset..], &mut b1[offset..], &mut b2[offset..]);
        }
    };
}
kernels!(f64, 4, recurrence_step_f64, chebyshev_step_f64, legendre_step_f64,
    _mm256_loadu_pd, _mm256_storeu_pd, _mm256_set1_pd, _mm256_mul_pd, _mm256_add_pd,
    _mm256_sub_pd, _mm256_andnot_pd, _mm256_cmp_pd, _mm256_blendv_pd,
    _mm256_movemask_pd, _mm256_castpd_si256, _mm256_castsi256_pd, _mm256_set_epi64x, _mm256_set1_epi64x,
    _mm256_cmpeq_epi64, [8, 4, 2, 1]);
kernels!(f32, 8, recurrence_step_f32, chebyshev_step_f32, legendre_step_f32,
    _mm256_loadu_ps, _mm256_storeu_ps, _mm256_set1_ps, _mm256_mul_ps, _mm256_add_ps,
    _mm256_sub_ps, _mm256_andnot_ps, _mm256_cmp_ps, _mm256_blendv_ps,
    _mm256_movemask_ps, _mm256_castps_si256, _mm256_castsi256_ps, _mm256_set_epi32, _mm256_set1_epi32,
    _mm256_cmpeq_epi32, [128, 64, 32, 16, 8, 4, 2, 1]);
