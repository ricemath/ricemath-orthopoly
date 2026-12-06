//! Concurrent calls through the public C boundary must reproduce every output bit.
use ricemath_orthopoly_capi::*;
use std::{sync::Barrier, thread, time::Instant};

#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    bits: [u64; 480],
    statuses: [i32; 6],
    details: [RmOrthopolyError; 6],
}

#[cfg(test)]
fn compute() -> Snapshot {
    let mut values = [0.0; 64];
    let (mut ln, mut lw) = ([0.0; 24], [0.0; 24]);
    let (mut jn, mut jw, mut jwork) = ([0.0; 24], [0.0; 24], [0.0; 24]);
    let (mut hn, mut hw, mut hwork) = ([0.0; 24], [0.0; 24], [0.0; 24]);
    let (mut ra, mut rb) = ([0.0; 64], [0.0; 64]);
    let (mut da, mut db, mut dwork) = ([0.0; 24], [0.0; 24], [0.0; 48]);
    let mut details = [RmOrthopolyError {
        value: 0,
        limit: 0,
        status: -1,
        name: [0; 20],
        reason: [0; 64],
    }; 6];
    let statuses = [
        // SAFETY: all pointers refer to distinct live arrays and exclusive detail storage.
        unsafe {
            rm_orthopoly_jacobi_p_all(
                0.5,
                -0.25,
                0.3,
                values.as_mut_ptr(),
                64,
                &raw mut details[0],
            )
        },
        // SAFETY: all pointers refer to distinct live arrays and exclusive detail storage.
        unsafe {
            rm_orthopoly_gauss_legendre(ln.as_mut_ptr(), lw.as_mut_ptr(), 24, &raw mut details[1])
        },
        // SAFETY: all pointers refer to distinct live arrays and exclusive detail storage.
        unsafe {
            rm_orthopoly_gauss_jacobi(
                0.5,
                -0.25,
                jn.as_mut_ptr(),
                jw.as_mut_ptr(),
                jwork.as_mut_ptr(),
                24,
                &raw mut details[2],
            )
        },
        // SAFETY: all pointers refer to distinct live arrays and exclusive detail storage.
        unsafe {
            rm_orthopoly_gauss_hermite(
                hn.as_mut_ptr(),
                hw.as_mut_ptr(),
                hwork.as_mut_ptr(),
                24,
                &raw mut details[3],
            )
        },
        // SAFETY: all pointers refer to distinct live arrays and exclusive detail storage.
        unsafe {
            rm_orthopoly_recurrence_table(
                RM_ORTHOPOLY_FAMILY_JACOBI,
                0.5,
                -0.25,
                ra.as_mut_ptr(),
                rb.as_mut_ptr(),
                64,
                &raw mut details[4],
            )
        },
        // SAFETY: all pointers refer to distinct live arrays and exclusive detail storage.
        unsafe {
            rm_orthopoly_stieltjes(
                ln.as_ptr(),
                lw.as_ptr(),
                24,
                da.as_mut_ptr(),
                db.as_mut_ptr(),
                24,
                dwork.as_mut_ptr(),
                &raw mut details[5],
            )
        },
    ];
    assert_eq!(statuses, [0; 6]);
    let bits = snapshot_bits([
        &values, &ln, &lw, &jn, &jw, &jwork, &hn, &hw, &hwork, &ra, &rb, &da, &db, &dwork,
    ]);
    Snapshot {
        bits,
        statuses,
        details,
    }
}

#[cfg(test)]
fn snapshot_bits(arrays: [&[f64]; 14]) -> [u64; 480] {
    let mut bits = [0; 480];
    let mut offset = 0;
    for array in arrays {
        for value in array {
            let slot = bits
                .get_mut(offset)
                .expect("snapshot has space for each output");
            *slot = value.to_bits();
            offset += 1;
        }
    }
    assert_eq!(offset, bits.len());
    bits
}

#[test]
fn concurrent_c_calls_match_one_thread_bit_for_bit() {
    let start = Instant::now();
    let reference = thread::scope(|scope| scope.spawn(compute).join().unwrap());
    let barrier = Barrier::new(4);
    thread::scope(|scope| {
        for _ in 0..4 {
            let (reference, barrier) = (&reference, &barrier);
            scope.spawn(move || {
                barrier.wait();
                for _ in 0..20 {
                    let actual = compute();
                    assert_eq!(actual.statuses, reference.statuses);
                    assert_eq!(actual.details, reference.details);
                    for (index, (actual, expected)) in
                        actual.bits.iter().zip(&reference.bits).enumerate()
                    {
                        assert_eq!(actual, expected, "output bit pattern at index {index}");
                    }
                }
            });
        }
    });
    println!("thread test seconds: {:.6}", start.elapsed().as_secs_f64());
}
