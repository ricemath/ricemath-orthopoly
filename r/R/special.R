# Copyright 2026 Kevin J. Rice
# R functions for associated Legendre functions, spherical harmonics and Zernike polynomials over
# the .Call wrapper C_special of src/special.c (C library of capi/). Each call has a double form
# and a single-precision form (precision = "single"); R values stay double.

.sp_ids <- c(
  assoc_legendre_p = 0L,
  assoc_legendre_p_with_dtheta = 1L,
  assoc_legendre_p_all = 2L,
  assoc_legendre_p_orthonormal = 3L,
  assoc_legendre_p_orthonormal_with_dtheta = 4L,
  assoc_legendre_p_orthonormal_all = 5L,
  assoc_legendre_p_schmidt = 6L,
  assoc_legendre_p_schmidt_with_dtheta = 7L,
  assoc_legendre_p_schmidt_all = 8L,
  complex_spherical_harmonic = 9L,
  real_spherical_harmonic = 10L,
  zernike_radial = 11L,
  zernike_radial_with_derivative = 12L,
  zernike = 13L,
  zernike_with_gradient = 14L,
  zernike_wavefront = 15L,
  zernike_wavefront_with_gradient = 16L,
  zernike_rms = 17L,
  zernike_rms_total = 18L,
  zernike_fit = 19L,
  assoc_legendre_p_f32 = 20L,
  assoc_legendre_p_with_dtheta_f32 = 21L,
  assoc_legendre_p_all_f32 = 22L,
  assoc_legendre_p_orthonormal_f32 = 23L,
  assoc_legendre_p_orthonormal_with_dtheta_f32 = 24L,
  assoc_legendre_p_orthonormal_all_f32 = 25L,
  assoc_legendre_p_schmidt_f32 = 26L,
  assoc_legendre_p_schmidt_with_dtheta_f32 = 27L,
  assoc_legendre_p_schmidt_all_f32 = 28L,
  complex_spherical_harmonic_f32 = 29L,
  real_spherical_harmonic_f32 = 30L,
  zernike_radial_f32 = 31L,
  zernike_radial_with_derivative_f32 = 32L,
  zernike_f32 = 33L,
  zernike_with_gradient_f32 = 34L,
  zernike_wavefront_f32 = 35L,
  zernike_wavefront_with_gradient_f32 = 36L,
  zernike_rms_f32 = 37L,
  zernike_rms_total_f32 = 38L,
  zernike_fit_f32 = 39L,
  zernike_osa_to_nm = 40L,
  zernike_noll_to_nm = 41L,
  zernike_nm_to_osa = 42L,
  zernike_nm_to_noll = 43L,
  zernike_fit_work_len = 44L)

.sp_phase <- function(phase) {
  if (identical(phase, "csp")) return(0)
  if (identical(phase, "none")) return(1)
  stop("phase must be \"csp\" (Condon-Shortley, the default) or \"none\"", call. = FALSE)
}
.sp_norm <- function(norm) {
  if (identical(norm, "unit")) return(0)
  if (identical(norm, "orthonormal")) return(1)
  stop("norm must be \"unit\" (the default) or \"orthonormal\"", call. = FALSE)
}
.sp_order <- function(order) {
  if (identical(order, "osa")) return(0)
  if (identical(order, "noll")) return(1)
  stop("order must be \"osa\" (the default) or \"noll\"", call. = FALSE)
}
.sp_name <- function(name, precision) {
  if (identical(precision, "double")) return(name)
  if (identical(precision, "single")) return(paste0(name, "_f32"))
  stop("precision must be \"double\" (the default) or \"single\"", call. = FALSE)
}
.sp_call <- function(name, a, v1 = numeric(0), v2 = numeric(0), v3 = numeric(0), precision = "double") {
  id <- .sp_ids[[.sp_name(name, precision)]]
  .check(.Call(C_special, id, as.numeric(a), as.numeric(v1), as.numeric(v2), as.numeric(v3)),
         call = sys.call(-1L))
}
.sp_norm_name <- function(norm) switch(norm, none = "assoc_legendre_p", orthonormal = "assoc_legendre_p_orthonormal",
                                       schmidt = "assoc_legendre_p_schmidt",
                                       stop("norm must be \"none\", \"orthonormal\" or \"schmidt\"", call. = FALSE))

#' Associated Legendre function P_l^m(x), x = cos(theta); norm is "none", "orthonormal" or "schmidt".
op_assoc_legendre <- function(l, m, x, norm = "none", phase = "csp", precision = "double") {
  .sp_call(.sp_norm_name(norm), c(l, m, x, .sp_phase(phase)), precision = precision)
}

