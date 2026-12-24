! Copyright 2026 Kevin J. Rice
! Fortran interfaces to the C library of capi/ (header capi/include/ricemath_orthopoly.h).
! One procedure for each function of the header. Pointer arguments are type(c_ptr): pass c_loc(x).
module ricemath_orthopoly
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_OK = 0_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_INVALID_INPUT = 1_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_ORDER_TOO_LARGE = 2_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_LENGTH_MISMATCH = 3_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_EMPTY_SLICE = 4_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_NO_CONVERGENCE = 5_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_NULL_POINTER = 6_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_PANIC = 7_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_UNKNOWN_ERROR = 8_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_UNKNOWN_FAMILY = 9_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_FAMILY_LEGENDRE = 0_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_FAMILY_CHEBYSHEV_T = 1_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_FAMILY_CHEBYSHEV_U = 2_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_FAMILY_HERMITE_H = 3_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_FAMILY_HERMITE_HE = 4_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_FAMILY_LAGUERRE = 5_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_FAMILY_GEGENBAUER = 6_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_FAMILY_JACOBI = 7_c_int32_t

  type, bind(C), public :: rm_orthopoly_error
    integer(c_int64_t) :: value
    integer(c_int64_t) :: limit
    integer(c_int32_t) :: status
    character(kind=c_char, len=20) :: name
    character(kind=c_char, len=64) :: reason
  end type rm_orthopoly_error

  public :: rm_orthopoly_legendre_p
  public :: rm_orthopoly_legendre_p_f32
  public :: rm_orthopoly_legendre_p_with_derivative
  public :: rm_orthopoly_legendre_p_with_derivative_f32
  public :: rm_orthopoly_legendre_p_all
  public :: rm_orthopoly_legendre_p_all_f32
  public :: rm_orthopoly_chebyshev_t
  public :: rm_orthopoly_chebyshev_t_f32
  public :: rm_orthopoly_chebyshev_t_with_derivative
  public :: rm_orthopoly_chebyshev_t_with_derivative_f32
  public :: rm_orthopoly_chebyshev_t_all
  public :: rm_orthopoly_chebyshev_t_all_f32
  public :: rm_orthopoly_chebyshev_u
  public :: rm_orthopoly_chebyshev_u_f32
  public :: rm_orthopoly_chebyshev_u_with_derivative
  public :: rm_orthopoly_chebyshev_u_with_derivative_f32
  public :: rm_orthopoly_chebyshev_u_all
  public :: rm_orthopoly_chebyshev_u_all_f32
  public :: rm_orthopoly_hermite_h
  public :: rm_orthopoly_hermite_h_f32
  public :: rm_orthopoly_hermite_h_with_derivative
  public :: rm_orthopoly_hermite_h_with_derivative_f32
  public :: rm_orthopoly_hermite_h_all
  public :: rm_orthopoly_hermite_h_all_f32
  public :: rm_orthopoly_hermite_he
  public :: rm_orthopoly_hermite_he_f32
  public :: rm_orthopoly_hermite_he_with_derivative
  public :: rm_orthopoly_hermite_he_with_derivative_f32
  public :: rm_orthopoly_hermite_he_all
  public :: rm_orthopoly_hermite_he_all_f32
  public :: rm_orthopoly_laguerre_l
  public :: rm_orthopoly_laguerre_l_f32
  public :: rm_orthopoly_laguerre_l_with_derivative
  public :: rm_orthopoly_laguerre_l_with_derivative_f32
  public :: rm_orthopoly_laguerre_l_all
  public :: rm_orthopoly_laguerre_l_all_f32
  public :: rm_orthopoly_gen_laguerre_l
  public :: rm_orthopoly_gen_laguerre_l_f32
  public :: rm_orthopoly_gen_laguerre_l_with_derivative
  public :: rm_orthopoly_gen_laguerre_l_with_derivative_f32
  public :: rm_orthopoly_gen_laguerre_l_all
  public :: rm_orthopoly_gen_laguerre_l_all_f32
  public :: rm_orthopoly_gegenbauer_c
  public :: rm_orthopoly_gegenbauer_c_f32
  public :: rm_orthopoly_gegenbauer_c_with_derivative
  public :: rm_orthopoly_gegenbauer_c_with_derivative_f32
  public :: rm_orthopoly_gegenbauer_c_all
  public :: rm_orthopoly_gegenbauer_c_all_f32
  public :: rm_orthopoly_jacobi_p
  public :: rm_orthopoly_jacobi_p_f32
  public :: rm_orthopoly_jacobi_p_with_derivative
  public :: rm_orthopoly_jacobi_p_with_derivative_f32
  public :: rm_orthopoly_jacobi_p_all
  public :: rm_orthopoly_jacobi_p_all_f32
  public :: rm_orthopoly_family_check
  public :: rm_orthopoly_family_check_f32
  public :: rm_orthopoly_family_support
  public :: rm_orthopoly_family_support_f32
  public :: rm_orthopoly_family_is_symmetric
  public :: rm_orthopoly_family_is_symmetric_f32
  public :: rm_orthopoly_recurrence_coefficients
  public :: rm_orthopoly_recurrence_coefficients_f32
  public :: rm_orthopoly_recurrence_table
  public :: rm_orthopoly_recurrence_table_f32
  public :: rm_orthopoly_chebyshev_series
  public :: rm_orthopoly_chebyshev_series_f32
  public :: rm_orthopoly_legendre_series
  public :: rm_orthopoly_legendre_series_f32
  public :: rm_orthopoly_gauss_legendre
  public :: rm_orthopoly_gauss_legendre_f32
  public :: rm_orthopoly_gauss_chebyshev_t
  public :: rm_orthopoly_gauss_chebyshev_t_f32
  public :: rm_orthopoly_gauss_chebyshev_u
  public :: rm_orthopoly_gauss_chebyshev_u_f32
  public :: rm_orthopoly_gauss_lobatto_legendre
  public :: rm_orthopoly_gauss_lobatto_legendre_f32
  public :: rm_orthopoly_gauss_radau_legendre
  public :: rm_orthopoly_gauss_radau_legendre_f32
  public :: rm_orthopoly_gauss_hermite
  public :: rm_orthopoly_gauss_hermite_f32
  public :: rm_orthopoly_gauss_hermite_e
  public :: rm_orthopoly_gauss_hermite_e_f32
  public :: rm_orthopoly_gauss_laguerre
  public :: rm_orthopoly_gauss_laguerre_f32
  public :: rm_orthopoly_gauss_gen_laguerre
  public :: rm_orthopoly_gauss_gen_laguerre_f32
  public :: rm_orthopoly_gauss_gegenbauer
  public :: rm_orthopoly_gauss_gegenbauer_f32
  public :: rm_orthopoly_gauss_jacobi
  public :: rm_orthopoly_gauss_jacobi_f32
  public :: rm_orthopoly_gauss_from_recurrence
  public :: rm_orthopoly_gauss_from_recurrence_f32
  public :: rm_orthopoly_stieltjes
  public :: rm_orthopoly_stieltjes_f32
  public :: rm_orthopoly_lanczos
  public :: rm_orthopoly_lanczos_f32
  public :: rm_orthopoly_status_name
  public :: rm_orthopoly_version
  public :: rm_orthopoly_max_order

  interface
    function rm_orthopoly_legendre_p(n, x, out, detail) &
      bind(C, name='rm_orthopoly_legendre_p')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_legendre_p
    end function rm_orthopoly_legendre_p
    function rm_orthopoly_legendre_p_f32(n, x, out, detail) &
      bind(C, name='rm_orthopoly_legendre_p_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_legendre_p_f32
    end function rm_orthopoly_legendre_p_f32
    function rm_orthopoly_legendre_p_with_derivative(n, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_legendre_p_with_derivative')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_legendre_p_with_derivative
    end function rm_orthopoly_legendre_p_with_derivative
    function rm_orthopoly_legendre_p_with_derivative_f32(n, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_legendre_p_with_derivative_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_legendre_p_with_derivative_f32
    end function rm_orthopoly_legendre_p_with_derivative_f32
    function rm_orthopoly_legendre_p_all(x, out, len, detail) &
      bind(C, name='rm_orthopoly_legendre_p_all')
      import
      real(c_double), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_legendre_p_all
    end function rm_orthopoly_legendre_p_all
    function rm_orthopoly_legendre_p_all_f32(x, out, len, detail) &
      bind(C, name='rm_orthopoly_legendre_p_all_f32')
      import
      real(c_float), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_legendre_p_all_f32
    end function rm_orthopoly_legendre_p_all_f32
    function rm_orthopoly_chebyshev_t(n, x, out, detail) &
      bind(C, name='rm_orthopoly_chebyshev_t')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_chebyshev_t
    end function rm_orthopoly_chebyshev_t
    function rm_orthopoly_chebyshev_t_f32(n, x, out, detail) &
      bind(C, name='rm_orthopoly_chebyshev_t_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_chebyshev_t_f32
    end function rm_orthopoly_chebyshev_t_f32
    function rm_orthopoly_chebyshev_t_with_derivative(n, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_chebyshev_t_with_derivative')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_chebyshev_t_with_derivative
    end function rm_orthopoly_chebyshev_t_with_derivative
    function rm_orthopoly_chebyshev_t_with_derivative_f32(n, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_chebyshev_t_with_derivative_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_chebyshev_t_with_derivative_f32
    end function rm_orthopoly_chebyshev_t_with_derivative_f32
    function rm_orthopoly_chebyshev_t_all(x, out, len, detail) &
      bind(C, name='rm_orthopoly_chebyshev_t_all')
      import
      real(c_double), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_chebyshev_t_all
    end function rm_orthopoly_chebyshev_t_all
    function rm_orthopoly_chebyshev_t_all_f32(x, out, len, detail) &
      bind(C, name='rm_orthopoly_chebyshev_t_all_f32')
      import
      real(c_float), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_chebyshev_t_all_f32
    end function rm_orthopoly_chebyshev_t_all_f32
    function rm_orthopoly_chebyshev_u(n, x, out, detail) &
      bind(C, name='rm_orthopoly_chebyshev_u')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_chebyshev_u
    end function rm_orthopoly_chebyshev_u
    function rm_orthopoly_chebyshev_u_f32(n, x, out, detail) &
      bind(C, name='rm_orthopoly_chebyshev_u_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_chebyshev_u_f32
    end function rm_orthopoly_chebyshev_u_f32
    function rm_orthopoly_chebyshev_u_with_derivative(n, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_chebyshev_u_with_derivative')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_chebyshev_u_with_derivative
    end function rm_orthopoly_chebyshev_u_with_derivative
    function rm_orthopoly_chebyshev_u_with_derivative_f32(n, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_chebyshev_u_with_derivative_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_chebyshev_u_with_derivative_f32
    end function rm_orthopoly_chebyshev_u_with_derivative_f32
    function rm_orthopoly_chebyshev_u_all(x, out, len, detail) &
      bind(C, name='rm_orthopoly_chebyshev_u_all')
      import
      real(c_double), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_chebyshev_u_all
    end function rm_orthopoly_chebyshev_u_all
    function rm_orthopoly_chebyshev_u_all_f32(x, out, len, detail) &
      bind(C, name='rm_orthopoly_chebyshev_u_all_f32')
      import
      real(c_float), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_chebyshev_u_all_f32
    end function rm_orthopoly_chebyshev_u_all_f32
    function rm_orthopoly_hermite_h(n, x, out, detail) &
      bind(C, name='rm_orthopoly_hermite_h')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_hermite_h
    end function rm_orthopoly_hermite_h
    function rm_orthopoly_hermite_h_f32(n, x, out, detail) &
      bind(C, name='rm_orthopoly_hermite_h_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_hermite_h_f32
    end function rm_orthopoly_hermite_h_f32
    function rm_orthopoly_hermite_h_with_derivative(n, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_hermite_h_with_derivative')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_hermite_h_with_derivative
    end function rm_orthopoly_hermite_h_with_derivative
    function rm_orthopoly_hermite_h_with_derivative_f32(n, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_hermite_h_with_derivative_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_hermite_h_with_derivative_f32
    end function rm_orthopoly_hermite_h_with_derivative_f32
    function rm_orthopoly_hermite_h_all(x, out, len, detail) &
      bind(C, name='rm_orthopoly_hermite_h_all')
      import
      real(c_double), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_hermite_h_all
    end function rm_orthopoly_hermite_h_all
    function rm_orthopoly_hermite_h_all_f32(x, out, len, detail) &
      bind(C, name='rm_orthopoly_hermite_h_all_f32')
      import
      real(c_float), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_hermite_h_all_f32
    end function rm_orthopoly_hermite_h_all_f32
    function rm_orthopoly_hermite_he(n, x, out, detail) &
      bind(C, name='rm_orthopoly_hermite_he')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_hermite_he
    end function rm_orthopoly_hermite_he
    function rm_orthopoly_hermite_he_f32(n, x, out, detail) &
      bind(C, name='rm_orthopoly_hermite_he_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_hermite_he_f32
    end function rm_orthopoly_hermite_he_f32
    function rm_orthopoly_hermite_he_with_derivative(n, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_hermite_he_with_derivative')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_hermite_he_with_derivative
    end function rm_orthopoly_hermite_he_with_derivative
    function rm_orthopoly_hermite_he_with_derivative_f32(n, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_hermite_he_with_derivative_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_hermite_he_with_derivative_f32
    end function rm_orthopoly_hermite_he_with_derivative_f32
    function rm_orthopoly_hermite_he_all(x, out, len, detail) &
      bind(C, name='rm_orthopoly_hermite_he_all')
      import
      real(c_double), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_hermite_he_all
    end function rm_orthopoly_hermite_he_all
    function rm_orthopoly_hermite_he_all_f32(x, out, len, detail) &
      bind(C, name='rm_orthopoly_hermite_he_all_f32')
      import
      real(c_float), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_hermite_he_all_f32
    end function rm_orthopoly_hermite_he_all_f32
    function rm_orthopoly_laguerre_l(n, x, out, detail) &
      bind(C, name='rm_orthopoly_laguerre_l')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_laguerre_l
    end function rm_orthopoly_laguerre_l
    function rm_orthopoly_laguerre_l_f32(n, x, out, detail) &
      bind(C, name='rm_orthopoly_laguerre_l_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_laguerre_l_f32
    end function rm_orthopoly_laguerre_l_f32
    function rm_orthopoly_laguerre_l_with_derivative(n, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_laguerre_l_with_derivative')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_laguerre_l_with_derivative
    end function rm_orthopoly_laguerre_l_with_derivative
    function rm_orthopoly_laguerre_l_with_derivative_f32(n, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_laguerre_l_with_derivative_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_laguerre_l_with_derivative_f32
    end function rm_orthopoly_laguerre_l_with_derivative_f32
    function rm_orthopoly_laguerre_l_all(x, out, len, detail) &
      bind(C, name='rm_orthopoly_laguerre_l_all')
      import
      real(c_double), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_laguerre_l_all
    end function rm_orthopoly_laguerre_l_all
    function rm_orthopoly_laguerre_l_all_f32(x, out, len, detail) &
      bind(C, name='rm_orthopoly_laguerre_l_all_f32')
      import
      real(c_float), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_laguerre_l_all_f32
    end function rm_orthopoly_laguerre_l_all_f32
    function rm_orthopoly_gen_laguerre_l(n, alpha, x, out, detail) &
      bind(C, name='rm_orthopoly_gen_laguerre_l')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: alpha
      real(c_double), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gen_laguerre_l
    end function rm_orthopoly_gen_laguerre_l
    function rm_orthopoly_gen_laguerre_l_f32(n, alpha, x, out, detail) &
      bind(C, name='rm_orthopoly_gen_laguerre_l_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: alpha
      real(c_float), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gen_laguerre_l_f32
    end function rm_orthopoly_gen_laguerre_l_f32
    function rm_orthopoly_gen_laguerre_l_with_derivative(n, alpha, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_gen_laguerre_l_with_derivative')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: alpha
      real(c_double), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gen_laguerre_l_with_derivative
    end function rm_orthopoly_gen_laguerre_l_with_derivative
    function rm_orthopoly_gen_laguerre_l_with_derivative_f32(n, alpha, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_gen_laguerre_l_with_derivative_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: alpha
      real(c_float), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gen_laguerre_l_with_derivative_f32
    end function rm_orthopoly_gen_laguerre_l_with_derivative_f32
    function rm_orthopoly_gen_laguerre_l_all(alpha, x, out, len, detail) &
      bind(C, name='rm_orthopoly_gen_laguerre_l_all')
      import
      real(c_double), value :: alpha
      real(c_double), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gen_laguerre_l_all
    end function rm_orthopoly_gen_laguerre_l_all
    function rm_orthopoly_gen_laguerre_l_all_f32(alpha, x, out, len, detail) &
      bind(C, name='rm_orthopoly_gen_laguerre_l_all_f32')
      import
      real(c_float), value :: alpha
      real(c_float), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gen_laguerre_l_all_f32
    end function rm_orthopoly_gen_laguerre_l_all_f32
    function rm_orthopoly_gegenbauer_c(n, lam, x, out, detail) &
      bind(C, name='rm_orthopoly_gegenbauer_c')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: lam
      real(c_double), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gegenbauer_c
    end function rm_orthopoly_gegenbauer_c
    function rm_orthopoly_gegenbauer_c_f32(n, lam, x, out, detail) &
      bind(C, name='rm_orthopoly_gegenbauer_c_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: lam
      real(c_float), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gegenbauer_c_f32
    end function rm_orthopoly_gegenbauer_c_f32
    function rm_orthopoly_gegenbauer_c_with_derivative(n, lam, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_gegenbauer_c_with_derivative')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: lam
      real(c_double), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gegenbauer_c_with_derivative
    end function rm_orthopoly_gegenbauer_c_with_derivative
    function rm_orthopoly_gegenbauer_c_with_derivative_f32(n, lam, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_gegenbauer_c_with_derivative_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: lam
      real(c_float), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gegenbauer_c_with_derivative_f32
    end function rm_orthopoly_gegenbauer_c_with_derivative_f32
    function rm_orthopoly_gegenbauer_c_all(lam, x, out, len, detail) &
      bind(C, name='rm_orthopoly_gegenbauer_c_all')
      import
      real(c_double), value :: lam
      real(c_double), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gegenbauer_c_all
    end function rm_orthopoly_gegenbauer_c_all
    function rm_orthopoly_gegenbauer_c_all_f32(lam, x, out, len, detail) &
      bind(C, name='rm_orthopoly_gegenbauer_c_all_f32')
      import
      real(c_float), value :: lam
      real(c_float), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gegenbauer_c_all_f32
    end function rm_orthopoly_gegenbauer_c_all_f32
    function rm_orthopoly_jacobi_p(n, alpha, beta, x, out, detail) &
      bind(C, name='rm_orthopoly_jacobi_p')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: alpha
      real(c_double), value :: beta
      real(c_double), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_jacobi_p
    end function rm_orthopoly_jacobi_p
    function rm_orthopoly_jacobi_p_f32(n, alpha, beta, x, out, detail) &
      bind(C, name='rm_orthopoly_jacobi_p_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: alpha
      real(c_float), value :: beta
      real(c_float), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_jacobi_p_f32
    end function rm_orthopoly_jacobi_p_f32
    function rm_orthopoly_jacobi_p_with_derivative(n, alpha, beta, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_jacobi_p_with_derivative')
      import
      integer(c_size_t), value :: n
      real(c_double), value :: alpha
      real(c_double), value :: beta
      real(c_double), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_jacobi_p_with_derivative
    end function rm_orthopoly_jacobi_p_with_derivative
    function rm_orthopoly_jacobi_p_with_derivative_f32(n, alpha, beta, x, value, derivative, detail) &
      bind(C, name='rm_orthopoly_jacobi_p_with_derivative_f32')
      import
      integer(c_size_t), value :: n
      real(c_float), value :: alpha
      real(c_float), value :: beta
      real(c_float), value :: x
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_jacobi_p_with_derivative_f32
    end function rm_orthopoly_jacobi_p_with_derivative_f32
    function rm_orthopoly_jacobi_p_all(alpha, beta, x, out, len, detail) &
      bind(C, name='rm_orthopoly_jacobi_p_all')
      import
      real(c_double), value :: alpha
      real(c_double), value :: beta
      real(c_double), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_jacobi_p_all
    end function rm_orthopoly_jacobi_p_all
    function rm_orthopoly_jacobi_p_all_f32(alpha, beta, x, out, len, detail) &
      bind(C, name='rm_orthopoly_jacobi_p_all_f32')
      import
      real(c_float), value :: alpha
      real(c_float), value :: beta
      real(c_float), value :: x
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_jacobi_p_all_f32
    end function rm_orthopoly_jacobi_p_all_f32
    function rm_orthopoly_family_check(family, a, b, detail) &
      bind(C, name='rm_orthopoly_family_check')
      import
      integer(c_int32_t), value :: family
      real(c_double), value :: a
      real(c_double), value :: b
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_family_check
    end function rm_orthopoly_family_check
    function rm_orthopoly_family_check_f32(family, a, b, detail) &
      bind(C, name='rm_orthopoly_family_check_f32')
      import
      integer(c_int32_t), value :: family
      real(c_float), value :: a
      real(c_float), value :: b
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_family_check_f32
    end function rm_orthopoly_family_check_f32
    function rm_orthopoly_family_support(family, a, b, lo, hi) &
      bind(C, name='rm_orthopoly_family_support')
      import
      integer(c_int32_t), value :: family
      real(c_double), value :: a
      real(c_double), value :: b
      type(c_ptr), value :: lo
      type(c_ptr), value :: hi
      integer(c_int32_t) :: rm_orthopoly_family_support
    end function rm_orthopoly_family_support
    function rm_orthopoly_family_support_f32(family, a, b, lo, hi) &
      bind(C, name='rm_orthopoly_family_support_f32')
      import
      integer(c_int32_t), value :: family
      real(c_float), value :: a
      real(c_float), value :: b
      type(c_ptr), value :: lo
      type(c_ptr), value :: hi
      integer(c_int32_t) :: rm_orthopoly_family_support_f32
    end function rm_orthopoly_family_support_f32
    function rm_orthopoly_family_is_symmetric(family, a, b, out) &
      bind(C, name='rm_orthopoly_family_is_symmetric')
      import
      integer(c_int32_t), value :: family
      real(c_double), value :: a
      real(c_double), value :: b
      type(c_ptr), value :: out
      integer(c_int32_t) :: rm_orthopoly_family_is_symmetric
    end function rm_orthopoly_family_is_symmetric
    function rm_orthopoly_family_is_symmetric_f32(family, a, b, out) &
      bind(C, name='rm_orthopoly_family_is_symmetric_f32')
      import
      integer(c_int32_t), value :: family
      real(c_float), value :: a
      real(c_float), value :: b
      type(c_ptr), value :: out
      integer(c_int32_t) :: rm_orthopoly_family_is_symmetric_f32
    end function rm_orthopoly_family_is_symmetric_f32
    function rm_orthopoly_recurrence_coefficients(family, a, b, k, alpha, beta, detail) &
      bind(C, name='rm_orthopoly_recurrence_coefficients')
      import
      integer(c_int32_t), value :: family
      real(c_double), value :: a
      real(c_double), value :: b
      integer(c_size_t), value :: k
      type(c_ptr), value :: alpha
      type(c_ptr), value :: beta
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_recurrence_coefficients
    end function rm_orthopoly_recurrence_coefficients
    function rm_orthopoly_recurrence_coefficients_f32(family, a, b, k, alpha, beta, detail) &
      bind(C, name='rm_orthopoly_recurrence_coefficients_f32')
      import
      integer(c_int32_t), value :: family
      real(c_float), value :: a
      real(c_float), value :: b
      integer(c_size_t), value :: k
      type(c_ptr), value :: alpha
      type(c_ptr), value :: beta
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_recurrence_coefficients_f32
    end function rm_orthopoly_recurrence_coefficients_f32
    function rm_orthopoly_recurrence_table(family, a, b, alpha, beta, len, detail) &
      bind(C, name='rm_orthopoly_recurrence_table')
      import
      integer(c_int32_t), value :: family
      real(c_double), value :: a
      real(c_double), value :: b
      type(c_ptr), value :: alpha
      type(c_ptr), value :: beta
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_recurrence_table
    end function rm_orthopoly_recurrence_table
    function rm_orthopoly_recurrence_table_f32(family, a, b, alpha, beta, len, detail) &
      bind(C, name='rm_orthopoly_recurrence_table_f32')
      import
      integer(c_int32_t), value :: family
      real(c_float), value :: a
      real(c_float), value :: b
      type(c_ptr), value :: alpha
      type(c_ptr), value :: beta
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_recurrence_table_f32
    end function rm_orthopoly_recurrence_table_f32
    function rm_orthopoly_chebyshev_series(coeffs, len, x, out, detail) &
      bind(C, name='rm_orthopoly_chebyshev_series')
      import
      type(c_ptr), value :: coeffs
      integer(c_size_t), value :: len
      real(c_double), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_chebyshev_series
    end function rm_orthopoly_chebyshev_series
    function rm_orthopoly_chebyshev_series_f32(coeffs, len, x, out, detail) &
      bind(C, name='rm_orthopoly_chebyshev_series_f32')
      import
      type(c_ptr), value :: coeffs
      integer(c_size_t), value :: len
      real(c_float), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_chebyshev_series_f32
    end function rm_orthopoly_chebyshev_series_f32
    function rm_orthopoly_legendre_series(coeffs, len, x, out, detail) &
      bind(C, name='rm_orthopoly_legendre_series')
      import
      type(c_ptr), value :: coeffs
      integer(c_size_t), value :: len
      real(c_double), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_legendre_series
    end function rm_orthopoly_legendre_series
    function rm_orthopoly_legendre_series_f32(coeffs, len, x, out, detail) &
      bind(C, name='rm_orthopoly_legendre_series_f32')
      import
      type(c_ptr), value :: coeffs
      integer(c_size_t), value :: len
      real(c_float), value :: x
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_legendre_series_f32
    end function rm_orthopoly_legendre_series_f32
    function rm_orthopoly_gauss_legendre(nodes, weights, n, detail) &
      bind(C, name='rm_orthopoly_gauss_legendre')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_legendre
    end function rm_orthopoly_gauss_legendre
    function rm_orthopoly_gauss_legendre_f32(nodes, weights, n, detail) &
      bind(C, name='rm_orthopoly_gauss_legendre_f32')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_legendre_f32
    end function rm_orthopoly_gauss_legendre_f32
    function rm_orthopoly_gauss_chebyshev_t(nodes, weights, n, detail) &
      bind(C, name='rm_orthopoly_gauss_chebyshev_t')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_chebyshev_t
    end function rm_orthopoly_gauss_chebyshev_t
    function rm_orthopoly_gauss_chebyshev_t_f32(nodes, weights, n, detail) &
      bind(C, name='rm_orthopoly_gauss_chebyshev_t_f32')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_chebyshev_t_f32
    end function rm_orthopoly_gauss_chebyshev_t_f32
    function rm_orthopoly_gauss_chebyshev_u(nodes, weights, n, detail) &
      bind(C, name='rm_orthopoly_gauss_chebyshev_u')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_chebyshev_u
    end function rm_orthopoly_gauss_chebyshev_u
    function rm_orthopoly_gauss_chebyshev_u_f32(nodes, weights, n, detail) &
      bind(C, name='rm_orthopoly_gauss_chebyshev_u_f32')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_chebyshev_u_f32
    end function rm_orthopoly_gauss_chebyshev_u_f32
    function rm_orthopoly_gauss_lobatto_legendre(nodes, weights, n, detail) &
      bind(C, name='rm_orthopoly_gauss_lobatto_legendre')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_lobatto_legendre
    end function rm_orthopoly_gauss_lobatto_legendre
    function rm_orthopoly_gauss_lobatto_legendre_f32(nodes, weights, n, detail) &
      bind(C, name='rm_orthopoly_gauss_lobatto_legendre_f32')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_lobatto_legendre_f32
    end function rm_orthopoly_gauss_lobatto_legendre_f32
    function rm_orthopoly_gauss_radau_legendre(nodes, weights, n, detail) &
      bind(C, name='rm_orthopoly_gauss_radau_legendre')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_radau_legendre
    end function rm_orthopoly_gauss_radau_legendre
    function rm_orthopoly_gauss_radau_legendre_f32(nodes, weights, n, detail) &
      bind(C, name='rm_orthopoly_gauss_radau_legendre_f32')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_radau_legendre_f32
    end function rm_orthopoly_gauss_radau_legendre_f32
    function rm_orthopoly_gauss_hermite(nodes, weights, work, n, detail) &
      bind(C, name='rm_orthopoly_gauss_hermite')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      type(c_ptr), value :: work
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_hermite
    end function rm_orthopoly_gauss_hermite
    function rm_orthopoly_gauss_hermite_f32(nodes, weights, work, n, detail) &
      bind(C, name='rm_orthopoly_gauss_hermite_f32')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      type(c_ptr), value :: work
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_hermite_f32
    end function rm_orthopoly_gauss_hermite_f32
    function rm_orthopoly_gauss_hermite_e(nodes, weights, work, n, detail) &
      bind(C, name='rm_orthopoly_gauss_hermite_e')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      type(c_ptr), value :: work
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_hermite_e
    end function rm_orthopoly_gauss_hermite_e
    function rm_orthopoly_gauss_hermite_e_f32(nodes, weights, work, n, detail) &
      bind(C, name='rm_orthopoly_gauss_hermite_e_f32')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      type(c_ptr), value :: work
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_hermite_e_f32
    end function rm_orthopoly_gauss_hermite_e_f32
    function rm_orthopoly_gauss_laguerre(nodes, weights, work, n, detail) &
      bind(C, name='rm_orthopoly_gauss_laguerre')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      type(c_ptr), value :: work
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_laguerre
    end function rm_orthopoly_gauss_laguerre
    function rm_orthopoly_gauss_laguerre_f32(nodes, weights, work, n, detail) &
      bind(C, name='rm_orthopoly_gauss_laguerre_f32')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      type(c_ptr), value :: work
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_laguerre_f32
    end function rm_orthopoly_gauss_laguerre_f32
    function rm_orthopoly_gauss_gen_laguerre(alpha, nodes, weights, work, n, detail) &
      bind(C, name='rm_orthopoly_gauss_gen_laguerre')
      import
      real(c_double), value :: alpha
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      type(c_ptr), value :: work
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_gen_laguerre
    end function rm_orthopoly_gauss_gen_laguerre
    function rm_orthopoly_gauss_gen_laguerre_f32(alpha, nodes, weights, work, n, detail) &
      bind(C, name='rm_orthopoly_gauss_gen_laguerre_f32')
      import
      real(c_float), value :: alpha
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      type(c_ptr), value :: work
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_gen_laguerre_f32
    end function rm_orthopoly_gauss_gen_laguerre_f32
    function rm_orthopoly_gauss_gegenbauer(lam, nodes, weights, work, n, detail) &
      bind(C, name='rm_orthopoly_gauss_gegenbauer')
      import
      real(c_double), value :: lam
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      type(c_ptr), value :: work
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_gegenbauer
    end function rm_orthopoly_gauss_gegenbauer
    function rm_orthopoly_gauss_gegenbauer_f32(lam, nodes, weights, work, n, detail) &
      bind(C, name='rm_orthopoly_gauss_gegenbauer_f32')
      import
      real(c_float), value :: lam
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      type(c_ptr), value :: work
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_gegenbauer_f32
    end function rm_orthopoly_gauss_gegenbauer_f32
    function rm_orthopoly_gauss_jacobi(alpha, beta, nodes, weights, work, n, detail) &
      bind(C, name='rm_orthopoly_gauss_jacobi')
      import
      real(c_double), value :: alpha
      real(c_double), value :: beta
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      type(c_ptr), value :: work
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_jacobi
    end function rm_orthopoly_gauss_jacobi
    function rm_orthopoly_gauss_jacobi_f32(alpha, beta, nodes, weights, work, n, detail) &
      bind(C, name='rm_orthopoly_gauss_jacobi_f32')
      import
      real(c_float), value :: alpha
      real(c_float), value :: beta
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      type(c_ptr), value :: work
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_jacobi_f32
    end function rm_orthopoly_gauss_jacobi_f32
    function rm_orthopoly_gauss_from_recurrence(alpha, beta, nodes, weights, work, n, detail) &
      bind(C, name='rm_orthopoly_gauss_from_recurrence')
      import
      type(c_ptr), value :: alpha
      type(c_ptr), value :: beta
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      type(c_ptr), value :: work
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_from_recurrence
    end function rm_orthopoly_gauss_from_recurrence
    function rm_orthopoly_gauss_from_recurrence_f32(alpha, beta, nodes, weights, work, n, detail) &
      bind(C, name='rm_orthopoly_gauss_from_recurrence_f32')
      import
      type(c_ptr), value :: alpha
      type(c_ptr), value :: beta
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      type(c_ptr), value :: work
      integer(c_size_t), value :: n
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_gauss_from_recurrence_f32
    end function rm_orthopoly_gauss_from_recurrence_f32
    function rm_orthopoly_stieltjes(nodes, weights, n, alpha, beta, m, work, detail) &
      bind(C, name='rm_orthopoly_stieltjes')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      integer(c_size_t), value :: n
      type(c_ptr), value :: alpha
      type(c_ptr), value :: beta
      integer(c_size_t), value :: m
      type(c_ptr), value :: work
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_stieltjes
    end function rm_orthopoly_stieltjes
    function rm_orthopoly_stieltjes_f32(nodes, weights, n, alpha, beta, m, work, detail) &
      bind(C, name='rm_orthopoly_stieltjes_f32')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      integer(c_size_t), value :: n
      type(c_ptr), value :: alpha
      type(c_ptr), value :: beta
      integer(c_size_t), value :: m
      type(c_ptr), value :: work
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_stieltjes_f32
    end function rm_orthopoly_stieltjes_f32
    function rm_orthopoly_lanczos(nodes, weights, n, alpha, beta, m, work, detail) &
      bind(C, name='rm_orthopoly_lanczos')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      integer(c_size_t), value :: n
      type(c_ptr), value :: alpha
      type(c_ptr), value :: beta
      integer(c_size_t), value :: m
      type(c_ptr), value :: work
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_lanczos
    end function rm_orthopoly_lanczos
    function rm_orthopoly_lanczos_f32(nodes, weights, n, alpha, beta, m, work, detail) &
      bind(C, name='rm_orthopoly_lanczos_f32')
      import
      type(c_ptr), value :: nodes
      type(c_ptr), value :: weights
      integer(c_size_t), value :: n
      type(c_ptr), value :: alpha
      type(c_ptr), value :: beta
      integer(c_size_t), value :: m
      type(c_ptr), value :: work
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_lanczos_f32
    end function rm_orthopoly_lanczos_f32
    function rm_orthopoly_status_name(status) &
      bind(C, name='rm_orthopoly_status_name')
      import
      integer(c_int32_t), value :: status
      type(c_ptr) :: rm_orthopoly_status_name
    end function rm_orthopoly_status_name
    function rm_orthopoly_version() &
      bind(C, name='rm_orthopoly_version')
      import
      type(c_ptr) :: rm_orthopoly_version
    end function rm_orthopoly_version
    function rm_orthopoly_max_order() &
      bind(C, name='rm_orthopoly_max_order')
      import
      integer(c_size_t) :: rm_orthopoly_max_order
    end function rm_orthopoly_max_order
  end interface
end module ricemath_orthopoly
