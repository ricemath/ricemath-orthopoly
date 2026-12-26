# Methods of src/batch.rs

What the code does, for each public function that is not a same-as form. Checked by `tools/bibliography.py --check`.

## eval_batch

**Calculates:** the value `p_n(x_i)` of one family at each point of `xs`, written to `out`.

**Equation:** the same recurrence as the scalar function of the family, `p_{k+1} = (a_k x + b_k) p_k - c_k p_{k-1}`, with the coefficients from `coef_of(family, k)`.

**Steps:**
1. Check `xs.len() == out.len()` (`BatchError::LengthMismatch`), then `n <= MAX_ORDER` and `Family::check`, then each `x` is finite (`BatchError::Input` with the lane index).
2. Split the points in chunks of `BATCH_CHUNK` (64).
3. For each chunk, run the `n` recurrence steps on all lanes together (`Float::recurrence_step`, scalar or the optional SIMD kernel). A lane whose term overflows is marked in a bit mask.
4. Write the value of each lane; for a marked lane, call `recur::value` instead, which gives the signed infinity of the scalar function.

**Range and errors:** as the scalar function of the family; the error is wrapped in `BatchError::Input` (lane `None` for a shared argument).

**Source:** the recurrence of DLMF eq. 18.9.1 and Table 18.9.1 (read 2026-11-29).

## batch_kernel

**Calculates:** the name of the lane kernel that the batch functions use.

**Rule:** with the feature `simd` the name comes from `crate::simd::kernel_name()`; without it the text is `"scalar"`.

**Steps:** a compile-time choice with `cfg`; no calculation.

**Errors:** none.

**Source:** a definition (a helper that reports the build).
