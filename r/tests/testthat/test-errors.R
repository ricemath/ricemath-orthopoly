# Copyright 2026 Kevin J. Rice
# Given input the C library rejects, when a function is called, then the caller gets an R error
# with the status, and the process keeps running.

test_that("input the C library rejects gives an error condition", {
  e <- tryCatch(op_eval("legendre_p", 3, NaN), error = function(e) e)
  expect_s3_class(e, "ricemath_orthopoly_error")
  expect_equal(e$status, 1L)
  e <- tryCatch(op_eval("legendre_p", 1e12, 0.5), error = function(e) e)
  expect_s3_class(e, "ricemath_orthopoly_error")
  expect_equal(e$status, 2L)
  e <- tryCatch(op_series("chebyshev", numeric(0), 0.5), error = function(e) e)
  expect_equal(e$status, 4L)
  e <- tryCatch(op_gauss("hermite", 0), error = function(e) e)
  expect_equal(e$status, 4L)
})

test_that("input R can reject before the call also gives an error and no crash", {
  expect_error(op_eval("legendre_p", -1, 0.5), class = "ricemath_orthopoly_error")
  expect_error(op_eval("legendre_p", 1.5, 0.5), class = "ricemath_orthopoly_error")
  expect_error(op_eval("jacobi_p", 2, 0.5, params = 1), class = "ricemath_orthopoly_error")
  expect_error(op_eval("nope", 2, 0.5), "unknown function")
  expect_error(op_gauss_from_recurrence(c(0, 0), 1), class = "ricemath_orthopoly_error")
  expect_error(op_family_check("jacobi", -2, 0), class = "ricemath_orthopoly_error")
  expect_equal(op_eval("legendre_p", 2, 0.5), -0.125)
})

test_that("rejected table and discrete input gives an error and the process continues", {
  e <- tryCatch(op_recurrence_table("legendre", 0), error = function(e) e)
  expect_s3_class(e, "ricemath_orthopoly_error")
  expect_equal(e$status, 4L)
  e <- tryCatch(op_stieltjes(numeric(0), numeric(0)), error = function(e) e)
  expect_equal(e$status, 4L)
  e <- tryCatch(op_lanczos(c(0, 1), 1), error = function(e) e)
  expect_equal(e$status, 3L)
  e <- tryCatch(op_stieltjes(0, -1), error = function(e) e)
  expect_equal(e$status, 1L)
  expect_true(nzchar(op_version()))
})

test_that("small utilities work", {
  expect_true(nzchar(op_version()))
  expect_gt(op_max_order(), 100)
  expect_equal(op_status_name(0L), "ok")
  expect_equal(unname(op_eval_derivative("chebyshev_t", 2, 0.5)), c(-0.5, 2))
  expect_equal(op_eval_all("chebyshev_t", 3, 0.5), c(1, 0.5, -0.5))
  g <- op_gauss("legendre", 2)
  expect_equal(g$nodes, c(-1, 1) / sqrt(3))
  expect_equal(g$weights, c(1, 1))
})
