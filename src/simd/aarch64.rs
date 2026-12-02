//! NEON lane steps, with separate multiply and add operations.
use crate::batch::kernel;
use core::arch::aarch64 as arch;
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
                for state in 0..100_000 {
                    for len in 1..=9 {
                        let mut xs = [0.0; 9];
                        let mut p0 = [0.0; 9];
                        let mut p1 = [0.0; 9];
                        for ((x, q0), q1) in xs.iter_mut().zip(&mut p0).zip(&mut p1) {
                            *x = random();
                            *q0 = random();
                            *q1 = random();
                        }
                        if state < 12 {
                            xs.fill(special!($t, state));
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
