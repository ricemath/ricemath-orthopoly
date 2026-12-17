# Copyright 2026 Kevin J. Rice
# Given each function of the header, when called from R, then its result agrees with the
# fixture results (transcript of the Rust core made by the gate: RICEMATH_ORTHOPOLY_TRANSCRIPT).

hex_to_num <- function(h) {
  if (h == "nan") return(NaN)
  bytes <- as.raw(strtoi(substring(h, seq(1, 15, 2), seq(2, 16, 2)), 16L))
  readBin(rev(bytes), "double", endian = "little")
}
num_to_hex <- function(v) {
  if (is.nan(v)) return("nan")
  paste(rev(as.character(writeBin(v, raw(), endian = "little"))), collapse = "")
}
vec_to_hex <- function(v) paste(vapply(v, num_to_hex, ""), collapse = ",")

transcript <- Sys.getenv("RICEMATH_ORTHOPOLY_TRANSCRIPT")
skip_if(!nzchar(transcript) || !file.exists(transcript), "no transcript")
lines <- strsplit(readLines(transcript), "\t", fixed = TRUE)
lines <- Filter(function(f) f[1] == "CALL" && f[2] == "f64", lines)

fam_funcs <- c("legendre_p", "chebyshev_t", "chebyshev_u", "hermite_h", "hermite_he",
               "laguerre_l", "gen_laguerre_l", "gegenbauer_c", "jacobi_p")
rule_names <- c("legendre", "chebyshev_t", "chebyshev_u", "lobatto_legendre", "radau_legendre",
                "hermite", "hermite_e", "laguerre", "gen_laguerre", "gegenbauer", "jacobi")

# Families with no stored parameter still need two finite numbers for the C call.
ab2 <- function(ab) {
  if (length(ab) < 1L) ab <- 0
  if (length(ab) < 2L) ab <- c(ab, 0)
  ab[1:2]
}
pair_hex <- function(x, y) paste0("a", vec_to_hex(x), " a", vec_to_hex(y))

# A token: i<int>, x<hex>, a<hex,...> or F<family>[:<hex>...].
tok <- function(t) {
  tag <- substr(t, 1, 1)
  body <- substring(t, 2)
  switch(tag,
    i = as.numeric(body),
    x = hex_to_num(body),
    a = if (nzchar(body)) vapply(strsplit(body, ",", fixed = TRUE)[[1]], hex_to_num, 0, USE.NAMES = FALSE) else numeric(0),
    F = {
      parts <- strsplit(body, ":", fixed = TRUE)[[1]]
      list(family = parts[1], ab = vapply(parts[-1], hex_to_num, 0, USE.NAMES = FALSE))
    })
}

# Run one transcript call through the package; return the output text, or NULL on an error.
run_call <- function(routine, args) {
  a <- lapply(strsplit(args, " ", fixed = TRUE)[[1]], tok)
  base <- sub("(_with_derivative|_all)$", "", routine)
  if (base %in% fam_funcs) {
    np <- c(0, 0, 0, 0, 0, 0, 1, 1, 2)[match(base, fam_funcs)]
    params <- unlist(a[seq_len(np) + 1 * !grepl("_all$", routine)])
    if (grepl("_all$", routine)) {
      params <- unlist(a[seq_len(np)])
      x <- a[[np + 1]]
      v <- op_eval_all(base, a[[np + 2]], x, params)
      return(paste0("a", vec_to_hex(v)))
    }
    x <- a[[np + 2]]
    n <- a[[1]]
    if (grepl("_with_derivative$", routine)) {
      v <- op_eval_derivative(base, n, x, params)
      return(paste0("x", num_to_hex(v[[1]]), " x", num_to_hex(v[[2]])))
    }
    return(paste0("x", num_to_hex(op_eval(base, n, x, params))))
  }
  switch(routine,
    chebyshev_series = paste0("x", num_to_hex(op_series("chebyshev", a[[1]], a[[2]]))),
    legendre_series = paste0("x", num_to_hex(op_series("legendre", a[[1]], a[[2]]))),
    recurrence_coefficients = {
      ab <- ab2(a[[1]]$ab)
      v <- op_recurrence(a[[1]]$family, a[[2]], ab[1], ab[2])
      paste0("x", num_to_hex(v[[1]]), " x", num_to_hex(v[[2]]))
    },
    recurrence_table = {
      ab <- ab2(a[[1]]$ab)
      v <- op_recurrence_table(a[[1]]$family, a[[2]], ab[1], ab[2])
      pair_hex(v$alpha, v$beta)
    },
    family_check = {
      ab <- ab2(a[[1]]$ab)
      op_family_check(a[[1]]$family, ab[1], ab[2])
      ""
    },
    family_support = {
      ab <- ab2(a[[1]]$ab)
      v <- op_family_support(a[[1]]$family, ab[1], ab[2])
      paste0("x", num_to_hex(v[[1]]), " x", num_to_hex(v[[2]]))
    },
    family_is_symmetric = {
      ab <- ab2(a[[1]]$ab)
      paste0("i", as.integer(op_family_is_symmetric(a[[1]]$family, ab[1], ab[2])))
    },
    gauss_from_recurrence = {
      g <- op_gauss_from_recurrence(a[[1]], a[[2]])
      pair_hex(g$nodes, g$weights)
    },
    stieltjes = , lanczos = {
      v <- if (routine == "stieltjes") op_stieltjes(a[[1]], a[[2]], a[[3]]) else op_lanczos(a[[1]], a[[2]], a[[3]])
      pair_hex(v$alpha, v$beta)
    },
    {
      rule <- sub("^gauss_", "", routine)
      if (!(rule %in% rule_names)) return(NA_character_)
      # Gegenbauer takes lambda, the same count as generalized Laguerre takes alpha.
      np <- c(gen_laguerre = 1, gegenbauer = 1, jacobi = 2)[rule]
      np <- if (is.na(np)) 0 else np
      g <- op_gauss(rule, a[[np + 1]], if (np) unlist(a[seq_len(np)]) else numeric(0))
      pair_hex(g$nodes, g$weights)
    })
}

test_that("every supported call of the transcript agrees bit for bit", {
  done <- 0L
  bad <- character(0)
  skipped <- character(0)
  for (f in lines) {
    routine <- f[3]
    status <- as.integer(f[5])
    got <- tryCatch(run_call(routine, f[4]), error = function(e) e)
    if (identical(got, NA_character_)) {
      skipped <- c(skipped, routine)
      next
    }
    done <- done + 1L
    if (status != 0L) {
      if (!inherits(got, "ricemath_orthopoly_error") || got$status != status) {
        bad <- c(bad, paste(routine, f[4], "expected status", status, "got",
                            if (inherits(got, "condition")) conditionMessage(got) else got))
      }
    } else if (!identical(got, if (is.na(f[6])) "" else f[6])) {
      bad <- c(bad, paste(routine, f[4],
                          if (inherits(got, "condition")) conditionMessage(got) else "bits differ"))
    }
  }
  expect_equal(unique(skipped), character(0))
  expect_gt(done, 5000L)
  expect_equal(head(bad, 8L), character(0))
})
