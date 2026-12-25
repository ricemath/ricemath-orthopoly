! Copyright 2026 Kevin J. Rice
! Checks zernike_radial against its closed form for n = 4, m = 0, a table length and one invalid input.
program test_special
  use, intrinsic :: iso_c_binding
  use ricemath_orthopoly
  implicit none
  type(rm_orthopoly_error), target :: detail
  real(c_double), target :: y, table(10)
  real(c_double) :: rho, want
  integer(c_int32_t) :: status

  rho = 0.5_c_double
  status = rm_orthopoly_zernike_radial(4_c_size_t, 0_c_ptrdiff_t, rho, c_loc(y), c_loc(detail))
  want = 6.0_c_double * rho**4 - 6.0_c_double * rho**2 + 1.0_c_double
  if (status /= 0 .or. abs(y - want) > 1.0e-12_c_double) error stop "zernike_radial mismatch"
  status = rm_orthopoly_assoc_legendre_p_all(3_c_size_t, 0.5_c_double, 0_c_int32_t, c_loc(table), 10_c_size_t, c_loc(detail))
  if (status /= 0 .or. table(1) /= 1.0_c_double) error stop "table mismatch"
  status = rm_orthopoly_zernike_radial(3_c_size_t, 0_c_ptrdiff_t, rho, c_loc(y), c_loc(detail))
  if (status /= RM_ORTHOPOLY_INVALID_INPUT) error stop "invalid input not reported"
  print "(A)", "test_special ok"
end program test_special
