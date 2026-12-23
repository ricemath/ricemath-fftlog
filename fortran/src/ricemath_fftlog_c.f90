! Raw C interfaces of capi/include/ricemath_fftlog.h, written from that header.
module ricemath_fftlog_c
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: rm_complex, rm_complex_f32, rm_detail
  type, bind(c) :: rm_complex
    real(c_double) :: re, im
  end type rm_complex
  type, bind(c) :: rm_complex_f32
    real(c_float) :: re, im
  end type rm_complex_f32
  type, bind(c) :: rm_detail
    integer(c_int32_t) :: kind
    character(kind=c_char) :: argument(32)
    character(kind=c_char) :: reason(80)
  end type rm_detail
  public :: rm_fftlog_ln_gamma, &
    rm_fftlog_reciprocal_center, &
    rm_fftlog_low_ringing_offset, &
    rm_fftlog_fht_scratch_len, &
    rm_fftlog_new, &
    rm_fftlog_from_f64, &
    rm_fftlog_to_f64, &
    rm_fftlog_is_finite, &
    rm_fftlog_ln, &
    rm_fftlog_atan2, &
    rm_fftlog_hypot, &
    rm_fftlog_log_grid, &
    rm_fftlog_coefficients, &
    rm_fftlog_fht, &
    rm_fftlog_ifht, &
    rm_fftlog_ln_gamma_f32, &
    rm_fftlog_reciprocal_center_f32, &
    rm_fftlog_low_ringing_offset_f32, &
    rm_fftlog_fht_scratch_len_f32, &
    rm_fftlog_new_f32, &
    rm_fftlog_from_f64_f32, &
    rm_fftlog_to_f64_f32, &
    rm_fftlog_is_finite_f32, &
    rm_fftlog_ln_f32, &
    rm_fftlog_atan2_f32, &
    rm_fftlog_hypot_f32, &
    rm_fftlog_log_grid_f32, &
    rm_fftlog_coefficients_f32, &
    rm_fftlog_fht_f32, &
    rm_fftlog_ifht_f32, &
    rm_fftlog_spherical_bessel, &
    rm_fftlog_ispherical_bessel, &
    rm_fftlog_spherical_bessel_f32, &
    rm_fftlog_ispherical_bessel_f32, &
    rm_fftlog_mellin_scratch_len, &
    rm_fftlog_fht_u_scratch_len, &
    rm_fftlog_fht_u, &
    rm_fftlog_ifht_u, &
    rm_fftlog_spherical_bessel_u, &
    rm_fftlog_ispherical_bessel_u, &
    rm_fftlog_mellin, &
    rm_fftlog_mellin_u, &
    rm_fftlog_inverse_mellin, &
    rm_fftlog_amplitude_phase_std, &
    rm_fftlog_mellin_scratch_len_f32, &
    rm_fftlog_fht_u_scratch_len_f32, &
    rm_fftlog_fht_u_f32, &
    rm_fftlog_ifht_u_f32, &
    rm_fftlog_spherical_bessel_u_f32, &
    rm_fftlog_ispherical_bessel_u_f32, &
    rm_fftlog_mellin_f32, &
    rm_fftlog_mellin_u_f32, &
    rm_fftlog_inverse_mellin_f32, &
    rm_fftlog_amplitude_phase_std_f32, &
    rm_fftlog_hankel_ogata_nodes, &
    rm_fftlog_hankel_ogata
  interface
    function rm_fftlog_ln_gamma( &
      z, &
      out, &
      detail) bind(c, name="rm_fftlog_ln_gamma") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      type(rm_complex), value :: z
      type(rm_complex), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_ln_gamma
    function rm_fftlog_reciprocal_center( &
      center, &
      offset, &
      out, &
      detail) bind(c, name="rm_fftlog_reciprocal_center") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), value :: center
      real(c_double), value :: offset
      real(c_double), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_reciprocal_center
    function rm_fftlog_low_ringing_offset( &
      mu, &
      bias, &
      dln, &
      initial, &
      out, &
      detail) bind(c, name="rm_fftlog_low_ringing_offset") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), value :: mu
      real(c_double), value :: bias
      real(c_double), value :: dln
      real(c_double), value :: initial
      real(c_double), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_low_ringing_offset
    function rm_fftlog_fht_scratch_len( &
      n, &
      out, &
      detail) bind(c, name="rm_fftlog_fht_scratch_len") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      integer(c_size_t), value :: n
      integer(c_size_t), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_fht_scratch_len
    function rm_fftlog_new( &
      re, &
      im, &
      out, &
      detail) bind(c, name="rm_fftlog_new") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), value :: re
      real(c_double), value :: im
      type(rm_complex), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_new
    function rm_fftlog_from_f64( &
      v, &
      out, &
      detail) bind(c, name="rm_fftlog_from_f64") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), value :: v
      real(c_double), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_from_f64
    function rm_fftlog_to_f64( &
      v, &
      out, &
      detail) bind(c, name="rm_fftlog_to_f64") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), value :: v
      real(c_double), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_to_f64
    function rm_fftlog_is_finite( &
      v, &
      out, &
      detail) bind(c, name="rm_fftlog_is_finite") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), value :: v
      integer(c_int32_t), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_is_finite
    function rm_fftlog_ln( &
      v, &
      out, &
      detail) bind(c, name="rm_fftlog_ln") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), value :: v
      real(c_double), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_ln
    function rm_fftlog_atan2( &
      v, &
      x, &
      out, &
      detail) bind(c, name="rm_fftlog_atan2") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), value :: v
      real(c_double), value :: x
      real(c_double), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_atan2
    function rm_fftlog_hypot( &
      v, &
      y, &
      out, &
      detail) bind(c, name="rm_fftlog_hypot") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), value :: v
      real(c_double), value :: y
      real(c_double), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_hypot
    function rm_fftlog_log_grid( &
      center, &
      dln, &
      out, &
      out_len, &
      detail) bind(c, name="rm_fftlog_log_grid") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), value :: center
      real(c_double), value :: dln
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_log_grid
    function rm_fftlog_coefficients( &
      mu, &
      bias, &
      n, &
      dln, &
      offset, &
      out, &
      out_len, &
      work, &
      work_len, &
      detail) bind(c, name="rm_fftlog_coefficients") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), value :: mu
      real(c_double), value :: bias
      integer(c_size_t), value :: n
      real(c_double), value :: dln
      real(c_double), value :: offset
      type(rm_complex), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_complex), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_coefficients
    function rm_fftlog_fht( &
      a, &
      a_len, &
      mu, &
      dln, &
      offset, &
      bias, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_fht") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), value :: mu
      real(c_double), value :: dln
      real(c_double), value :: offset
      real(c_double), value :: bias
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_complex), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_fht
    function rm_fftlog_ifht( &
      a, &
      a_len, &
      mu, &
      dln, &
      offset, &
      bias, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_ifht") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), value :: mu
      real(c_double), value :: dln
      real(c_double), value :: offset
      real(c_double), value :: bias
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_complex), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_ifht
    function rm_fftlog_ln_gamma_f32( &
      z, &
      out, &
      detail) bind(c, name="rm_fftlog_ln_gamma_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      type(rm_complex_f32), value :: z
      type(rm_complex_f32), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_ln_gamma_f32
    function rm_fftlog_reciprocal_center_f32( &
      center, &
      offset, &
      out, &
      detail) bind(c, name="rm_fftlog_reciprocal_center_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), value :: center
      real(c_float), value :: offset
      real(c_float), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_reciprocal_center_f32
    function rm_fftlog_low_ringing_offset_f32( &
      mu, &
      bias, &
      dln, &
      initial, &
      out, &
      detail) bind(c, name="rm_fftlog_low_ringing_offset_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), value :: mu
      real(c_float), value :: bias
      real(c_float), value :: dln
      real(c_float), value :: initial
      real(c_float), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_low_ringing_offset_f32
    function rm_fftlog_fht_scratch_len_f32( &
      n, &
      out, &
      detail) bind(c, name="rm_fftlog_fht_scratch_len_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      integer(c_size_t), value :: n
      integer(c_size_t), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_fht_scratch_len_f32
    function rm_fftlog_new_f32( &
      re, &
      im, &
      out, &
      detail) bind(c, name="rm_fftlog_new_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), value :: re
      real(c_float), value :: im
      type(rm_complex_f32), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_new_f32
    function rm_fftlog_from_f64_f32( &
      v, &
      out, &
      detail) bind(c, name="rm_fftlog_from_f64_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), value :: v
      real(c_float), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_from_f64_f32
    function rm_fftlog_to_f64_f32( &
      v, &
      out, &
      detail) bind(c, name="rm_fftlog_to_f64_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), value :: v
      real(c_double), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_to_f64_f32
    function rm_fftlog_is_finite_f32( &
      v, &
      out, &
      detail) bind(c, name="rm_fftlog_is_finite_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), value :: v
      integer(c_int32_t), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_is_finite_f32
    function rm_fftlog_ln_f32( &
      v, &
      out, &
      detail) bind(c, name="rm_fftlog_ln_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), value :: v
      real(c_float), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_ln_f32
    function rm_fftlog_atan2_f32( &
      v, &
      x, &
      out, &
      detail) bind(c, name="rm_fftlog_atan2_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), value :: v
      real(c_float), value :: x
      real(c_float), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_atan2_f32
    function rm_fftlog_hypot_f32( &
      v, &
      y, &
      out, &
      detail) bind(c, name="rm_fftlog_hypot_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), value :: v
      real(c_float), value :: y
      real(c_float), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_hypot_f32
    function rm_fftlog_log_grid_f32( &
      center, &
      dln, &
      out, &
      out_len, &
      detail) bind(c, name="rm_fftlog_log_grid_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), value :: center
      real(c_float), value :: dln
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_log_grid_f32
    function rm_fftlog_coefficients_f32( &
      mu, &
      bias, &
      n, &
      dln, &
      offset, &
      out, &
      out_len, &
      work, &
      work_len, &
      detail) bind(c, name="rm_fftlog_coefficients_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), value :: mu
      real(c_float), value :: bias
      integer(c_size_t), value :: n
      real(c_float), value :: dln
      real(c_float), value :: offset
      type(rm_complex_f32), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_complex_f32), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_coefficients_f32
    function rm_fftlog_fht_f32( &
      a, &
      a_len, &
      mu, &
      dln, &
      offset, &
      bias, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_fht_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_float), value :: mu
      real(c_float), value :: dln
      real(c_float), value :: offset
      real(c_float), value :: bias
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_complex_f32), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_fht_f32
    function rm_fftlog_ifht_f32( &
      a, &
      a_len, &
      mu, &
      dln, &
      offset, &
      bias, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_ifht_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_float), value :: mu
      real(c_float), value :: dln
      real(c_float), value :: offset
      real(c_float), value :: bias
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_complex_f32), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_ifht_f32
    function rm_fftlog_spherical_bessel( &
      a, &
      a_len, &
      mu, &
      dln, &
      offset, &
      bias, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_spherical_bessel") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), value :: mu
      real(c_double), value :: dln
      real(c_double), value :: offset
      real(c_double), value :: bias
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_complex), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_spherical_bessel
    function rm_fftlog_ispherical_bessel( &
      a, &
      a_len, &
      mu, &
      dln, &
      offset, &
      bias, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_ispherical_bessel") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), value :: mu
      real(c_double), value :: dln
      real(c_double), value :: offset
      real(c_double), value :: bias
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_complex), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_ispherical_bessel
    function rm_fftlog_spherical_bessel_f32( &
      a, &
      a_len, &
      mu, &
      dln, &
      offset, &
      bias, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_spherical_bessel_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_float), value :: mu
      real(c_float), value :: dln
      real(c_float), value :: offset
      real(c_float), value :: bias
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_complex_f32), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_spherical_bessel_f32
    function rm_fftlog_ispherical_bessel_f32( &
      a, &
      a_len, &
      mu, &
      dln, &
      offset, &
      bias, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_ispherical_bessel_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_float), value :: mu
      real(c_float), value :: dln
      real(c_float), value :: offset
      real(c_float), value :: bias
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_complex_f32), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_ispherical_bessel_f32
    function rm_fftlog_mellin_scratch_len( &
      n, &
      out, &
      detail) bind(c, name="rm_fftlog_mellin_scratch_len") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      integer(c_size_t), value :: n
      integer(c_size_t), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_mellin_scratch_len
    function rm_fftlog_fht_u_scratch_len( &
      n, &
      out, &
      detail) bind(c, name="rm_fftlog_fht_u_scratch_len") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      integer(c_size_t), value :: n
      integer(c_size_t), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_fht_u_scratch_len
    function rm_fftlog_fht_u( &
      a, &
      a_len, &
      std_dev, &
      std_dev_len, &
      mu, &
      dln, &
      offset, &
      bias, &
      out, &
      out_len, &
      out_std, &
      out_std_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_fht_u") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_double), value :: mu
      real(c_double), value :: dln
      real(c_double), value :: offset
      real(c_double), value :: bias
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_double), intent(inout) :: out_std(*)
      integer(c_size_t), value :: out_std_len
      type(rm_complex), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_fht_u
    function rm_fftlog_ifht_u( &
      a, &
      a_len, &
      std_dev, &
      std_dev_len, &
      mu, &
      dln, &
      offset, &
      bias, &
      out, &
      out_len, &
      out_std, &
      out_std_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_ifht_u") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_double), value :: mu
      real(c_double), value :: dln
      real(c_double), value :: offset
      real(c_double), value :: bias
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_double), intent(inout) :: out_std(*)
      integer(c_size_t), value :: out_std_len
      type(rm_complex), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_ifht_u
    function rm_fftlog_spherical_bessel_u( &
      a, &
      a_len, &
      std_dev, &
      std_dev_len, &
      mu, &
      dln, &
      offset, &
      bias, &
      out, &
      out_len, &
      out_std, &
      out_std_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_spherical_bessel_u") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_double), value :: mu
      real(c_double), value :: dln
      real(c_double), value :: offset
      real(c_double), value :: bias
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_double), intent(inout) :: out_std(*)
      integer(c_size_t), value :: out_std_len
      type(rm_complex), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_spherical_bessel_u
    function rm_fftlog_ispherical_bessel_u( &
      a, &
      a_len, &
      std_dev, &
      std_dev_len, &
      mu, &
      dln, &
      offset, &
      bias, &
      out, &
      out_len, &
      out_std, &
      out_std_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_ispherical_bessel_u") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_double), value :: mu
      real(c_double), value :: dln
      real(c_double), value :: offset
      real(c_double), value :: bias
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_double), intent(inout) :: out_std(*)
      integer(c_size_t), value :: out_std_len
      type(rm_complex), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_ispherical_bessel_u
    function rm_fftlog_mellin( &
      a, &
      a_len, &
      dln, &
      c, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_mellin") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), value :: dln
      real(c_double), value :: c
      type(rm_complex), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_complex), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_mellin
    function rm_fftlog_mellin_u( &
      a, &
      a_len, &
      std_dev, &
      std_dev_len, &
      dln, &
      c, &
      out, &
      out_len, &
      out_std, &
      out_std_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_mellin_u") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_double), value :: dln
      real(c_double), value :: c
      type(rm_complex), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_double), intent(inout) :: out_std(*)
      integer(c_size_t), value :: out_std_len
      type(rm_complex), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_mellin_u
    function rm_fftlog_inverse_mellin( &
      a, &
      a_len, &
      dln, &
      c, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_inverse_mellin") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      type(rm_complex), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), value :: dln
      real(c_double), value :: c
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_complex), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_inverse_mellin
    function rm_fftlog_amplitude_phase_std( &
      re, &
      im, &
      var_re, &
      var_im, &
      cov, &
      out, &
      detail) bind(c, name="rm_fftlog_amplitude_phase_std") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), value :: re
      real(c_double), value :: im
      real(c_double), value :: var_re
      real(c_double), value :: var_im
      real(c_double), value :: cov
      real(c_double), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_amplitude_phase_std
    function rm_fftlog_mellin_scratch_len_f32( &
      n, &
      out, &
      detail) bind(c, name="rm_fftlog_mellin_scratch_len_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      integer(c_size_t), value :: n
      integer(c_size_t), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_mellin_scratch_len_f32
    function rm_fftlog_fht_u_scratch_len_f32( &
      n, &
      out, &
      detail) bind(c, name="rm_fftlog_fht_u_scratch_len_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      integer(c_size_t), value :: n
      integer(c_size_t), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_fht_u_scratch_len_f32
    function rm_fftlog_fht_u_f32( &
      a, &
      a_len, &
      std_dev, &
      std_dev_len, &
      mu, &
      dln, &
      offset, &
      bias, &
      out, &
      out_len, &
      out_std, &
      out_std_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_fht_u_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_float), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_float), value :: mu
      real(c_float), value :: dln
      real(c_float), value :: offset
      real(c_float), value :: bias
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_float), intent(inout) :: out_std(*)
      integer(c_size_t), value :: out_std_len
      type(rm_complex_f32), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_fht_u_f32
    function rm_fftlog_ifht_u_f32( &
      a, &
      a_len, &
      std_dev, &
      std_dev_len, &
      mu, &
      dln, &
      offset, &
      bias, &
      out, &
      out_len, &
      out_std, &
      out_std_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_ifht_u_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_float), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_float), value :: mu
      real(c_float), value :: dln
      real(c_float), value :: offset
      real(c_float), value :: bias
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_float), intent(inout) :: out_std(*)
      integer(c_size_t), value :: out_std_len
      type(rm_complex_f32), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_ifht_u_f32
    function rm_fftlog_spherical_bessel_u_f32( &
      a, &
      a_len, &
      std_dev, &
      std_dev_len, &
      mu, &
      dln, &
      offset, &
      bias, &
      out, &
      out_len, &
      out_std, &
      out_std_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_spherical_bessel_u_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_float), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_float), value :: mu
      real(c_float), value :: dln
      real(c_float), value :: offset
      real(c_float), value :: bias
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_float), intent(inout) :: out_std(*)
      integer(c_size_t), value :: out_std_len
      type(rm_complex_f32), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_spherical_bessel_u_f32
    function rm_fftlog_ispherical_bessel_u_f32( &
      a, &
      a_len, &
      std_dev, &
      std_dev_len, &
      mu, &
      dln, &
      offset, &
      bias, &
      out, &
      out_len, &
      out_std, &
      out_std_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_ispherical_bessel_u_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_float), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_float), value :: mu
      real(c_float), value :: dln
      real(c_float), value :: offset
      real(c_float), value :: bias
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_float), intent(inout) :: out_std(*)
      integer(c_size_t), value :: out_std_len
      type(rm_complex_f32), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_ispherical_bessel_u_f32
    function rm_fftlog_mellin_f32( &
      a, &
      a_len, &
      dln, &
      c, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_mellin_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_float), value :: dln
      real(c_float), value :: c
      type(rm_complex_f32), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_complex_f32), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_mellin_f32
    function rm_fftlog_mellin_u_f32( &
      a, &
      a_len, &
      std_dev, &
      std_dev_len, &
      dln, &
      c, &
      out, &
      out_len, &
      out_std, &
      out_std_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_mellin_u_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_float), intent(in) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_float), value :: dln
      real(c_float), value :: c
      type(rm_complex_f32), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_float), intent(inout) :: out_std(*)
      integer(c_size_t), value :: out_std_len
      type(rm_complex_f32), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_mellin_u_f32
    function rm_fftlog_inverse_mellin_f32( &
      a, &
      a_len, &
      dln, &
      c, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(c, name="rm_fftlog_inverse_mellin_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      type(rm_complex_f32), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_float), value :: dln
      real(c_float), value :: c
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_complex_f32), intent(inout) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_inverse_mellin_f32
    function rm_fftlog_amplitude_phase_std_f32( &
      re, &
      im, &
      var_re, &
      var_im, &
      cov, &
      out, &
      detail) bind(c, name="rm_fftlog_amplitude_phase_std_f32") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_float), value :: re
      real(c_float), value :: im
      real(c_float), value :: var_re
      real(c_float), value :: var_im
      real(c_float), value :: cov
      real(c_float), intent(inout) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_amplitude_phase_std_f32
    function rm_fftlog_hankel_ogata_nodes( &
      nu, &
      k, &
      n, &
      h, &
      out, &
      out_len, &
      detail) bind(c, name="rm_fftlog_hankel_ogata_nodes") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      integer(c_int32_t), value :: nu
      real(c_double), value :: k
      integer(c_size_t), value :: n
      real(c_double), value :: h
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_hankel_ogata_nodes
    function rm_fftlog_hankel_ogata( &
      a, &
      a_len, &
      nu, &
      k, &
      n, &
      h, &
      out, &
      out_len, &
      detail) bind(c, name="rm_fftlog_hankel_ogata") result(st)
      use, intrinsic :: iso_c_binding
      import :: rm_complex, rm_complex_f32, rm_detail
      real(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      integer(c_int32_t), value :: nu
      real(c_double), value :: k
      integer(c_size_t), value :: n
      real(c_double), value :: h
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: st
    end function rm_fftlog_hankel_ogata
  end interface
end module ricemath_fftlog_c
