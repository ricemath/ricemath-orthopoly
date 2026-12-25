# Copyright 2026 Kevin J. Rice
# Given the reference files of tests/fixtures, when the special functions are called, then they match
# within the tolerance of the Rust test; an invalid input gives an R error.

fixture_rows <- function(name) {
  path <- file.path(Sys.getenv("RICEMATH_R_ROOT"), "tests", "fixtures", name)
  lines <- readLines(path)
  lines <- lines[nzchar(lines) & substr(lines, 1L, 1L) != "#"][-1L]
  strsplit(lines, "\t", fixed = TRUE)
}
near <- function(got, want, rel, abs_tol) want == "NA" || abs(got - as.numeric(want)) <= rel * abs(as.numeric(want)) + abs_tol

test_that("associated Legendre values match the reference file", {
  bad <- 0L
  for (r in fixture_rows("assoc_legendre.tsv")) {
    l <- as.numeric(r[2L]); m <- as.numeric(r[3L])
    a <- if (r[4L] == "pi") pi else as.numeric(r[4L])
    slack <- if (l >= 200 && (r[1L] == "dth" || abs(a) > 0.99)) 50 else 1
    got <- if (r[1L] == "dth") op_assoc_legendre_p_with_dtheta(l, m, a, 0)[2L] else op_assoc_legendre_p(l, m, a, 0)
    if (!near(got, r[5L], 2e-11 * slack, 1e-14 * slack)) bad <- bad + 1L
  }
  expect_equal(bad, 0L)
})

test_that("Zernike values match the reference file", {
  bad <- 0L
  for (r in fixture_rows("zernike.tsv")) {
    n <- as.numeric(r[2L]); m <- as.numeric(r[3L])
    if (r[1L] == "rad") {
      v <- op_zernike_radial_with_derivative(n, m, as.numeric(r[4L]))
      if (!near(v[1L], r[5L], 1e-10, 1e-12) || !near(v[2L], r[6L], 1e-10, 1e-12)) bad <- bad + 1L
    } else if (r[1L] == "xy") {
      v <- op_zernike_with_gradient(n, m, as.numeric(r[4L]), as.numeric(r[5L]), 0)
      for (k in 1:3) if (!near(v[k], r[5L + k], 1e-10, 1e-12)) bad <- bad + 1L
    }
  }
  expect_equal(bad, 0L)
})

test_that("indices, tables and the fit work", {
  nm <- op_zernike_osa_to_nm(4)
  expect_equal(op_zernike_nm_to_osa(nm[1L], nm[2L]), 4)
  expect_equal(length(op_assoc_legendre_p_all(3, 0.5, 0)), 10L)
  expect_equal(op_zernike_fit_work_len(4), 25)
})

test_that("invalid input gives an error", {
  expect_error(op_assoc_legendre_p(2, 3, 0.5, 1), class = "ricemath_orthopoly_error")
  expect_error(op_zernike_radial(3, 0, 0.5), class = "ricemath_orthopoly_error")
})
