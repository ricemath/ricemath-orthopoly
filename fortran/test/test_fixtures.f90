! Copyright 2026 Kevin J. Rice
! Given the fixture files of the repository (tests/fixtures: eval, gauss, recurrence, series),
! when each case is run through the Fortran module, then every result is inside the
! tolerance that the fixture file states, and each error row gives the stated status.
! Proves: fortran/test/test_fixtures.f90 program test_fixtures.
! The directory of the fixtures is the first command line argument (default ../tests/fixtures).
program test_fixtures
  use, intrinsic :: iso_c_binding
  use ricemath_orthopoly
  implicit none
  integer, parameter :: nf = 20, flen = 16384
  real(c_double), parameter :: eps = 2.0_c_double**(-52)
  character(len=flen) :: f(nf)
  character(len=512) :: dir
  integer :: nrows

  call get_command_argument(1, dir)
  if (len_trim(dir) == 0) dir = "../tests/fixtures"

  call replay_eval(trim(dir) // "/eval.tsv")
  call replay_gauss(trim(dir) // "/gauss.tsv")
  call replay_recurrence(trim(dir) // "/recurrence.tsv")
  call replay_series(trim(dir) // "/series.tsv")
  print "(A)", "test_fixtures ok"
contains

  subroutine fail(label, row)
    character(len=*), intent(in) :: label
    integer, intent(in) :: row
    print "(A,A,A,I0)", "FAIL ", label, " at data row ", row
    error stop 1
  end subroutine fail

  ! Split a tab separated line into f(1:count).
  subroutine split(line, count)
    character(len=*), intent(in) :: line
    integer, intent(out) :: count
    integer :: i, start
    count = 0
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(min(i, len(line)):min(i, len(line))) == achar(9)) then
        count = count + 1
        f(count) = ""
        if (i > start) f(count) = line(start:i - 1)
        start = i + 1
      end if
    end do
  end subroutine split

  function num(s) result(r)
    character(len=*), intent(in) :: s
    real(c_double) :: r
    r = 0.0_c_double
    if (trim(s) /= "-") read (s, *) r
  end function num

  function int_of(s) result(r)
    character(len=*), intent(in) :: s
    integer :: r
    r = 0
    if (trim(s) /= "-") read (s, *) r
  end function int_of

  function same_name(detail, name) result(ok)
    type(rm_orthopoly_error), intent(in) :: detail
    character(len=*), intent(in) :: name
    logical :: ok
    integer :: i
    ok = .true.
    do i = 1, len_trim(name)
      if (detail%name(i:i) /= name(i:i)) ok = .false.
    end do
  end function same_name

  function close_to(y, o, tol) result(ok)
    real(c_double), intent(in) :: y, o, tol
    logical :: ok
    if (abs(o) > huge(o)) then
      ok = (y == o)
    else
      ok = abs(y - o) <= tol
    end if
  end function close_to

  subroutine open_fixture(path, unit)
    character(len=*), intent(in) :: path
    integer, intent(out) :: unit
    integer :: ios
    open (newunit=unit, file=path, status="old", action="read", iostat=ios)
    if (ios /= 0) then
      print "(A,A)", "cannot open ", path
      error stop 2
    end if
  end subroutine open_fixture

  ! Read the next data line (skip comment lines and the header line). ok is false at the end.
  subroutine next_row(unit, count, ok, first)
    integer, intent(in) :: unit
    integer, intent(out) :: count
    logical, intent(out) :: ok
    logical, intent(inout) :: first
    character(len=flen) :: line
    integer :: ios
    ok = .false.
    count = 0
    do
      read (unit, "(A)", iostat=ios) line
      if (ios /= 0) return
      if (len_trim(line) == 0 .or. line(1:1) == "#") cycle
      if (first) then
        first = .false.
        cycle
      end if
      call split(line, count)
      ok = .true.
      return
    end do
  end subroutine next_row

  subroutine replay_eval(path)
    character(len=*), intent(in) :: path
    integer :: unit, count, row, n
    logical :: ok, first
    real(c_double), target :: y, dy
    real(c_double) :: a, b, x, o, d, mag, dmag, k
    type(rm_orthopoly_error), target :: detail
    integer(c_int32_t) :: st
    first = .true.
    row = 0
    call open_fixture(path, unit)
    do
      call next_row(unit, count, ok, first)
      if (.not. ok) exit
      row = row + 1
      n = int_of(f(2)); a = num(f(3)); b = num(f(4)); x = num(f(5))
      st = eval_one(trim(f(1)), int(n, c_size_t), a, b, x, y, dy, detail)
      if (trim(f(14)) /= "-") then
        if (trim(f(14)) == "n") then
          if (st /= 2) call fail("eval order status", row)
        else
          if (st /= 1) call fail("eval error status", row)
          if (.not. same_name(detail, trim(f(14)))) call fail("eval error name", row)
        end if
        cycle
      end if
      if (st /= 0) call fail("eval status", row)
      o = num(f(6)); d = num(f(8)); mag = num(f(9)); dmag = num(f(10)); k = num(f(11))
      if (.not. close_to(y, o, k * eps * mag)) call fail("eval value " // trim(f(1)), row)
      if (.not. close_to(dy, d, k * eps * dmag)) call fail("eval derivative " // trim(f(1)), row)
    end do
    close (unit)
    nrows = row
    print "(A,I0,A)", "eval: ", nrows, " rows"
  end subroutine replay_eval

  function eval_one(name, n, a, b, x, y, dy, detail) result(st)
    character(len=*), intent(in) :: name
    integer(c_size_t), intent(in) :: n
    real(c_double), intent(in) :: a, b, x
    real(c_double), target, intent(inout) :: y, dy
    type(rm_orthopoly_error), target, intent(inout) :: detail
    integer(c_int32_t) :: st
    real(c_double), target :: plain
    select case (name)
    case ("legendre_p")
      st = rm_orthopoly_legendre_p_with_derivative(n, x, c_loc(y), c_loc(dy), c_loc(detail))
      call same_value(st, rm_orthopoly_legendre_p(n, x, c_loc(plain), c_loc(detail)), y, plain)
    case ("chebyshev_t")
      st = rm_orthopoly_chebyshev_t_with_derivative(n, x, c_loc(y), c_loc(dy), c_loc(detail))
      call same_value(st, rm_orthopoly_chebyshev_t(n, x, c_loc(plain), c_loc(detail)), y, plain)
    case ("chebyshev_u")
      st = rm_orthopoly_chebyshev_u_with_derivative(n, x, c_loc(y), c_loc(dy), c_loc(detail))
      call same_value(st, rm_orthopoly_chebyshev_u(n, x, c_loc(plain), c_loc(detail)), y, plain)
    case ("hermite_h")
      st = rm_orthopoly_hermite_h_with_derivative(n, x, c_loc(y), c_loc(dy), c_loc(detail))
      call same_value(st, rm_orthopoly_hermite_h(n, x, c_loc(plain), c_loc(detail)), y, plain)
    case ("hermite_he")
      st = rm_orthopoly_hermite_he_with_derivative(n, x, c_loc(y), c_loc(dy), c_loc(detail))
      call same_value(st, rm_orthopoly_hermite_he(n, x, c_loc(plain), c_loc(detail)), y, plain)
    case ("laguerre_l")
      st = rm_orthopoly_laguerre_l_with_derivative(n, x, c_loc(y), c_loc(dy), c_loc(detail))
      call same_value(st, rm_orthopoly_laguerre_l(n, x, c_loc(plain), c_loc(detail)), y, plain)
    case ("gen_laguerre_l")
      st = rm_orthopoly_gen_laguerre_l_with_derivative(n, a, x, c_loc(y), c_loc(dy), c_loc(detail))
      call same_value(st, rm_orthopoly_gen_laguerre_l(n, a, x, c_loc(plain), c_loc(detail)), y, plain)
    case ("gegenbauer_c")
      st = rm_orthopoly_gegenbauer_c_with_derivative(n, a, x, c_loc(y), c_loc(dy), c_loc(detail))
      call same_value(st, rm_orthopoly_gegenbauer_c(n, a, x, c_loc(plain), c_loc(detail)), y, plain)
    case ("jacobi_p")
      st = rm_orthopoly_jacobi_p_with_derivative(n, a, b, x, c_loc(y), c_loc(dy), c_loc(detail))
      call same_value(st, rm_orthopoly_jacobi_p(n, a, b, x, c_loc(plain), c_loc(detail)), y, plain)
    case default
      print "(A,A)", "unknown function ", name
      error stop 3
    end select
  end function eval_one

  ! The plain call and the call with derivative must agree on the status and the value.
  subroutine same_value(st1, st2, v1, v2)
    integer(c_int32_t), intent(in) :: st1, st2
    real(c_double), intent(in) :: v1, v2
    if (st1 /= st2) then
      print "(A)", "FAIL plain and derivative calls disagree on status"
      error stop 1
    end if
    if (st1 == 0 .and. .not. (v1 == v2)) then
      print "(A)", "FAIL plain and derivative calls disagree on value"
      error stop 1
    end if
  end subroutine same_value

  subroutine replay_gauss(path)
    character(len=*), intent(in) :: path
    integer :: unit, count, row, n, i
    logical :: ok, first
    real(c_double), allocatable, target :: nodes(:), weights(:), work(:)
    real(c_double) :: a, b, xo, wo, s, kx, kw
    type(rm_orthopoly_error), target :: detail
    integer(c_int32_t) :: st
    first = .true.
    row = 0
    call open_fixture(path, unit)
    do
      call next_row(unit, count, ok, first)
      if (.not. ok) exit
      row = row + 1
      a = num(f(2)); b = num(f(3)); n = int_of(f(4)); i = int_of(f(5))
      xo = num(f(6)); wo = num(f(8)); s = num(f(10)); kx = num(f(11)); kw = num(f(12))
      if (allocated(nodes)) deallocate (nodes, weights, work)
      allocate (nodes(n), weights(n), work(n))
      st = rule_one(trim(f(1)), a, b, nodes, weights, work, int(n, c_size_t), detail)
      if (st /= 0) call fail("gauss status " // trim(f(1)), row)
      if (abs(nodes(i + 1) - xo) > kx * eps * s) call fail("gauss node " // trim(f(1)), row)
      if (abs(weights(i + 1) - wo) > kw * eps * wo) call fail("gauss weight " // trim(f(1)), row)
    end do
    close (unit)
    print "(A,I0,A)", "gauss: ", row, " rows"
  end subroutine replay_gauss

  function rule_one(name, a, b, nodes, weights, work, n, detail) result(st)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: a, b
    real(c_double), target, intent(inout) :: nodes(:), weights(:), work(:)
    integer(c_size_t), intent(in) :: n
    type(rm_orthopoly_error), target, intent(inout) :: detail
    integer(c_int32_t) :: st
    select case (name)
    case ("gauss_legendre")
      st = rm_orthopoly_gauss_legendre(c_loc(nodes), c_loc(weights), n, c_loc(detail))
    case ("gauss_chebyshev_t")
      st = rm_orthopoly_gauss_chebyshev_t(c_loc(nodes), c_loc(weights), n, c_loc(detail))
    case ("gauss_chebyshev_u")
      st = rm_orthopoly_gauss_chebyshev_u(c_loc(nodes), c_loc(weights), n, c_loc(detail))
    case ("gauss_lobatto_legendre")
      st = rm_orthopoly_gauss_lobatto_legendre(c_loc(nodes), c_loc(weights), n, c_loc(detail))
    case ("gauss_radau_legendre")
      st = rm_orthopoly_gauss_radau_legendre(c_loc(nodes), c_loc(weights), n, c_loc(detail))
    case ("gauss_hermite")
      st = rm_orthopoly_gauss_hermite(c_loc(nodes), c_loc(weights), c_loc(work), n, c_loc(detail))
    case ("gauss_hermite_e")
      st = rm_orthopoly_gauss_hermite_e(c_loc(nodes), c_loc(weights), c_loc(work), n, c_loc(detail))
    case ("gauss_laguerre")
      st = rm_orthopoly_gauss_laguerre(c_loc(nodes), c_loc(weights), c_loc(work), n, c_loc(detail))
    case ("gauss_gen_laguerre")
      st = rm_orthopoly_gauss_gen_laguerre(a, c_loc(nodes), c_loc(weights), c_loc(work), n, c_loc(detail))
    case ("gauss_gegenbauer")
      st = rm_orthopoly_gauss_gegenbauer(a, c_loc(nodes), c_loc(weights), c_loc(work), n, c_loc(detail))
    case ("gauss_jacobi")
      st = rm_orthopoly_gauss_jacobi(a, b, c_loc(nodes), c_loc(weights), c_loc(work), n, c_loc(detail))
    case default
      print "(A,A)", "unknown rule ", name
      error stop 3
    end select
  end function rule_one

  function family_code(name) result(code)
    character(len=*), intent(in) :: name
    integer(c_int32_t) :: code
    select case (name)
    case ("legendre"); code = RM_ORTHOPOLY_FAMILY_LEGENDRE
    case ("chebyshev_t"); code = RM_ORTHOPOLY_FAMILY_CHEBYSHEV_T
    case ("chebyshev_u"); code = RM_ORTHOPOLY_FAMILY_CHEBYSHEV_U
    case ("hermite_h"); code = RM_ORTHOPOLY_FAMILY_HERMITE_H
    case ("hermite_he"); code = RM_ORTHOPOLY_FAMILY_HERMITE_HE
    case ("laguerre"); code = RM_ORTHOPOLY_FAMILY_LAGUERRE
    case ("gegenbauer"); code = RM_ORTHOPOLY_FAMILY_GEGENBAUER
    case ("jacobi"); code = RM_ORTHOPOLY_FAMILY_JACOBI
    case default
      print "(A,A)", "unknown family ", name
      error stop 3
    end select
  end function family_code

  subroutine replay_recurrence(path)
    character(len=*), intent(in) :: path
    integer :: unit, count, row
    logical :: ok, first
    real(c_double), target :: alpha, beta
    real(c_double) :: a, b, ao, bo, scale, k
    type(rm_orthopoly_error), target :: detail
    integer(c_int32_t) :: st
    integer(c_size_t) :: kk
    first = .true.
    row = 0
    call open_fixture(path, unit)
    do
      call next_row(unit, count, ok, first)
      if (.not. ok) exit
      row = row + 1
      a = num(f(2)); b = num(f(3)); kk = int(int_of(f(4)), c_size_t)
      st = rm_orthopoly_recurrence_coefficients(family_code(trim(f(1))), a, b, kk, c_loc(alpha), c_loc(beta), c_loc(detail))
      if (trim(f(11)) /= "-") then
        if (trim(f(11)) == "k") then
          if (st /= 2) call fail("recurrence order status", row)
        else
          if (st /= 1) call fail("recurrence error status", row)
          if (.not. same_name(detail, trim(f(11)))) call fail("recurrence error name", row)
        end if
        cycle
      end if
      if (st /= 0) call fail("recurrence status", row)
      ao = num(f(5)); bo = num(f(7)); scale = num(f(9)); k = num(f(10))
      if (abs(alpha - ao) > k * eps * scale) call fail("recurrence alpha " // trim(f(1)), row)
      if (abs(beta - bo) > k * eps * bo) call fail("recurrence beta " // trim(f(1)), row)
    end do
    close (unit)
    print "(A,I0,A)", "recurrence: ", row, " rows"
  end subroutine replay_recurrence

  subroutine replay_series(path)
    character(len=*), intent(in) :: path
    integer :: unit, count, row, i, m, p, q
    logical :: ok, first
    real(c_double), allocatable, target :: coeffs(:)
    real(c_double), target :: y
    real(c_double) :: x, o, mag, k
    type(rm_orthopoly_error), target :: detail
    integer(c_int32_t) :: st
    first = .true.
    row = 0
    call open_fixture(path, unit)
    do
      call next_row(unit, count, ok, first)
      if (.not. ok) exit
      row = row + 1
      x = num(f(3))
      m = 1
      do i = 1, len_trim(f(4))
        if (f(4)(i:i) == ",") m = m + 1
      end do
      if (allocated(coeffs)) deallocate (coeffs)
      allocate (coeffs(m))
      p = 1
      do i = 1, m
        q = index(f(4)(p:), ",")
        if (q == 0) then
          read (f(4)(p:), *) coeffs(i)
        else
          read (f(4)(p:p + q - 2), *) coeffs(i)
          p = p + q
        end if
      end do
      select case (trim(f(1)))
      case ("chebyshev_series")
        st = rm_orthopoly_chebyshev_series(c_loc(coeffs), int(m, c_size_t), x, c_loc(y), c_loc(detail))
      case ("legendre_series")
        st = rm_orthopoly_legendre_series(c_loc(coeffs), int(m, c_size_t), x, c_loc(y), c_loc(detail))
      case default
        print "(A,A)", "unknown series ", trim(f(1))
        error stop 3
      end select
      if (st /= 0) call fail("series status", row)
      o = num(f(5)); mag = num(f(7)); k = num(f(8))
      if (abs(y - o) > k * eps * mag) call fail("series value " // trim(f(1)), row)
    end do
    close (unit)
    print "(A,I0,A)", "series: ", row, " rows"
  end subroutine replay_series
end program test_fixtures
