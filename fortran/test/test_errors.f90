! Copyright 2026 Kevin J. Rice
! Given input the C library rejects, when a function is called, then the caller gets a
! status and the process does not stop.
! Proves: fortran/test/test_errors.f90 program test_errors.
program test_errors
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_orthopoly
  implicit none
  real(c_double), target :: y64, lo, hi
  real(c_float), target :: y32
  type(rm_orthopoly_error), target :: detail
  integer(c_int32_t) :: status
  integer(c_int32_t), target :: flag
  real(c_double), allocatable, target :: nodes(:), weights(:), work(:)
  character(len=:), allocatable :: text
  type(c_ptr) :: p

  if (c_sizeof(detail) /= 104_c_size_t) then
    print "(A,I0)", "error struct bytes ", c_sizeof(detail)
    error stop 1
  end if

  status = rm_orthopoly_legendre_p(3_c_size_t, 0.5_c_double, c_null_ptr, c_loc(detail))
  call need(status == 6, "null out")
  status = rm_orthopoly_legendre_p(3_c_size_t, 0.5_c_double, c_loc(y64), c_null_ptr)
  call need(status == 0 .and. y64 == -0.4375_c_double, "after null")

  status = rm_orthopoly_legendre_p(3_c_size_t, ieee_value(y64, ieee_quiet_nan), c_loc(y64), c_loc(detail))
  call need(status == 1 .and. detail%name(1:1) == "x", "nan")
  status = rm_orthopoly_legendre_p(1048577_c_size_t, 0.5_c_double, c_loc(y64), c_loc(detail))
  call need(status == 2, "order")
  status = rm_orthopoly_legendre_p_all(0.5_c_double, c_null_ptr, 0_c_size_t, c_loc(detail))
  call need(status == 4, "empty all")
  status = rm_orthopoly_chebyshev_series(c_null_ptr, 0_c_size_t, 0.25_c_double, c_loc(y64), c_loc(detail))
  call need(status == 4, "empty series")
  status = rm_orthopoly_family_check(99_c_int32_t, 0.0_c_double, 0.0_c_double, c_loc(detail))
  call need(status == 9, "unknown family")
  status = rm_orthopoly_family_check_f32(RM_ORTHOPOLY_FAMILY_LAGUERRE, -2.0_c_float, 0.0_c_float, c_loc(detail))
  call need(status == 1, "bad alpha")

  allocate (nodes(2), weights(2), work(4))
  nodes = [0.0_c_double, 1.0_c_double]
  weights = [1.0_c_double, 1.0_c_double]
  status = rm_orthopoly_stieltjes(c_loc(nodes), c_loc(weights), 2_c_size_t, c_null_ptr, c_null_ptr, &
    0_c_size_t, c_loc(work), c_loc(detail))
  call need(status == 3, "m zero")
  weights(1) = -1.0_c_double
  status = rm_orthopoly_stieltjes(c_loc(nodes), c_loc(weights), 2_c_size_t, c_loc(nodes), c_loc(weights), &
    2_c_size_t, c_loc(work), c_loc(detail))
  call need(status == 1, "bad weight")

  status = rm_orthopoly_gauss_lobatto_legendre(c_loc(nodes), c_loc(weights), 1_c_size_t, c_loc(detail))
  call need(status == 1, "lobatto n=1")

  status = rm_orthopoly_legendre_p_f32(3_c_size_t, ieee_value(y32, ieee_quiet_nan), c_loc(y32), c_loc(detail))
  call need(status == 1, "f32 nan")
  status = rm_orthopoly_legendre_p_f32(2_c_size_t, 0.5_c_float, c_loc(y32), c_loc(detail))
  call need(status == 0 .and. y32 == -0.125_c_float, "f32 continues")

  status = rm_orthopoly_family_support(RM_ORTHOPOLY_FAMILY_LEGENDRE, 0.0_c_double, 0.0_c_double, c_loc(lo), c_loc(hi))
  call need(status == 0 .and. lo == -1.0_c_double .and. hi == 1.0_c_double, "support")
  status = rm_orthopoly_family_is_symmetric(RM_ORTHOPOLY_FAMILY_LEGENDRE, 0.0_c_double, 0.0_c_double, c_loc(flag))
  call need(status == 0 .and. flag == 1, "symmetric")

  p = rm_orthopoly_version()
  text = cstr(p)
  call need(len(text) > 0, "version")
  call need(rm_orthopoly_max_order() == 1048576_c_size_t, "max order")
  text = cstr(rm_orthopoly_status_name(0_c_int32_t))
  call need(text == "ok", "status name")
  text = cstr(rm_orthopoly_status_name(6_c_int32_t))
  call need(text == "null_pointer", "null name")

  status = rm_orthopoly_legendre_p(2_c_size_t, 0.5_c_double, c_loc(y64), c_loc(detail))
  call need(status == 0 .and. y64 == -0.125_c_double, "continues")
  print "(A)", "test_errors ok"
contains
  subroutine need(cond, label)
    logical, intent(in) :: cond
    character(len=*), intent(in) :: label
    if (.not. cond) then
      print "(A)", "FAIL " // label
      error stop 1
    end if
  end subroutine need

  function cstr(ptr) result(text)
    type(c_ptr), intent(in) :: ptr
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: raw(:)
    integer :: i, n
    if (.not. c_associated(ptr)) then
      text = ""
      return
    end if
    call c_f_pointer(ptr, raw, [64])
    n = 0
    do i = 1, 64
      if (raw(i) == c_null_char) exit
      n = i
    end do
    allocate (character(len=n) :: text)
    do i = 1, n
      text(i:i) = raw(i)
    end do
  end function cstr
end program test_errors
