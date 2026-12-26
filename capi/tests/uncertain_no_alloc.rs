//! The C uncertainty calls make no heap request, good or failed.
//! A counting global allocator counts the allocations made by the calling thread.
use core::alloc::{GlobalAlloc, Layout};
use core::cell::Cell;
use ricemath_orthopoly_capi::RM_ORTHOPOLY_NULL_POINTER;
use ricemath_orthopoly_capi::RmOrthopolyError;
use ricemath_orthopoly_capi::uncertain::{
    RM_ORTHOPOLY_BAD_CORRELATION, RM_ORTHOPOLY_BAD_STD_DEV, rm_orthopoly_legendre_p_propagate,
};
use std::alloc::System;

struct Counting;

thread_local! {
    static HEAP_REQUESTS: Cell<usize> = const { Cell::new(0) };
}

fn bump() {
    // try_with: the slot may be gone during thread teardown; then nothing is counted.
    let _ = HEAP_REQUESTS.try_with(|c| c.set(c.get() + 1));
}

// SAFETY: forwards every request unchanged to the system allocator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        bump();
        // SAFETY: same layout as the caller's request.
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        bump();
        // SAFETY: same layout as the caller's request.
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        bump();
        // SAFETY: ptr and layout come from the caller, as GlobalAlloc requires.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: ptr and layout come from the caller, as GlobalAlloc requires.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn heap_requests() -> usize {
    HEAP_REQUESTS.with(Cell::get)
}

fn blank_detail() -> RmOrthopolyError {
    RmOrthopolyError {
        value: 0,
        limit: 0,
        status: 0,
        name: [0; 20],
        reason: [0; 64],
    }
}

/// Runs one single-output call and returns (status, heap requests made by the call).
fn call(value: &[f64], std_dev: &[f64], corr: Option<&[f64]>, null_out: bool) -> (i32, usize) {
    let mut out_value = [0.0f64; 1];
    let mut out_std_dev = [0.0f64; 1];
    let mut out_note = [0u32; 1];
    let mut detail = blank_detail();
    let corr_ptr = corr.map_or(core::ptr::null(), <[f64]>::as_ptr);
    let out_v = if null_out {
        core::ptr::null_mut()
    } else {
        out_value.as_mut_ptr()
    };
    let before = heap_requests();
    // SAFETY: inputs hold the documented item counts (one x, one std dev, a 1 x 1 corr); outputs hold one item.
    let status = unsafe {
        rm_orthopoly_legendre_p_propagate(
            2,
            value.as_ptr(),
            std_dev.as_ptr(),
            corr_ptr,
            out_v,
            out_std_dev.as_mut_ptr(),
            out_note.as_mut_ptr(),
            core::ptr::null_mut(),
            &raw mut detail,
        )
    };
    (status, heap_requests() - before)
}

#[test]
fn good_call_makes_no_heap_request() {
    let (status, allocs) = call(&[0.5], &[0.1], None, false);
    assert_eq!(status, 0);
    assert_eq!(allocs, 0);
}

#[test]
fn bad_std_dev_call_makes_no_heap_request_and_keeps_text() {
    let (status, allocs) = call(&[0.5], &[-1.0], None, false);
    assert_eq!(status, RM_ORTHOPOLY_BAD_STD_DEV);
    assert_eq!(allocs, 0);
}

#[test]
fn bad_correlation_call_makes_no_heap_request() {
    // A 1 x 1 correlation matrix whose diagonal is not 1.
    let (status, allocs) = call(&[0.5], &[0.1], Some(&[0.5]), false);
    assert_eq!(status, RM_ORTHOPOLY_BAD_CORRELATION);
    assert_eq!(allocs, 0);
}

#[test]
fn null_pointer_call_makes_no_heap_request() {
    let (status, allocs) = call(&[0.5], &[0.1], None, true);
    assert_eq!(status, RM_ORTHOPOLY_NULL_POINTER);
    assert_eq!(allocs, 0);
}

#[test]
fn bad_std_dev_reason_text_is_unchanged() {
    let mut detail = blank_detail();
    let value = [0.5f64];
    let std_dev = [-1.0f64];
    let mut out_value = [0.0f64; 1];
    let mut out_std_dev = [0.0f64; 1];
    let mut out_note = [0u32; 1];
    // SAFETY: as in `call`.
    let status = unsafe {
        rm_orthopoly_legendre_p_propagate(
            2,
            value.as_ptr(),
            std_dev.as_ptr(),
            core::ptr::null(),
            out_value.as_mut_ptr(),
            out_std_dev.as_mut_ptr(),
            out_note.as_mut_ptr(),
            core::ptr::null_mut(),
            &raw mut detail,
        )
    };
    assert_eq!(status, RM_ORTHOPOLY_BAD_STD_DEV);
    let reason: Vec<u8> = detail
        .reason
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| u8::try_from(c).unwrap())
        .collect();
    assert_eq!(
        String::from_utf8(reason).unwrap(),
        "x is negative, infinite or NaN"
    );
}
