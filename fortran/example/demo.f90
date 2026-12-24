! Copyright 2026 Kevin J. Rice
! One Legendre value, then an input the C library rejects.
program demo
  use, intrinsic :: iso_c_binding, only: c_double, c_size_t, c_loc, c_int32_t, c_ptr, c_char, c_f_pointer, c_null_char
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_orthopoly, only: rm_orthopoly_legendre_p, rm_orthopoly_error, rm_orthopoly_status_name
  implicit none
  real(c_double), target :: value
  real(c_double) :: x
  type(rm_orthopoly_error), target :: detail
  integer(c_int32_t) :: status
  type(c_ptr) :: name_ptr
  character(kind=c_char), pointer :: raw(:)
  character(len=32) :: label
  integer :: i, n

  status = rm_orthopoly_legendre_p(3_c_size_t, 0.5_c_double, c_loc(value), c_loc(detail))
  if (status /= 0) error stop "legendre_p failed"
  print "(F7.4)", value

  x = ieee_value(x, ieee_quiet_nan)
  status = rm_orthopoly_legendre_p(3_c_size_t, x, c_loc(value), c_loc(detail))
  name_ptr = rm_orthopoly_status_name(status)
  call c_f_pointer(name_ptr, raw, [32])
  n = 0
  do i = 1, 32
    if (raw(i) == c_null_char) exit
    n = n + 1
    label(n:n) = raw(i)
  end do
  print "(I0,1X,A)", status, label(1:n)
end program demo
