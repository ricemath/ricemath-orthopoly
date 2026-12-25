! Copyright 2026 Kevin J. Rice
! Given measured inputs, when the generics run, then plain calls are unchanged and the measured
! calls return value, std_dev, gradient and notes from the C propagate functions.
! Proves: fortran/test/test_measured.f90 program test_measured.
program test_measured
  use, intrinsic :: iso_c_binding
  use ricemath_orthopoly
  implicit none
  real(c_double), target :: y, d
  type(rm_orthopoly_error), target :: detail
  type(rm_measured_result) :: r1, r2(2)
  type(rm_measured_result_f32) :: f1
  integer(c_int32_t) :: status
  real(c_double) :: corr(2, 2), two(2, 2)

  ! plain call keeps its signature and result bits
  status = rm_orthopoly_legendre_p(3_c_size_t, 0.5_c_double, c_loc(y), c_loc(detail))
  call need(status == 0 .and. y == -0.4375_c_double, "plain legendre")

  ! measured nominal equals plain; std_dev and gradient follow the derivative
  status = rm_orthopoly_legendre_p(3_c_size_t, rm_measured(0.5_c_double, 0.01_c_double), r1)
  call need(status == 0, "measured status")
  call need(r1%value == y, "nominal bits")
  call need(abs(r1%grad(1) - 0.375_c_double) < 1.0e-14_c_double, "gradient")
  call need(abs(r1%std_dev - 0.00375_c_double) < 1.0e-14_c_double, "std_dev")
  call need(r1%note == 0, "no note")

  ! value and derivative
  status = rm_orthopoly_legendre_p_with_derivative(3_c_size_t, rm_measured(0.5_c_double, 0.0_c_double), r2)
  call need(status == 0 .and. r2(1)%std_dev == 0.0_c_double .and. r2(2)%std_dev == 0.0_c_double, "exact inputs")

  ! two inputs: identity by default, explicit correlation changes the variance
  status = rm_orthopoly_gegenbauer_c(2_c_size_t, rm_measured(1.0_c_double, 0.1_c_double), &
    rm_measured(0.3_c_double, 0.1_c_double), r1)
  call need(status == 0, "gegenbauer")
  corr = reshape([1.0_c_double, 0.5_c_double, 0.5_c_double, 1.0_c_double], [2, 2])
  status = rm_orthopoly_gegenbauer_c(2_c_size_t, rm_measured(1.0_c_double, 0.1_c_double), &
    rm_measured(0.3_c_double, 0.1_c_double), r2(1), corr=corr)
  call need(status == 0, "gegenbauer corr")
  d = r1%grad(1)**2 * 0.01_c_double + r1%grad(2)**2 * 0.01_c_double
  call need(abs(r1%std_dev**2 - d) < 1.0e-12_c_double, "identity variance")
  d = d + 2.0_c_double * 0.5_c_double * r1%grad(1) * r1%grad(2) * 0.01_c_double
  call need(abs(r2(1)%std_dev**2 - d) < 1.0e-12_c_double, "correlated variance")

  ! invalid std_dev and correlation
  status = rm_orthopoly_legendre_p(3_c_size_t, rm_measured(0.5_c_double, -1.0_c_double), r1, detail)
  call need(status == RM_ORTHOPOLY_BAD_STD_DEV .and. detail%name(1) == "s", "negative std_dev")
  two = 0.0_c_double
  status = rm_orthopoly_legendre_p(3_c_size_t, rm_measured(0.5_c_double, 0.1_c_double), r1, corr=two)
  call need(status == RM_ORTHOPOLY_BAD_CORRELATION, "wrong shape correlation")

  ! range warning
  status = rm_orthopoly_gen_laguerre_l(3_c_size_t, rm_measured(-0.995_c_double, 0.003_c_double), &
    rm_measured(0.3_c_double, 0.001_c_double), r1)
  call need(status == 0 .and. rm_orthopoly_note_kind(r1%note) == RM_ORTHOPOLY_NOTE_NEAR_LIMIT, "near limit")
  call need(rm_orthopoly_note_input(r1%note) == 1, "note input")
  call need(index(rm_orthopoly_note_text(r1%note), "near_limit") > 0, "note text")

  ! f32 generic
  status = rm_orthopoly_legendre_p_f32(3_c_size_t, rm_measured_f32(0.5_c_float, 0.01_c_float), f1)
  call need(status == 0 .and. f1%value == -0.4375_c_float, "f32 value")

  print "(A)", "test_measured ok"

contains

  subroutine need(ok, label)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: label
    if (.not. ok) then
      print "(2A)", "FAIL ", label
      error stop 1
    end if
  end subroutine need
end program test_measured
