# Copyright 2026 Kevin J. Rice
# The R page (r/README.md) is run as a test: its r blocks run in order in one new environment.
# Shell blocks (installation commands) are not read. An r block with only comment lines is skipped.
# A missing page fails the test.

readme_path <- function() {
  root <- Sys.getenv("RICEMATH_R_ROOT", unset = "")
  candidates <- c(if (nzchar(root)) file.path(root, "r", "README.md"),
                  test_path("..", "..", "README.md"))
  hit <- candidates[file.exists(candidates)]
  if (length(hit) == 0L) fail("r/README.md is not there: the R page is missing")
  hit[[1L]]
}

readme_r_blocks <- function(lines) {
  starts <- grep("^```r\\s*$", lines)
  blocks <- list()
  for (s in starts) {
    end <- which(grepl("^```\\s*$", lines) & seq_along(lines) > s)[1L]
    if (is.na(end)) fail("a code block of r/README.md is not closed")
    body <- lines[(s + 1L):(end - 1L)]
    code <- body[!grepl("^\\s*(#.*)?$", body)]
    if (length(code) > 0L) blocks[[length(blocks) + 1L]] <- body
  }
  blocks
}

test_that("the examples of the R page run in order in one new environment", {
  blocks <- readme_r_blocks(readLines(readme_path(), warn = FALSE))
  expect_gt(length(blocks), 0L)
  env <- new.env(parent = globalenv())
  for (i in seq_along(blocks)) {
    code <- paste(blocks[[i]], collapse = "\n")
    expect_error(
      suppressWarnings(eval(parse(text = code), envir = env)),
      NA,
      info = paste("example", i, "of r/README.md stops")
    )
  }
})
