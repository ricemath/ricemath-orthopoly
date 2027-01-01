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
    character(kind=c_char) :: name(20)
    character(kind=c_char) :: reason(64)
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
  public :: rm_orthopoly_assoc_legendre_p
  public :: rm_orthopoly_assoc_legendre_p_f32
  public :: rm_orthopoly_assoc_legendre_p_with_dtheta
  public :: rm_orthopoly_assoc_legendre_p_with_dtheta_f32
  public :: rm_orthopoly_assoc_legendre_p_all
  public :: rm_orthopoly_assoc_legendre_p_all_f32
  public :: rm_orthopoly_assoc_legendre_p_orthonormal
  public :: rm_orthopoly_assoc_legendre_p_orthonormal_f32
  public :: rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta
  public :: rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32
  public :: rm_orthopoly_assoc_legendre_p_orthonormal_all
  public :: rm_orthopoly_assoc_legendre_p_orthonormal_all_f32
  public :: rm_orthopoly_assoc_legendre_p_schmidt
  public :: rm_orthopoly_assoc_legendre_p_schmidt_f32
  public :: rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta
  public :: rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32
  public :: rm_orthopoly_assoc_legendre_p_schmidt_all
  public :: rm_orthopoly_assoc_legendre_p_schmidt_all_f32
  public :: rm_orthopoly_complex_spherical_harmonic
  public :: rm_orthopoly_complex_spherical_harmonic_f32
  public :: rm_orthopoly_real_spherical_harmonic
  public :: rm_orthopoly_real_spherical_harmonic_f32
  public :: rm_orthopoly_zernike_radial
  public :: rm_orthopoly_zernike_radial_f32
  public :: rm_orthopoly_zernike_radial_with_derivative
  public :: rm_orthopoly_zernike_radial_with_derivative_f32
  public :: rm_orthopoly_zernike
  public :: rm_orthopoly_zernike_f32
  public :: rm_orthopoly_zernike_with_gradient
  public :: rm_orthopoly_zernike_with_gradient_f32
  public :: rm_orthopoly_zernike_wavefront
  public :: rm_orthopoly_zernike_wavefront_f32
  public :: rm_orthopoly_zernike_wavefront_with_gradient
  public :: rm_orthopoly_zernike_wavefront_with_gradient_f32
  public :: rm_orthopoly_zernike_fit
  public :: rm_orthopoly_zernike_fit_f32
  public :: rm_orthopoly_zernike_rms
  public :: rm_orthopoly_zernike_rms_f32
  public :: rm_orthopoly_zernike_rms_total
  public :: rm_orthopoly_zernike_rms_total_f32
  public :: rm_orthopoly_zernike_fit_work_len
  public :: rm_orthopoly_zernike_osa_to_nm
  public :: rm_orthopoly_zernike_noll_to_nm
  public :: rm_orthopoly_zernike_nm_to_osa
  public :: rm_orthopoly_zernike_nm_to_noll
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
    function rm_orthopoly_assoc_legendre_p(l, m, x, phase, out, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p')
      import
      integer(c_size_t), value :: l
      integer(c_size_t), value :: m
      real(c_double), value :: x
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p
    end function rm_orthopoly_assoc_legendre_p
    function rm_orthopoly_assoc_legendre_p_f32(l, m, x, phase, out, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_f32')
      import
      integer(c_size_t), value :: l
      integer(c_size_t), value :: m
      real(c_float), value :: x
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_f32
    end function rm_orthopoly_assoc_legendre_p_f32
    function rm_orthopoly_assoc_legendre_p_with_dtheta(l, m, theta, phase, value, dtheta, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_with_dtheta')
      import
      integer(c_size_t), value :: l
      integer(c_size_t), value :: m
      real(c_double), value :: theta
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: value
      type(c_ptr), value :: dtheta
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_with_dtheta
    end function rm_orthopoly_assoc_legendre_p_with_dtheta
    function rm_orthopoly_assoc_legendre_p_with_dtheta_f32(l, m, theta, phase, value, dtheta, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_with_dtheta_f32')
      import
      integer(c_size_t), value :: l
      integer(c_size_t), value :: m
      real(c_float), value :: theta
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: value
      type(c_ptr), value :: dtheta
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_with_dtheta_f32
    end function rm_orthopoly_assoc_legendre_p_with_dtheta_f32
    function rm_orthopoly_assoc_legendre_p_all(lmax, x, phase, out, len, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_all')
      import
      integer(c_size_t), value :: lmax
      real(c_double), value :: x
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_all
    end function rm_orthopoly_assoc_legendre_p_all
    function rm_orthopoly_assoc_legendre_p_all_f32(lmax, x, phase, out, len, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_all_f32')
      import
      integer(c_size_t), value :: lmax
      real(c_float), value :: x
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_all_f32
    end function rm_orthopoly_assoc_legendre_p_all_f32
    function rm_orthopoly_assoc_legendre_p_orthonormal(l, m, x, phase, out, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_orthonormal')
      import
      integer(c_size_t), value :: l
      integer(c_size_t), value :: m
      real(c_double), value :: x
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_orthonormal
    end function rm_orthopoly_assoc_legendre_p_orthonormal
    function rm_orthopoly_assoc_legendre_p_orthonormal_f32(l, m, x, phase, out, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_orthonormal_f32')
      import
      integer(c_size_t), value :: l
      integer(c_size_t), value :: m
      real(c_float), value :: x
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_orthonormal_f32
    end function rm_orthopoly_assoc_legendre_p_orthonormal_f32
    function rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta(l, m, theta, phase, value, dtheta, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta')
      import
      integer(c_size_t), value :: l
      integer(c_size_t), value :: m
      real(c_double), value :: theta
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: value
      type(c_ptr), value :: dtheta
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta
    end function rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta
    function rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32(l, m, theta, phase, value, dtheta, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32')
      import
      integer(c_size_t), value :: l
      integer(c_size_t), value :: m
      real(c_float), value :: theta
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: value
      type(c_ptr), value :: dtheta
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32
    end function rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32
    function rm_orthopoly_assoc_legendre_p_orthonormal_all(lmax, x, phase, out, len, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_orthonormal_all')
      import
      integer(c_size_t), value :: lmax
      real(c_double), value :: x
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_orthonormal_all
    end function rm_orthopoly_assoc_legendre_p_orthonormal_all
    function rm_orthopoly_assoc_legendre_p_orthonormal_all_f32(lmax, x, phase, out, len, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_orthonormal_all_f32')
      import
      integer(c_size_t), value :: lmax
      real(c_float), value :: x
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_orthonormal_all_f32
    end function rm_orthopoly_assoc_legendre_p_orthonormal_all_f32
    function rm_orthopoly_assoc_legendre_p_schmidt(l, m, x, phase, out, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_schmidt')
      import
      integer(c_size_t), value :: l
      integer(c_size_t), value :: m
      real(c_double), value :: x
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_schmidt
    end function rm_orthopoly_assoc_legendre_p_schmidt
    function rm_orthopoly_assoc_legendre_p_schmidt_f32(l, m, x, phase, out, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_schmidt_f32')
      import
      integer(c_size_t), value :: l
      integer(c_size_t), value :: m
      real(c_float), value :: x
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_schmidt_f32
    end function rm_orthopoly_assoc_legendre_p_schmidt_f32
    function rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta(l, m, theta, phase, value, dtheta, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta')
      import
      integer(c_size_t), value :: l
      integer(c_size_t), value :: m
      real(c_double), value :: theta
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: value
      type(c_ptr), value :: dtheta
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta
    end function rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta
    function rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32(l, m, theta, phase, value, dtheta, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32')
      import
      integer(c_size_t), value :: l
      integer(c_size_t), value :: m
      real(c_float), value :: theta
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: value
      type(c_ptr), value :: dtheta
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32
    end function rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32
    function rm_orthopoly_assoc_legendre_p_schmidt_all(lmax, x, phase, out, len, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_schmidt_all')
      import
      integer(c_size_t), value :: lmax
      real(c_double), value :: x
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_schmidt_all
    end function rm_orthopoly_assoc_legendre_p_schmidt_all
    function rm_orthopoly_assoc_legendre_p_schmidt_all_f32(lmax, x, phase, out, len, detail) &
      bind(C, name='rm_orthopoly_assoc_legendre_p_schmidt_all_f32')
      import
      integer(c_size_t), value :: lmax
      real(c_float), value :: x
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: out
      integer(c_size_t), value :: len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_assoc_legendre_p_schmidt_all_f32
    end function rm_orthopoly_assoc_legendre_p_schmidt_all_f32
    function rm_orthopoly_complex_spherical_harmonic(l, m, theta, phi, phase, re, im, detail) &
      bind(C, name='rm_orthopoly_complex_spherical_harmonic')
      import
      integer(c_size_t), value :: l
      integer(c_ptrdiff_t), value :: m
      real(c_double), value :: theta
      real(c_double), value :: phi
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: re
      type(c_ptr), value :: im
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_complex_spherical_harmonic
    end function rm_orthopoly_complex_spherical_harmonic
    function rm_orthopoly_complex_spherical_harmonic_f32(l, m, theta, phi, phase, re, im, detail) &
      bind(C, name='rm_orthopoly_complex_spherical_harmonic_f32')
      import
      integer(c_size_t), value :: l
      integer(c_ptrdiff_t), value :: m
      real(c_float), value :: theta
      real(c_float), value :: phi
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: re
      type(c_ptr), value :: im
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_complex_spherical_harmonic_f32
    end function rm_orthopoly_complex_spherical_harmonic_f32
    function rm_orthopoly_real_spherical_harmonic(l, m, theta, phi, phase, out, detail) &
      bind(C, name='rm_orthopoly_real_spherical_harmonic')
      import
      integer(c_size_t), value :: l
      integer(c_ptrdiff_t), value :: m
      real(c_double), value :: theta
      real(c_double), value :: phi
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_real_spherical_harmonic
    end function rm_orthopoly_real_spherical_harmonic
    function rm_orthopoly_real_spherical_harmonic_f32(l, m, theta, phi, phase, out, detail) &
      bind(C, name='rm_orthopoly_real_spherical_harmonic_f32')
      import
      integer(c_size_t), value :: l
      integer(c_ptrdiff_t), value :: m
      real(c_float), value :: theta
      real(c_float), value :: phi
      integer(c_int32_t), value :: phase
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_real_spherical_harmonic_f32
    end function rm_orthopoly_real_spherical_harmonic_f32
    function rm_orthopoly_zernike_radial(n, m, rho, out, detail) &
      bind(C, name='rm_orthopoly_zernike_radial')
      import
      integer(c_size_t), value :: n
      integer(c_ptrdiff_t), value :: m
      real(c_double), value :: rho
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_radial
    end function rm_orthopoly_zernike_radial
    function rm_orthopoly_zernike_radial_f32(n, m, rho, out, detail) &
      bind(C, name='rm_orthopoly_zernike_radial_f32')
      import
      integer(c_size_t), value :: n
      integer(c_ptrdiff_t), value :: m
      real(c_float), value :: rho
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_radial_f32
    end function rm_orthopoly_zernike_radial_f32
    function rm_orthopoly_zernike_radial_with_derivative(n, m, rho, value, derivative, detail) &
      bind(C, name='rm_orthopoly_zernike_radial_with_derivative')
      import
      integer(c_size_t), value :: n
      integer(c_ptrdiff_t), value :: m
      real(c_double), value :: rho
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_radial_with_derivative
    end function rm_orthopoly_zernike_radial_with_derivative
    function rm_orthopoly_zernike_radial_with_derivative_f32(n, m, rho, value, derivative, detail) &
      bind(C, name='rm_orthopoly_zernike_radial_with_derivative_f32')
      import
      integer(c_size_t), value :: n
      integer(c_ptrdiff_t), value :: m
      real(c_float), value :: rho
      type(c_ptr), value :: value
      type(c_ptr), value :: derivative
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_radial_with_derivative_f32
    end function rm_orthopoly_zernike_radial_with_derivative_f32
    function rm_orthopoly_zernike(n, m, rho, theta, norm, out, detail) &
      bind(C, name='rm_orthopoly_zernike')
      import
      integer(c_size_t), value :: n
      integer(c_ptrdiff_t), value :: m
      real(c_double), value :: rho
      real(c_double), value :: theta
      integer(c_int32_t), value :: norm
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike
    end function rm_orthopoly_zernike
    function rm_orthopoly_zernike_f32(n, m, rho, theta, norm, out, detail) &
      bind(C, name='rm_orthopoly_zernike_f32')
      import
      integer(c_size_t), value :: n
      integer(c_ptrdiff_t), value :: m
      real(c_float), value :: rho
      real(c_float), value :: theta
      integer(c_int32_t), value :: norm
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_f32
    end function rm_orthopoly_zernike_f32
    function rm_orthopoly_zernike_with_gradient(n, m, x, y, norm, value, dx, dy, detail) &
      bind(C, name='rm_orthopoly_zernike_with_gradient')
      import
      integer(c_size_t), value :: n
      integer(c_ptrdiff_t), value :: m
      real(c_double), value :: x
      real(c_double), value :: y
      integer(c_int32_t), value :: norm
      type(c_ptr), value :: value
      type(c_ptr), value :: dx
      type(c_ptr), value :: dy
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_with_gradient
    end function rm_orthopoly_zernike_with_gradient
    function rm_orthopoly_zernike_with_gradient_f32(n, m, x, y, norm, value, dx, dy, detail) &
      bind(C, name='rm_orthopoly_zernike_with_gradient_f32')
      import
      integer(c_size_t), value :: n
      integer(c_ptrdiff_t), value :: m
      real(c_float), value :: x
      real(c_float), value :: y
      integer(c_int32_t), value :: norm
      type(c_ptr), value :: value
      type(c_ptr), value :: dx
      type(c_ptr), value :: dy
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_with_gradient_f32
    end function rm_orthopoly_zernike_with_gradient_f32
    function rm_orthopoly_zernike_wavefront(coeffs, ncoeffs, order, norm, rho, theta, out, detail) &
      bind(C, name='rm_orthopoly_zernike_wavefront')
      import
      type(c_ptr), value :: coeffs
      integer(c_size_t), value :: ncoeffs
      integer(c_int32_t), value :: order
      integer(c_int32_t), value :: norm
      real(c_double), value :: rho
      real(c_double), value :: theta
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_wavefront
    end function rm_orthopoly_zernike_wavefront
    function rm_orthopoly_zernike_wavefront_f32(coeffs, ncoeffs, order, norm, rho, theta, out, detail) &
      bind(C, name='rm_orthopoly_zernike_wavefront_f32')
      import
      type(c_ptr), value :: coeffs
      integer(c_size_t), value :: ncoeffs
      integer(c_int32_t), value :: order
      integer(c_int32_t), value :: norm
      real(c_float), value :: rho
      real(c_float), value :: theta
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_wavefront_f32
    end function rm_orthopoly_zernike_wavefront_f32
    function rm_orthopoly_zernike_wavefront_with_gradient(coeffs, ncoeffs, order, norm, x, y, value, dx, dy, detail) &
      bind(C, name='rm_orthopoly_zernike_wavefront_with_gradient')
      import
      type(c_ptr), value :: coeffs
      integer(c_size_t), value :: ncoeffs
      integer(c_int32_t), value :: order
      integer(c_int32_t), value :: norm
      real(c_double), value :: x
      real(c_double), value :: y
      type(c_ptr), value :: value
      type(c_ptr), value :: dx
      type(c_ptr), value :: dy
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_wavefront_with_gradient
    end function rm_orthopoly_zernike_wavefront_with_gradient
    function rm_orthopoly_zernike_wavefront_with_gradient_f32(coeffs, ncoeffs, order, norm, x, y, value, dx, dy, detail) &
      bind(C, name='rm_orthopoly_zernike_wavefront_with_gradient_f32')
      import
      type(c_ptr), value :: coeffs
      integer(c_size_t), value :: ncoeffs
      integer(c_int32_t), value :: order
      integer(c_int32_t), value :: norm
      real(c_float), value :: x
      real(c_float), value :: y
      type(c_ptr), value :: value
      type(c_ptr), value :: dx
      type(c_ptr), value :: dy
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_wavefront_with_gradient_f32
    end function rm_orthopoly_zernike_wavefront_with_gradient_f32
    function rm_orthopoly_zernike_fit(order, norm, xs, ys, values, npoints, coeffs, ncoeffs, work, nwork, detail) &
      bind(C, name='rm_orthopoly_zernike_fit')
      import
      integer(c_int32_t), value :: order
      integer(c_int32_t), value :: norm
      type(c_ptr), value :: xs
      type(c_ptr), value :: ys
      type(c_ptr), value :: values
      integer(c_size_t), value :: npoints
      type(c_ptr), value :: coeffs
      integer(c_size_t), value :: ncoeffs
      type(c_ptr), value :: work
      integer(c_size_t), value :: nwork
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_fit
    end function rm_orthopoly_zernike_fit
    function rm_orthopoly_zernike_fit_f32(order, norm, xs, ys, values, npoints, coeffs, ncoeffs, work, nwork, detail) &
      bind(C, name='rm_orthopoly_zernike_fit_f32')
      import
      integer(c_int32_t), value :: order
      integer(c_int32_t), value :: norm
      type(c_ptr), value :: xs
      type(c_ptr), value :: ys
      type(c_ptr), value :: values
      integer(c_size_t), value :: npoints
      type(c_ptr), value :: coeffs
      integer(c_size_t), value :: ncoeffs
      type(c_ptr), value :: work
      integer(c_size_t), value :: nwork
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_fit_f32
    end function rm_orthopoly_zernike_fit_f32
    function rm_orthopoly_zernike_rms(coeffs, ncoeffs, order, norm, out, detail) &
      bind(C, name='rm_orthopoly_zernike_rms')
      import
      type(c_ptr), value :: coeffs
      integer(c_size_t), value :: ncoeffs
      integer(c_int32_t), value :: order
      integer(c_int32_t), value :: norm
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_rms
    end function rm_orthopoly_zernike_rms
    function rm_orthopoly_zernike_rms_f32(coeffs, ncoeffs, order, norm, out, detail) &
      bind(C, name='rm_orthopoly_zernike_rms_f32')
      import
      type(c_ptr), value :: coeffs
      integer(c_size_t), value :: ncoeffs
      integer(c_int32_t), value :: order
      integer(c_int32_t), value :: norm
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_rms_f32
    end function rm_orthopoly_zernike_rms_f32
    function rm_orthopoly_zernike_rms_total(coeffs, ncoeffs, order, norm, out, detail) &
      bind(C, name='rm_orthopoly_zernike_rms_total')
      import
      type(c_ptr), value :: coeffs
      integer(c_size_t), value :: ncoeffs
      integer(c_int32_t), value :: order
      integer(c_int32_t), value :: norm
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_rms_total
    end function rm_orthopoly_zernike_rms_total
    function rm_orthopoly_zernike_rms_total_f32(coeffs, ncoeffs, order, norm, out, detail) &
      bind(C, name='rm_orthopoly_zernike_rms_total_f32')
      import
      type(c_ptr), value :: coeffs
      integer(c_size_t), value :: ncoeffs
      integer(c_int32_t), value :: order
      integer(c_int32_t), value :: norm
      type(c_ptr), value :: out
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_rms_total_f32
    end function rm_orthopoly_zernike_rms_total_f32
    function rm_orthopoly_zernike_fit_work_len(ncoeffs) &
      bind(C, name='rm_orthopoly_zernike_fit_work_len')
      import
      integer(c_size_t), value :: ncoeffs
      integer(c_size_t) :: rm_orthopoly_zernike_fit_work_len
    end function rm_orthopoly_zernike_fit_work_len
    function rm_orthopoly_zernike_osa_to_nm(j, n, m, detail) &
      bind(C, name='rm_orthopoly_zernike_osa_to_nm')
      import
      integer(c_size_t), value :: j
      type(c_ptr), value :: n
      type(c_ptr), value :: m
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_osa_to_nm
    end function rm_orthopoly_zernike_osa_to_nm
    function rm_orthopoly_zernike_noll_to_nm(j, n, m, detail) &
      bind(C, name='rm_orthopoly_zernike_noll_to_nm')
      import
      integer(c_size_t), value :: j
      type(c_ptr), value :: n
      type(c_ptr), value :: m
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_noll_to_nm
    end function rm_orthopoly_zernike_noll_to_nm
    function rm_orthopoly_zernike_nm_to_osa(n, m, j, detail) &
      bind(C, name='rm_orthopoly_zernike_nm_to_osa')
      import
      integer(c_size_t), value :: n
      integer(c_ptrdiff_t), value :: m
      type(c_ptr), value :: j
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_nm_to_osa
    end function rm_orthopoly_zernike_nm_to_osa
    function rm_orthopoly_zernike_nm_to_noll(n, m, j, detail) &
      bind(C, name='rm_orthopoly_zernike_nm_to_noll')
      import
      integer(c_size_t), value :: n
      integer(c_ptrdiff_t), value :: m
      type(c_ptr), value :: j
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_orthopoly_zernike_nm_to_noll
    end function rm_orthopoly_zernike_nm_to_noll
  end interface
  ! BEGIN GENERATED MEASURED REGION (tools/gen_fortran_measured.py)
  type, public :: rm_measured
    real(c_double) :: value = 0, std_dev = 0
  end type rm_measured
  type, public :: rm_measured_result
    real(c_double) :: value = 0, std_dev = 0
    integer(c_int32_t) :: note = 0
    real(c_double) :: grad(3) = 0
  end type rm_measured_result
  type, public :: rm_measured_f32
    real(c_float) :: value = 0, std_dev = 0
  end type rm_measured_f32
  type, public :: rm_measured_result_f32
    real(c_float) :: value = 0, std_dev = 0
    integer(c_int32_t) :: note = 0
    real(c_float) :: grad(3) = 0
  end type rm_measured_result_f32
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_BAD_STD_DEV = 10_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_BAD_CORRELATION = 11_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_UNAVAILABLE = 12_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_NOTE_NONE = 0_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_NOTE_NEAR_LIMIT = 1_c_int32_t
  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_NOTE_UNAVAILABLE = 2_c_int32_t
  public :: rm_orthopoly_note_text, rm_orthopoly_note_kind, rm_orthopoly_note_input
  interface
    function c_note_text(note) bind(C, name='rm_orthopoly_note_text')
      import
      integer(c_int32_t), value :: note
      type(c_ptr) :: c_note_text
    end function c_note_text
    function c_recurrence_coefficients(family, k, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_recurrence_coefficients_propagate')
      import
      integer(c_int32_t), value :: family
      integer(c_size_t), value :: k
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_recurrence_coefficients
    end function c_recurrence_coefficients
    function c_recurrence_coefficients_f32(family, k, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_recurrence_coefficients_propagate_f32')
      import
      integer(c_int32_t), value :: family
      integer(c_size_t), value :: k
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_recurrence_coefficients_f32
    end function c_recurrence_coefficients_f32
    function c_legendre_p(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_legendre_p_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_legendre_p
    end function c_legendre_p
    function c_legendre_p_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_legendre_p_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_legendre_p_f32
    end function c_legendre_p_f32
    function c_legendre_p_with_derivative(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_legendre_p_with_derivative_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_legendre_p_with_derivative
    end function c_legendre_p_with_derivative
    function c_legendre_p_with_derivative_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_legendre_p_with_derivative_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_legendre_p_with_derivative_f32
    end function c_legendre_p_with_derivative_f32
    function c_chebyshev_t(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_chebyshev_t_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_chebyshev_t
    end function c_chebyshev_t
    function c_chebyshev_t_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_chebyshev_t_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_chebyshev_t_f32
    end function c_chebyshev_t_f32
    function c_chebyshev_t_with_derivative(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_chebyshev_t_with_derivative_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_chebyshev_t_with_derivative
    end function c_chebyshev_t_with_derivative
    function c_chebyshev_t_with_derivative_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_chebyshev_t_with_derivative_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_chebyshev_t_with_derivative_f32
    end function c_chebyshev_t_with_derivative_f32
    function c_chebyshev_u(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_chebyshev_u_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_chebyshev_u
    end function c_chebyshev_u
    function c_chebyshev_u_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_chebyshev_u_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_chebyshev_u_f32
    end function c_chebyshev_u_f32
    function c_chebyshev_u_with_derivative(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_chebyshev_u_with_derivative_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_chebyshev_u_with_derivative
    end function c_chebyshev_u_with_derivative
    function c_chebyshev_u_with_derivative_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_chebyshev_u_with_derivative_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_chebyshev_u_with_derivative_f32
    end function c_chebyshev_u_with_derivative_f32
    function c_hermite_h(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_hermite_h_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_hermite_h
    end function c_hermite_h
    function c_hermite_h_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_hermite_h_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_hermite_h_f32
    end function c_hermite_h_f32
    function c_hermite_h_with_derivative(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_hermite_h_with_derivative_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_hermite_h_with_derivative
    end function c_hermite_h_with_derivative
    function c_hermite_h_with_derivative_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_hermite_h_with_derivative_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_hermite_h_with_derivative_f32
    end function c_hermite_h_with_derivative_f32
    function c_hermite_he(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_hermite_he_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_hermite_he
    end function c_hermite_he
    function c_hermite_he_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_hermite_he_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_hermite_he_f32
    end function c_hermite_he_f32
    function c_hermite_he_with_derivative(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_hermite_he_with_derivative_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_hermite_he_with_derivative
    end function c_hermite_he_with_derivative
    function c_hermite_he_with_derivative_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_hermite_he_with_derivative_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_hermite_he_with_derivative_f32
    end function c_hermite_he_with_derivative_f32
    function c_laguerre_l(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_laguerre_l_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_laguerre_l
    end function c_laguerre_l
    function c_laguerre_l_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_laguerre_l_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_laguerre_l_f32
    end function c_laguerre_l_f32
    function c_laguerre_l_with_derivative(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_laguerre_l_with_derivative_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_laguerre_l_with_derivative
    end function c_laguerre_l_with_derivative
    function c_laguerre_l_with_derivative_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_laguerre_l_with_derivative_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_laguerre_l_with_derivative_f32
    end function c_laguerre_l_with_derivative_f32
    function c_gen_laguerre_l(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_gen_laguerre_l_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_gen_laguerre_l
    end function c_gen_laguerre_l
    function c_gen_laguerre_l_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_gen_laguerre_l_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_gen_laguerre_l_f32
    end function c_gen_laguerre_l_f32
    function c_gen_laguerre_l_with_derivative(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_gen_laguerre_l_with_derivative_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_gen_laguerre_l_with_derivative
    end function c_gen_laguerre_l_with_derivative
    function c_gen_laguerre_l_with_derivative_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_gen_laguerre_l_with_derivative_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_gen_laguerre_l_with_derivative_f32
    end function c_gen_laguerre_l_with_derivative_f32
    function c_gegenbauer_c(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_gegenbauer_c_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_gegenbauer_c
    end function c_gegenbauer_c
    function c_gegenbauer_c_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_gegenbauer_c_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_gegenbauer_c_f32
    end function c_gegenbauer_c_f32
    function c_gegenbauer_c_with_derivative(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_gegenbauer_c_with_derivative_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_gegenbauer_c_with_derivative
    end function c_gegenbauer_c_with_derivative
    function c_gegenbauer_c_with_derivative_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_gegenbauer_c_with_derivative_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_gegenbauer_c_with_derivative_f32
    end function c_gegenbauer_c_with_derivative_f32
    function c_jacobi_p(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_jacobi_p_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_jacobi_p
    end function c_jacobi_p
    function c_jacobi_p_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_jacobi_p_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_jacobi_p_f32
    end function c_jacobi_p_f32
    function c_jacobi_p_with_derivative(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_jacobi_p_with_derivative_propagate')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_jacobi_p_with_derivative
    end function c_jacobi_p_with_derivative
    function c_jacobi_p_with_derivative_f32(n, v, u, r, ov, ou, on, og, detail) &
      bind(C, name='rm_orthopoly_jacobi_p_with_derivative_propagate_f32')
      import
      integer(c_size_t), value :: n
      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail
      integer(c_int32_t) :: c_jacobi_p_with_derivative_f32
    end function c_jacobi_p_with_derivative_f32
  end interface
  interface rm_orthopoly_legendre_p
    procedure :: rm_orthopoly_legendre_p
    module procedure rm_orthopoly_legendre_p_measured
  end interface
  interface rm_orthopoly_legendre_p_f32
    procedure :: rm_orthopoly_legendre_p_f32
    module procedure rm_orthopoly_legendre_p_f32_measured
  end interface
  interface rm_orthopoly_legendre_p_with_derivative
    procedure :: rm_orthopoly_legendre_p_with_derivative
    module procedure rm_orthopoly_legendre_p_with_derivative_measured
  end interface
  interface rm_orthopoly_legendre_p_with_derivative_f32
    procedure :: rm_orthopoly_legendre_p_with_derivative_f32
    module procedure rm_orthopoly_legendre_p_with_derivative_f32_measured
  end interface
  interface rm_orthopoly_chebyshev_t
    procedure :: rm_orthopoly_chebyshev_t
    module procedure rm_orthopoly_chebyshev_t_measured
  end interface
  interface rm_orthopoly_chebyshev_t_f32
    procedure :: rm_orthopoly_chebyshev_t_f32
    module procedure rm_orthopoly_chebyshev_t_f32_measured
  end interface
  interface rm_orthopoly_chebyshev_t_with_derivative
    procedure :: rm_orthopoly_chebyshev_t_with_derivative
    module procedure rm_orthopoly_chebyshev_t_with_derivative_measured
  end interface
  interface rm_orthopoly_chebyshev_t_with_derivative_f32
    procedure :: rm_orthopoly_chebyshev_t_with_derivative_f32
    module procedure rm_orthopoly_chebyshev_t_with_derivative_f32_measured
  end interface
  interface rm_orthopoly_chebyshev_u
    procedure :: rm_orthopoly_chebyshev_u
    module procedure rm_orthopoly_chebyshev_u_measured
  end interface
  interface rm_orthopoly_chebyshev_u_f32
    procedure :: rm_orthopoly_chebyshev_u_f32
    module procedure rm_orthopoly_chebyshev_u_f32_measured
  end interface
  interface rm_orthopoly_chebyshev_u_with_derivative
    procedure :: rm_orthopoly_chebyshev_u_with_derivative
    module procedure rm_orthopoly_chebyshev_u_with_derivative_measured
  end interface
  interface rm_orthopoly_chebyshev_u_with_derivative_f32
    procedure :: rm_orthopoly_chebyshev_u_with_derivative_f32
    module procedure rm_orthopoly_chebyshev_u_with_derivative_f32_measured
  end interface
  interface rm_orthopoly_hermite_h
    procedure :: rm_orthopoly_hermite_h
    module procedure rm_orthopoly_hermite_h_measured
  end interface
  interface rm_orthopoly_hermite_h_f32
    procedure :: rm_orthopoly_hermite_h_f32
    module procedure rm_orthopoly_hermite_h_f32_measured
  end interface
  interface rm_orthopoly_hermite_h_with_derivative
    procedure :: rm_orthopoly_hermite_h_with_derivative
    module procedure rm_orthopoly_hermite_h_with_derivative_measured
  end interface
  interface rm_orthopoly_hermite_h_with_derivative_f32
    procedure :: rm_orthopoly_hermite_h_with_derivative_f32
    module procedure rm_orthopoly_hermite_h_with_derivative_f32_measured
  end interface
  interface rm_orthopoly_hermite_he
    procedure :: rm_orthopoly_hermite_he
    module procedure rm_orthopoly_hermite_he_measured
  end interface
  interface rm_orthopoly_hermite_he_f32
    procedure :: rm_orthopoly_hermite_he_f32
    module procedure rm_orthopoly_hermite_he_f32_measured
  end interface
  interface rm_orthopoly_hermite_he_with_derivative
    procedure :: rm_orthopoly_hermite_he_with_derivative
    module procedure rm_orthopoly_hermite_he_with_derivative_measured
  end interface
  interface rm_orthopoly_hermite_he_with_derivative_f32
    procedure :: rm_orthopoly_hermite_he_with_derivative_f32
    module procedure rm_orthopoly_hermite_he_with_derivative_f32_measured
  end interface
  interface rm_orthopoly_laguerre_l
    procedure :: rm_orthopoly_laguerre_l
    module procedure rm_orthopoly_laguerre_l_measured
  end interface
  interface rm_orthopoly_laguerre_l_f32
    procedure :: rm_orthopoly_laguerre_l_f32
    module procedure rm_orthopoly_laguerre_l_f32_measured
  end interface
  interface rm_orthopoly_laguerre_l_with_derivative
    procedure :: rm_orthopoly_laguerre_l_with_derivative
    module procedure rm_orthopoly_laguerre_l_with_derivative_measured
  end interface
  interface rm_orthopoly_laguerre_l_with_derivative_f32
    procedure :: rm_orthopoly_laguerre_l_with_derivative_f32
    module procedure rm_orthopoly_laguerre_l_with_derivative_f32_measured
  end interface
  interface rm_orthopoly_gen_laguerre_l
    procedure :: rm_orthopoly_gen_laguerre_l
    module procedure rm_orthopoly_gen_laguerre_l_measured
  end interface
  interface rm_orthopoly_gen_laguerre_l_f32
    procedure :: rm_orthopoly_gen_laguerre_l_f32
    module procedure rm_orthopoly_gen_laguerre_l_f32_measured
  end interface
  interface rm_orthopoly_gen_laguerre_l_with_derivative
    procedure :: rm_orthopoly_gen_laguerre_l_with_derivative
    module procedure rm_orthopoly_gen_laguerre_l_with_derivative_measured
  end interface
  interface rm_orthopoly_gen_laguerre_l_with_derivative_f32
    procedure :: rm_orthopoly_gen_laguerre_l_with_derivative_f32
    module procedure rm_orthopoly_gen_laguerre_l_with_derivative_f32_measured
  end interface
  interface rm_orthopoly_recurrence_coefficients
    procedure :: rm_orthopoly_recurrence_coefficients
    module procedure rm_orthopoly_recurrence_coefficients_measured
  end interface
  interface rm_orthopoly_recurrence_coefficients_f32
    procedure :: rm_orthopoly_recurrence_coefficients_f32
    module procedure rm_orthopoly_recurrence_coefficients_f32_measured
  end interface
  interface rm_orthopoly_gegenbauer_c
    procedure :: rm_orthopoly_gegenbauer_c
    module procedure rm_orthopoly_gegenbauer_c_measured
  end interface
  interface rm_orthopoly_gegenbauer_c_f32
    procedure :: rm_orthopoly_gegenbauer_c_f32
    module procedure rm_orthopoly_gegenbauer_c_f32_measured
  end interface
  interface rm_orthopoly_gegenbauer_c_with_derivative
    procedure :: rm_orthopoly_gegenbauer_c_with_derivative
    module procedure rm_orthopoly_gegenbauer_c_with_derivative_measured
  end interface
  interface rm_orthopoly_gegenbauer_c_with_derivative_f32
    procedure :: rm_orthopoly_gegenbauer_c_with_derivative_f32
    module procedure rm_orthopoly_gegenbauer_c_with_derivative_f32_measured
  end interface
  interface rm_orthopoly_jacobi_p
    procedure :: rm_orthopoly_jacobi_p
    module procedure rm_orthopoly_jacobi_p_measured
  end interface
  interface rm_orthopoly_jacobi_p_f32
    procedure :: rm_orthopoly_jacobi_p_f32
    module procedure rm_orthopoly_jacobi_p_f32_measured
  end interface
  interface rm_orthopoly_jacobi_p_with_derivative
    procedure :: rm_orthopoly_jacobi_p_with_derivative
    module procedure rm_orthopoly_jacobi_p_with_derivative_measured
  end interface
  interface rm_orthopoly_jacobi_p_with_derivative_f32
    procedure :: rm_orthopoly_jacobi_p_with_derivative_f32
    module procedure rm_orthopoly_jacobi_p_with_derivative_f32_measured
  end interface
contains
  function rm_orthopoly_note_kind(note) result(kind)
    integer(c_int32_t), intent(in) :: note
    integer(c_int32_t) :: kind
    kind = iand(note, 255_c_int32_t)
  end function rm_orthopoly_note_kind
  function rm_orthopoly_note_input(note) result(index)
    integer(c_int32_t), intent(in) :: note
    integer(c_int32_t) :: index
    index = ishft(note, -8)
  end function rm_orthopoly_note_input
  function rm_orthopoly_note_text(note) result(text)
    integer(c_int32_t), intent(in) :: note
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: s(:)
    type(c_ptr) :: p
    integer :: i, k
    p = c_note_text(note)
    if (.not. c_associated(p)) then
      text = ''
      return
    end if
    call c_f_pointer(p, s, [256])
    k = 0
    do while (k < 256)
      if (s(k + 1) == c_null_char) exit
      k = k + 1
    end do
    allocate (character(len=k) :: text)
    do i = 1, k
      text(i:i) = s(i)
    end do
  end function rm_orthopoly_note_text
  function rm_orthopoly_legendre_p_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: x
    type(rm_measured_result), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(1), u(1), r(1)
    real(c_double), target :: ov(1), ou(1), og(1)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_legendre_p(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_legendre_p_measured
  function rm_orthopoly_legendre_p_f32_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: x
    type(rm_measured_result_f32), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(1), u(1), r(1)
    real(c_float), target :: ov(1), ou(1), og(1)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_legendre_p_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_legendre_p_f32_measured
  function rm_orthopoly_legendre_p_with_derivative_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: x
    type(rm_measured_result), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(1), u(1), r(1)
    real(c_double), target :: ov(2), ou(2), og(2)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_legendre_p_with_derivative(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_legendre_p_with_derivative_measured
  function rm_orthopoly_legendre_p_with_derivative_f32_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: x
    type(rm_measured_result_f32), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(1), u(1), r(1)
    real(c_float), target :: ov(2), ou(2), og(2)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_legendre_p_with_derivative_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_legendre_p_with_derivative_f32_measured
  function rm_orthopoly_chebyshev_t_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: x
    type(rm_measured_result), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(1), u(1), r(1)
    real(c_double), target :: ov(1), ou(1), og(1)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_chebyshev_t(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_chebyshev_t_measured
  function rm_orthopoly_chebyshev_t_f32_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: x
    type(rm_measured_result_f32), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(1), u(1), r(1)
    real(c_float), target :: ov(1), ou(1), og(1)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_chebyshev_t_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_chebyshev_t_f32_measured
  function rm_orthopoly_chebyshev_t_with_derivative_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: x
    type(rm_measured_result), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(1), u(1), r(1)
    real(c_double), target :: ov(2), ou(2), og(2)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_chebyshev_t_with_derivative(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_chebyshev_t_with_derivative_measured
  function rm_orthopoly_chebyshev_t_with_derivative_f32_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: x
    type(rm_measured_result_f32), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(1), u(1), r(1)
    real(c_float), target :: ov(2), ou(2), og(2)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_chebyshev_t_with_derivative_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_chebyshev_t_with_derivative_f32_measured
  function rm_orthopoly_chebyshev_u_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: x
    type(rm_measured_result), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(1), u(1), r(1)
    real(c_double), target :: ov(1), ou(1), og(1)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_chebyshev_u(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_chebyshev_u_measured
  function rm_orthopoly_chebyshev_u_f32_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: x
    type(rm_measured_result_f32), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(1), u(1), r(1)
    real(c_float), target :: ov(1), ou(1), og(1)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_chebyshev_u_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_chebyshev_u_f32_measured
  function rm_orthopoly_chebyshev_u_with_derivative_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: x
    type(rm_measured_result), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(1), u(1), r(1)
    real(c_double), target :: ov(2), ou(2), og(2)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_chebyshev_u_with_derivative(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_chebyshev_u_with_derivative_measured
  function rm_orthopoly_chebyshev_u_with_derivative_f32_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: x
    type(rm_measured_result_f32), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(1), u(1), r(1)
    real(c_float), target :: ov(2), ou(2), og(2)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_chebyshev_u_with_derivative_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_chebyshev_u_with_derivative_f32_measured
  function rm_orthopoly_hermite_h_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: x
    type(rm_measured_result), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(1), u(1), r(1)
    real(c_double), target :: ov(1), ou(1), og(1)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_hermite_h(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_hermite_h_measured
  function rm_orthopoly_hermite_h_f32_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: x
    type(rm_measured_result_f32), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(1), u(1), r(1)
    real(c_float), target :: ov(1), ou(1), og(1)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_hermite_h_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_hermite_h_f32_measured
  function rm_orthopoly_hermite_h_with_derivative_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: x
    type(rm_measured_result), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(1), u(1), r(1)
    real(c_double), target :: ov(2), ou(2), og(2)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_hermite_h_with_derivative(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_hermite_h_with_derivative_measured
  function rm_orthopoly_hermite_h_with_derivative_f32_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: x
    type(rm_measured_result_f32), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(1), u(1), r(1)
    real(c_float), target :: ov(2), ou(2), og(2)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_hermite_h_with_derivative_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_hermite_h_with_derivative_f32_measured
  function rm_orthopoly_hermite_he_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: x
    type(rm_measured_result), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(1), u(1), r(1)
    real(c_double), target :: ov(1), ou(1), og(1)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_hermite_he(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_hermite_he_measured
  function rm_orthopoly_hermite_he_f32_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: x
    type(rm_measured_result_f32), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(1), u(1), r(1)
    real(c_float), target :: ov(1), ou(1), og(1)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_hermite_he_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_hermite_he_f32_measured
  function rm_orthopoly_hermite_he_with_derivative_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: x
    type(rm_measured_result), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(1), u(1), r(1)
    real(c_double), target :: ov(2), ou(2), og(2)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_hermite_he_with_derivative(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_hermite_he_with_derivative_measured
  function rm_orthopoly_hermite_he_with_derivative_f32_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: x
    type(rm_measured_result_f32), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(1), u(1), r(1)
    real(c_float), target :: ov(2), ou(2), og(2)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_hermite_he_with_derivative_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_hermite_he_with_derivative_f32_measured
  function rm_orthopoly_laguerre_l_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: x
    type(rm_measured_result), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(1), u(1), r(1)
    real(c_double), target :: ov(1), ou(1), og(1)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_laguerre_l(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_laguerre_l_measured
  function rm_orthopoly_laguerre_l_f32_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: x
    type(rm_measured_result_f32), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(1), u(1), r(1)
    real(c_float), target :: ov(1), ou(1), og(1)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_laguerre_l_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_laguerre_l_f32_measured
  function rm_orthopoly_laguerre_l_with_derivative_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: x
    type(rm_measured_result), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(1), u(1), r(1)
    real(c_double), target :: ov(2), ou(2), og(2)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_laguerre_l_with_derivative(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_laguerre_l_with_derivative_measured
  function rm_orthopoly_laguerre_l_with_derivative_f32_measured(n, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: x
    type(rm_measured_result_f32), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(1), u(1), r(1)
    real(c_float), target :: ov(2), ou(2), og(2)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = x%value
    u(1) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 1
        do j = 1, 1
          r((i - 1) * 1 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_laguerre_l_with_derivative_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:1) = og((k - 1) * 1 + 1:k * 1)
    end do
  end function rm_orthopoly_laguerre_l_with_derivative_f32_measured
  function rm_orthopoly_gen_laguerre_l_measured(n, p1, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: p1, x
    type(rm_measured_result), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(2), u(2), r(4)
    real(c_double), target :: ov(1), ou(1), og(2)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = p1%value
    u(1) = p1%std_dev
    v(2) = x%value
    u(2) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 2 .or. size(corr, 2) /= 2) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 2
        do j = 1, 2
          r((i - 1) * 2 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_gen_laguerre_l(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:2) = og((k - 1) * 2 + 1:k * 2)
    end do
  end function rm_orthopoly_gen_laguerre_l_measured
  function rm_orthopoly_gen_laguerre_l_f32_measured(n, p1, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: p1, x
    type(rm_measured_result_f32), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(2), u(2), r(4)
    real(c_float), target :: ov(1), ou(1), og(2)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = p1%value
    u(1) = p1%std_dev
    v(2) = x%value
    u(2) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 2 .or. size(corr, 2) /= 2) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 2
        do j = 1, 2
          r((i - 1) * 2 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_gen_laguerre_l_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:2) = og((k - 1) * 2 + 1:k * 2)
    end do
  end function rm_orthopoly_gen_laguerre_l_f32_measured
  function rm_orthopoly_gen_laguerre_l_with_derivative_measured(n, p1, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: p1, x
    type(rm_measured_result), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(2), u(2), r(4)
    real(c_double), target :: ov(2), ou(2), og(4)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = p1%value
    u(1) = p1%std_dev
    v(2) = x%value
    u(2) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 2 .or. size(corr, 2) /= 2) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 2
        do j = 1, 2
          r((i - 1) * 2 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_gen_laguerre_l_with_derivative(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:2) = og((k - 1) * 2 + 1:k * 2)
    end do
  end function rm_orthopoly_gen_laguerre_l_with_derivative_measured
  function rm_orthopoly_gen_laguerre_l_with_derivative_f32_measured(n, p1, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: p1, x
    type(rm_measured_result_f32), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(2), u(2), r(4)
    real(c_float), target :: ov(2), ou(2), og(4)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = p1%value
    u(1) = p1%std_dev
    v(2) = x%value
    u(2) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 2 .or. size(corr, 2) /= 2) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 2
        do j = 1, 2
          r((i - 1) * 2 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_gen_laguerre_l_with_derivative_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:2) = og((k - 1) * 2 + 1:k * 2)
    end do
  end function rm_orthopoly_gen_laguerre_l_with_derivative_f32_measured
  function rm_orthopoly_gegenbauer_c_measured(n, p1, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: p1, x
    type(rm_measured_result), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(2), u(2), r(4)
    real(c_double), target :: ov(1), ou(1), og(2)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = p1%value
    u(1) = p1%std_dev
    v(2) = x%value
    u(2) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 2 .or. size(corr, 2) /= 2) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 2
        do j = 1, 2
          r((i - 1) * 2 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_gegenbauer_c(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:2) = og((k - 1) * 2 + 1:k * 2)
    end do
  end function rm_orthopoly_gegenbauer_c_measured
  function rm_orthopoly_gegenbauer_c_f32_measured(n, p1, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: p1, x
    type(rm_measured_result_f32), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(2), u(2), r(4)
    real(c_float), target :: ov(1), ou(1), og(2)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = p1%value
    u(1) = p1%std_dev
    v(2) = x%value
    u(2) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 2 .or. size(corr, 2) /= 2) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 2
        do j = 1, 2
          r((i - 1) * 2 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_gegenbauer_c_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:2) = og((k - 1) * 2 + 1:k * 2)
    end do
  end function rm_orthopoly_gegenbauer_c_f32_measured
  function rm_orthopoly_gegenbauer_c_with_derivative_measured(n, p1, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: p1, x
    type(rm_measured_result), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(2), u(2), r(4)
    real(c_double), target :: ov(2), ou(2), og(4)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = p1%value
    u(1) = p1%std_dev
    v(2) = x%value
    u(2) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 2 .or. size(corr, 2) /= 2) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 2
        do j = 1, 2
          r((i - 1) * 2 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_gegenbauer_c_with_derivative(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:2) = og((k - 1) * 2 + 1:k * 2)
    end do
  end function rm_orthopoly_gegenbauer_c_with_derivative_measured
  function rm_orthopoly_gegenbauer_c_with_derivative_f32_measured(n, p1, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: p1, x
    type(rm_measured_result_f32), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(2), u(2), r(4)
    real(c_float), target :: ov(2), ou(2), og(4)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = p1%value
    u(1) = p1%std_dev
    v(2) = x%value
    u(2) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 2 .or. size(corr, 2) /= 2) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 2
        do j = 1, 2
          r((i - 1) * 2 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_gegenbauer_c_with_derivative_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:2) = og((k - 1) * 2 + 1:k * 2)
    end do
  end function rm_orthopoly_gegenbauer_c_with_derivative_f32_measured
  function rm_orthopoly_jacobi_p_measured(n, p1, p2, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: p1, p2, x
    type(rm_measured_result), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(3), u(3), r(9)
    real(c_double), target :: ov(1), ou(1), og(3)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = p1%value
    u(1) = p1%std_dev
    v(2) = p2%value
    u(2) = p2%std_dev
    v(3) = x%value
    u(3) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 3 .or. size(corr, 2) /= 3) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 3
        do j = 1, 3
          r((i - 1) * 3 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_jacobi_p(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:3) = og((k - 1) * 3 + 1:k * 3)
    end do
  end function rm_orthopoly_jacobi_p_measured
  function rm_orthopoly_jacobi_p_f32_measured(n, p1, p2, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: p1, p2, x
    type(rm_measured_result_f32), intent(inout) :: res
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(3), u(3), r(9)
    real(c_float), target :: ov(1), ou(1), og(3)
    integer(c_int32_t), target :: on(1)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = p1%value
    u(1) = p1%std_dev
    v(2) = p2%value
    u(2) = p2%std_dev
    v(3) = x%value
    u(3) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 3 .or. size(corr, 2) /= 3) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 3
        do j = 1, 3
          r((i - 1) * 3 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_jacobi_p_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 1
      res%value = ov(k)
      res%std_dev = ou(k)
      res%note = on(k)
      res%grad = 0
      res%grad(1:3) = og((k - 1) * 3 + 1:k * 3)
    end do
  end function rm_orthopoly_jacobi_p_f32_measured
  function rm_orthopoly_jacobi_p_with_derivative_measured(n, p1, p2, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured), intent(in) :: p1, p2, x
    type(rm_measured_result), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(3), u(3), r(9)
    real(c_double), target :: ov(2), ou(2), og(6)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = p1%value
    u(1) = p1%std_dev
    v(2) = p2%value
    u(2) = p2%std_dev
    v(3) = x%value
    u(3) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 3 .or. size(corr, 2) /= 3) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 3
        do j = 1, 3
          r((i - 1) * 3 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_jacobi_p_with_derivative(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:3) = og((k - 1) * 3 + 1:k * 3)
    end do
  end function rm_orthopoly_jacobi_p_with_derivative_measured
  function rm_orthopoly_jacobi_p_with_derivative_f32_measured(n, p1, p2, x, res, detail, corr) result(status)
    integer(c_size_t), intent(in) :: n
    type(rm_measured_f32), intent(in) :: p1, p2, x
    type(rm_measured_result_f32), intent(inout) :: res(2)
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(3), u(3), r(9)
    real(c_float), target :: ov(2), ou(2), og(6)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j, k
    v(1) = p1%value
    u(1) = p1%std_dev
    v(2) = p2%value
    u(2) = p2%std_dev
    v(3) = x%value
    u(3) = x%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 3 .or. size(corr, 2) /= 3) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 3
        do j = 1, 3
          r((i - 1) * 3 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_jacobi_p_with_derivative_f32(n, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    do k = 1, 2
      res(k)%value = ov(k)
      res(k)%std_dev = ou(k)
      res(k)%note = on(k)
      res(k)%grad = 0
      res(k)%grad(1:3) = og((k - 1) * 3 + 1:k * 3)
    end do
  end function rm_orthopoly_jacobi_p_with_derivative_f32_measured
  ! END GENERATED MEASURED REGION
  ! Measured recurrence coefficients: a and b measured, k the index; alpha_k and beta_k with std_dev and gradient.
  function rm_orthopoly_recurrence_coefficients_measured(family, a, b, k, alpha, beta, detail, corr) result(status)
    integer(c_int32_t), intent(in) :: family
    type(rm_measured), intent(in) :: a, b
    integer(c_size_t), intent(in) :: k
    type(rm_measured_result), intent(inout) :: alpha, beta
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_double), target :: v(2), u(2), r(4)
    real(c_double), target :: ov(2), ou(2), og(4)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j
    v(1) = a%value
    u(1) = a%std_dev
    v(2) = b%value
    u(2) = b%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 2 .or. size(corr, 2) /= 2) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 2
        do j = 1, 2
          r((i - 1) * 2 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_recurrence_coefficients(family, k, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), &
      c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    alpha%value = ov(1)
    alpha%std_dev = ou(1)
    alpha%note = on(1)
    alpha%grad = 0
    alpha%grad(1:2) = og(1:2)
    beta%value = ov(2)
    beta%std_dev = ou(2)
    beta%note = on(2)
    beta%grad = 0
    beta%grad(1:2) = og(3:4)
  end function rm_orthopoly_recurrence_coefficients_measured
  ! Measured recurrence coefficients: a and b measured, k the index; alpha_k and beta_k with std_dev and gradient.
  function rm_orthopoly_recurrence_coefficients_f32_measured(family, a, b, k, alpha, beta, detail, corr) result(status)
    integer(c_int32_t), intent(in) :: family
    type(rm_measured_f32), intent(in) :: a, b
    integer(c_size_t), intent(in) :: k
    type(rm_measured_result_f32), intent(inout) :: alpha, beta
    type(rm_orthopoly_error), intent(inout), target, optional :: detail
    real(c_float), intent(in), optional :: corr(:,:)
    integer(c_int32_t) :: status
    real(c_float), target :: v(2), u(2), r(4)
    real(c_float), target :: ov(2), ou(2), og(4)
    integer(c_int32_t), target :: on(2)
    type(c_ptr) :: pr, pd
    integer :: i, j
    v(1) = a%value
    u(1) = a%std_dev
    v(2) = b%value
    u(2) = b%std_dev
    pr = c_null_ptr
    pd = c_null_ptr
    if (present(corr)) then
      if (size(corr, 1) /= 2 .or. size(corr, 2) /= 2) then
        status = RM_ORTHOPOLY_BAD_CORRELATION
        return
      end if
      do i = 1, 2
        do j = 1, 2
          r((i - 1) * 2 + j) = corr(i, j)
        end do
      end do
      pr = c_loc(r)
    end if
    if (present(detail)) pd = c_loc(detail)
    status = c_recurrence_coefficients_f32(family, k, c_loc(v), c_loc(u), pr, c_loc(ov), c_loc(ou), c_loc(on), &
      c_loc(og), pd)
    if (status /= 0_c_int32_t) return
    alpha%value = ov(1)
    alpha%std_dev = ou(1)
    alpha%note = on(1)
    alpha%grad = 0
    alpha%grad(1:2) = og(1:2)
    beta%value = ov(2)
    beta%std_dev = ou(2)
    beta%note = on(2)
    beta%grad = 0
    beta%grad(1:2) = og(3:4)
  end function rm_orthopoly_recurrence_coefficients_f32_measured
end module ricemath_orthopoly
