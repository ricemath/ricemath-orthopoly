# Copyright 2026 Kevin J. Rice
# Given the reference files of tests/fixtures (read in place), when the associated Legendre and
# Zernike functions are called from R, then results agree with the tolerance of the Rust tests;
# and input the C library rejects gives an R error.

root <- Sys.getenv("RICEMATH_R_ROOT")
skip_if(!nzchar(root), "no repository root")

rows <- function(name) {
  lines <- readLines(file.path(root, "tests", "fixtures", name))
  lines <- lines[nzchar(lines) & substr(lines, 1, 1) != "#"][-1L]
  strsplit(lines, "\t", fixed = TRUE)
}
near <- function(got, want, rel, abs_tol) {
  want == "NA" || abs(got - as.numeric(want)) <= rel * abs(as.numeric(want)) + abs_tol
}

test_that("associated Legendre values and theta derivatives match the reference file", {
  norms <- c("none", "orthonormal", "schmidt")
  bad <- 0L
  for (r in rows("assoc_legendre.tsv")) {
    l <- as.numeric(r[2]); m <- as.numeric(r[3])
    a <- if (r[4] == "pi") pi else as.numeric(r[4])
    slack <- if (l >= 200 && (r[1] == "dth" || abs(a) > 0.99)) 50 else 1
    for (i in 1:3) {
      got <- if (r[1] == "dth") op_assoc_legendre_dtheta(l, m, a, norms[i])[2L] else op_assoc_legendre(l, m, a, norms[i])
      if (!near(got, r[4 + i], 2e-11 * slack, 1e-14 * slack)) bad <- bad + 1L
    }
  }
  expect_equal(bad, 0L)
})

test_that("Zernike radial values and gradients match the reference file", {
  bad <- 0L
  for (r in rows("zernike.tsv")) {
    n <- as.numeric(r[2]); m <- as.numeric(r[3])
    if (r[1] == "rad") {
      got <- op_zernike_radial_derivative(n, m, as.numeric(r[4]))
      if (!near(got[1L], r[5], 1e-10, 1e-12) || !near(got[2L], r[6], 1e-10, 1e-12)) bad <- bad + 1L
    } else if (r[1] == "xy") {
      for (k in 0:1) {
        got <- op_zernike_gradient(n, m, as.numeric(r[4]), as.numeric(r[5]), c("unit", "orthonormal")[k + 1L])
        for (j in 1:3) if (!near(got[j], r[6 + 3 * k + j], 1e-10, 1e-12)) bad <- bad + 1L
      }
    }
  }
  expect_equal(bad, 0L)
})

test_that("single precision, spherical harmonics, indices and fit work", {
  expect_equal(op_assoc_legendre(2, 1, 0.5, precision = "single"), op_assoc_legendre(2, 1, 0.5), tolerance = 1e-6)
  expect_length(op_assoc_legendre_all(3, 0.3), 10L)
  expect_equal(op_complex_spherical_harmonic(0, 0, 0.3, 0.2)[1L], 1 / sqrt(4 * pi), tolerance = 1e-12)
  expect_equal(op_real_spherical_harmonic(0, 0, 0.3, 0.2), 1 / sqrt(4 * pi), tolerance = 1e-12)
  for (j in 0:14) {
    nm <- op_zernike_index_to_nm(j)
    expect_equal(op_zernike_nm_to_index(nm[1L], nm[2L]), j)
  }
  expect_equal(op_zernike_fit_work_len(4), 25)
  xs <- (0:9) / 10 - 0.45
  ys <- 0.3 * sin(2.3 * (0:9))
  cf <- c(0.1, 0.2, -0.3, 0.05)
  vals <- vapply(seq_along(xs), function(i) op_zernike_wavefront(cf, sqrt(xs[i]^2 + ys[i]^2), atan2(ys[i], xs[i])), 0)
  expect_equal(op_zernike_fit(xs, ys, vals, 4), cf, tolerance = 1e-8)
  expect_equal(op_zernike_rms_total(c(3, 4), norm = "orthonormal"), 5, tolerance = 1e-12)
  expect_equal(op_zernike_rms(c(3, 4, 0), norm = "orthonormal"), 4, tolerance = 1e-12)
})

test_that("rejected input gives an error condition and the process continues", {
  e <- tryCatch(op_assoc_legendre(2, 3, 0.5), error = function(e) e)
  expect_s3_class(e, "ricemath_orthopoly_error")
  expect_equal(e$status, 1L)
  expect_error(op_zernike_radial(3, 0, 0.5), class = "ricemath_orthopoly_error")
  expect_error(op_zernike_radial(3, 1.5, 0.5), class = "ricemath_orthopoly_error")
  expect_error(op_zernike(2, 0, 0.5, 0, norm = "bad"), "norm must be")
})
