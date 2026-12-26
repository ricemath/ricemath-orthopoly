! Copyright 2026 Kevin J. Rice
! Given the recurrence rows of tests/data/uncertain_reference.tsv, when each is replayed through the
! measured generic rm_orthopoly_recurrence_coefficients, then the value and the gradient agree at 1e-9
! (relative, floor 1), as in the Rust test; an invalid std_dev is reported as status 10.
! Proves: fortran/test/test_recurrence_measured.f90 program test_recurrence_measured.
program test_recurrence_measured
  use, intrinsic :: iso_c_binding
  use ricemath_orthopoly
  implicit none
  character(len=1024) :: line, path
  character(len=64) :: name, outp
  character(len=:), allocatable :: fam
  integer :: unit, ios, rows, i, np, nwant, code, p1, p2
  real(c_double) :: n, vals(8), got, w
  type(rm_measured_result) :: ra, rb, which
  type(rm_orthopoly_error), target :: detail
  integer(c_int32_t) :: status
  real(c_double) :: pa, pb

  path = "../tests/data/uncertain_reference.tsv"
  open(newunit=unit, file=trim(path), status="old", action="read", iostat=ios)
  call need(ios == 0, "open uncertain_reference.tsv")
  rows = 0
  do
    read(unit, "(A)", iostat=ios) line
    if (ios /= 0) exit
    if (len_trim(line) == 0 .or. line(1:1) == "#") cycle
    if (line(1:11) /= "recurrence_") cycle
    do i = 1, len_trim(line)
      if (line(i:i) == char(9) .or. line(i:i) == ",") line(i:i) = " "
    end do
    p1 = index(line, "_")
    fam = line(p1 + 1:)
    p2 = index(fam, "_")
    fam = fam(1:p2 - 1)
    select case (fam)
    case ("laguerre")
      code = RM_ORTHOPOLY_FAMILY_LAGUERRE
      np = 1
    case ("gegenbauer")
      code = RM_ORTHOPOLY_FAMILY_GEGENBAUER
      np = 1
    case ("jacobi")
      code = RM_ORTHOPOLY_FAMILY_JACOBI
      np = 2
    case default
      call need(.false., "unknown family")
    end select
    read(line, *) name, outp
    nwant = np
    if (trim(outp) == "value") nwant = 1
    vals = 0
    read(line, *) name, outp, n, vals(1:np + nwant)
    pa = vals(1)
    pb = 0
    if (np == 2) pb = vals(2)
    status = rm_orthopoly_recurrence_coefficients(code, rm_measured(pa, 1.0_c_double), &
      rm_measured(pb, 1.0_c_double), int(n, c_size_t), ra, rb, detail)
    call need(status == 0, "replay status")
    if (index(trim(name), "_alpha") > 0) then
      which = ra
    else
      which = rb
    end if
    if (trim(outp) == "value") then
      w = vals(np + 1)
      call need(abs(which%value - w) <= 1.0e-9_c_double * max(abs(w), 1.0_c_double), trim(name) // " value")
    else
      do i = 1, np
        w = vals(np + i)
        call need(abs(which%grad(i) - w) <= 1.0e-9_c_double * max(abs(w), 1.0_c_double), trim(name) // " grad")
      end do
    end if
    rows = rows + 1
  end do
  close(unit)
  call need(rows == 198, "198 recurrence rows replayed")

  ! invalid input: a negative std_dev is refused with the status of the other measured functions
  status = rm_orthopoly_recurrence_coefficients(RM_ORTHOPOLY_FAMILY_LAGUERRE, rm_measured(0.5_c_double, -1.0_c_double), &
    rm_measured(0.0_c_double, 0.0_c_double), 2_c_size_t, ra, rb, detail)
  call need(status == RM_ORTHOPOLY_BAD_STD_DEV, "negative std_dev")
  ! a wrong-shaped correlation matrix
  status = rm_orthopoly_recurrence_coefficients(RM_ORTHOPOLY_FAMILY_LAGUERRE, rm_measured(0.5_c_double, 0.1_c_double), &
    rm_measured(0.0_c_double, 0.0_c_double), 2_c_size_t, ra, rb, corr=reshape([0.0_c_double], [1, 1]))
  call need(status == RM_ORTHOPOLY_BAD_CORRELATION, "wrong shape correlation")

  print "(A)", "test_recurrence_measured ok"

contains

  subroutine need(ok, label)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: label
    if (.not. ok) then
      print "(2A)", "FAIL ", label
      error stop 1
    end if
  end subroutine need
end program test_recurrence_measured