#' Value and derivative with respect to theta, as c(value, dtheta).
op_assoc_legendre_dtheta <- function(l, m, theta, norm = "none", phase = "csp", precision = "double") {
  .sp_call(paste0(.sp_norm_name(norm), "_with_dtheta"), c(l, m, theta, .sp_phase(phase)), precision = precision)
}

#' All values for 0 <= m <= l <= lmax, stored at index l*(l+1)/2 + m + 1 (lmax at most 200).
op_assoc_legendre_all <- function(lmax, x, norm = "none", phase = "csp", precision = "double") {
  .sp_call(paste0(.sp_norm_name(norm), "_all"), c(lmax, x, .sp_phase(phase)), precision = precision)
}

#' Complex spherical harmonic Y_l^m(theta, phi), as c(re, im).
op_complex_spherical_harmonic <- function(l, m, theta, phi, phase = "csp", precision = "double") {
  .sp_call("complex_spherical_harmonic", c(l, m, theta, phi, .sp_phase(phase)), precision = precision)
}

#' Real spherical harmonic of degree l and order m.
op_real_spherical_harmonic <- function(l, m, theta, phi, phase = "csp", precision = "double") {
  .sp_call("real_spherical_harmonic", c(l, m, theta, phi, .sp_phase(phase)), precision = precision)
}

#' Radial Zernike polynomial R_n^m(rho), rho in [0, 1].
op_zernike_radial <- function(n, m, rho, precision = "double") {
  .sp_call("zernike_radial", c(n, m, rho), precision = precision)
}

#' Radial Zernike polynomial and derivative in rho, as c(value, derivative).
op_zernike_radial_derivative <- function(n, m, rho, precision = "double") {
  .sp_call("zernike_radial_with_derivative", c(n, m, rho), precision = precision)
}

#' Zernike polynomial at polar (rho, theta); norm is "unit" or "orthonormal".
op_zernike <- function(n, m, rho, theta, norm = "unit", precision = "double") {
  .sp_call("zernike", c(n, m, rho, theta, .sp_norm(norm)), precision = precision)
}

#' Zernike value and Cartesian gradient, as c(value, dx, dy).
op_zernike_gradient <- function(n, m, x, y, norm = "unit", precision = "double") {
  .sp_call("zernike_with_gradient", c(n, m, x, y, .sp_norm(norm)), precision = precision)
}

#' Wavefront sum of Zernike terms with coefficients coeffs, at polar (rho, theta).
op_zernike_wavefront <- function(coeffs, rho, theta, order = "osa", norm = "unit", precision = "double") {
  .sp_call("zernike_wavefront", c(.sp_order(order), .sp_norm(norm), rho, theta), v1 = coeffs, precision = precision)
}

#' Wavefront value and Cartesian gradient, as c(value, dx, dy).
op_zernike_wavefront_gradient <- function(coeffs, x, y, order = "osa", norm = "unit", precision = "double") {
  .sp_call("zernike_wavefront_with_gradient", c(.sp_order(order), .sp_norm(norm), x, y), v1 = coeffs,
           precision = precision)
}

#' Least-squares fit of ncoeffs Zernike coefficients to values at points (xs, ys) in the unit disc.
op_zernike_fit <- function(xs, ys, values, ncoeffs, order = "osa", norm = "unit", precision = "double") {
  .sp_call("zernike_fit", c(.sp_order(order), .sp_norm(norm), ncoeffs), v1 = xs, v2 = ys, v3 = values,
           precision = precision)
}

#' Wavefront RMS without piston.
op_zernike_rms <- function(coeffs, order = "osa", norm = "orthonormal", precision = "double") {
  .sp_call("zernike_rms", c(.sp_order(order), .sp_norm(norm)), v1 = coeffs, precision = precision)
}

#' Wavefront RMS with piston.
op_zernike_rms_total <- function(coeffs, order = "osa", norm = "orthonormal", precision = "double") {
  .sp_call("zernike_rms_total", c(.sp_order(order), .sp_norm(norm)), v1 = coeffs, precision = precision)
}

#' Index conversions: OSA or Noll index j to c(n, m), and (n, m) to the index.
op_zernike_index_to_nm <- function(j, order = "osa") {
  .sp_call(if (identical(.sp_order(order), 0)) "zernike_osa_to_nm" else "zernike_noll_to_nm", j)
}
op_zernike_nm_to_index <- function(n, m, order = "osa") {
  .sp_call(if (identical(.sp_order(order), 0)) "zernike_nm_to_osa" else "zernike_nm_to_noll", c(n, m))
}

#' Length of the work buffer that the fit needs.
op_zernike_fit_work_len <- function(ncoeffs) .sp_call("zernike_fit_work_len", ncoeffs)
