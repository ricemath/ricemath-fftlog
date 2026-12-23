! Fortran binding of the ricemath-fftlog C library (iso_c_binding).
! Each function returns a status: 0 is OK. Use last_error_message() to read the reason.
module ricemath_fftlog
  use, intrinsic :: iso_c_binding
  use ricemath_fftlog_c
  implicit none
  private
  integer, parameter, public :: RM_OK = 0, RM_INVALID = 1, RM_LENGTH = 2, RM_OVERFLOW = 3, RM_NULL = 4, RM_INTERNAL = 5
  type(rm_detail), save :: last_detail
  public :: last_error_kind, last_error_argument, last_error_message
  public :: ln_gamma, &
    reciprocal_center, &
    low_ringing_offset, &
    fht_scratch_len, &
    new_complex, &
    from_f64, &
    to_f64, &
    is_finite_f, &
    ln_f, &
    atan2_f, &
    hypot_f, &
    amplitude_phase_std, &
    mellin_scratch_len, &
    fht_u_scratch_len, &
    log_grid, &
    coefficients, &
    fht, &
    ifht, &
    spherical_bessel, &
    ispherical_bessel, &
    mellin, &
    inverse_mellin, &
    ln_gamma_f32, &
    reciprocal_center_f32, &
    low_ringing_offset_f32, &
    fht_scratch_len_f32, &
    new_complex_f32, &
    from_f64_f32, &
    to_f64_f32, &
    is_finite_f_f32, &
    ln_f_f32, &
    atan2_f_f32, &
    hypot_f_f32, &
    amplitude_phase_std_f32, &
    mellin_scratch_len_f32, &
    fht_u_scratch_len_f32, &
    log_grid_f32, &
    coefficients_f32, &
    fht_f32, &
    ifht_f32, &
    spherical_bessel_f32, &
    ispherical_bessel_f32, &
    mellin_f32, &
    inverse_mellin_f32, &
    hankel_ogata_nodes, &
    hankel_ogata
contains
  function fail(kind, argument, reason) result(status)
    integer, intent(in) :: kind
    character(*), intent(in) :: argument, reason
    integer :: status, i
    last_detail%kind = int(kind, c_int32_t)
    last_detail%argument = c_null_char
    last_detail%reason = c_null_char
    do i = 1, min(len(argument), 31)
      last_detail%argument(i) = argument(i:i)
    end do
    do i = 1, min(len(reason), 79)
      last_detail%reason(i) = reason(i:i)
    end do
    status = kind
  end function fail

  function cstr(chars) result(s)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=size(chars)) :: s
    integer :: i, n
    n = 0
    do i = 1, size(chars)
      if (chars(i) == c_null_char) exit
      n = i
    end do
    s = ''
    do i = 1, n
      s(i:i) = chars(i)
    end do
  end function cstr

  function last_error_kind() result(kind)
    integer :: kind
    kind = int(last_detail%kind)
  end function last_error_kind

  function last_error_argument() result(s)
    character(len=:), allocatable :: s
    s = trim(cstr(last_detail%argument))
  end function last_error_argument

  function last_error_message() result(s)
    character(len=:), allocatable :: s
    s = trim(cstr(last_detail%argument)) // ': ' // trim(cstr(last_detail%reason))
  end function last_error_message

  function ln_gamma(z, out) result(status)
    complex(c_double), intent(in) :: z
    complex(c_double), intent(out) :: out
    integer :: status
    type(rm_complex) :: loc(1)
    loc(1)%re = 0
    loc(1)%im = 0
    status = int(rm_fftlog_ln_gamma(rm_complex(real(z, c_double), aimag(z)), loc, last_detail))
    if (status == 0) then
      out = cmplx(loc(1)%re, loc(1)%im, kind=c_double)
    else
      out = (0, 0)
    end if
  end function ln_gamma

  function reciprocal_center(center, offset, out) result(status)
    real(c_double), intent(in) :: center
    real(c_double), intent(in) :: offset
    real(c_double), intent(out) :: out
    integer :: status
    real(c_double) :: loc(1)
    loc = 0
    status = int(rm_fftlog_reciprocal_center(center, offset, loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function reciprocal_center

  function low_ringing_offset(mu, bias, dln, initial, out) result(status)
    real(c_double), intent(in) :: mu
    real(c_double), intent(in) :: bias
    real(c_double), intent(in) :: dln
    real(c_double), intent(in) :: initial
    real(c_double), intent(out) :: out
    integer :: status
    real(c_double) :: loc(1)
    loc = 0
    status = int(rm_fftlog_low_ringing_offset(mu, bias, dln, initial, loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function low_ringing_offset

  function fht_scratch_len(n, out) result(status)
    integer, intent(in) :: n
    integer(c_size_t), intent(out) :: out
    integer :: status
    integer(c_size_t) :: loc(1)
    loc = 0
    status = int(rm_fftlog_fht_scratch_len(int(n, c_size_t), loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function fht_scratch_len

  function new_complex(re, im, out) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: im
    complex(c_double), intent(out) :: out
    integer :: status
    type(rm_complex) :: loc(1)
    loc(1)%re = 0
    loc(1)%im = 0
    status = int(rm_fftlog_new(re, im, loc, last_detail))
    if (status == 0) then
      out = cmplx(loc(1)%re, loc(1)%im, kind=c_double)
    else
      out = (0, 0)
    end if
  end function new_complex

  function from_f64(v, out) result(status)
    real(c_double), intent(in) :: v
    real(c_double), intent(out) :: out
    integer :: status
    real(c_double) :: loc(1)
    loc = 0
    status = int(rm_fftlog_from_f64(v, loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function from_f64

  function to_f64(v, out) result(status)
    real(c_double), intent(in) :: v
    real(c_double), intent(out) :: out
    integer :: status
    real(c_double) :: loc(1)
    loc = 0
    status = int(rm_fftlog_to_f64(v, loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function to_f64

  function is_finite_f(v, out) result(status)
    real(c_double), intent(in) :: v
    logical, intent(out) :: out
    integer :: status
    integer(c_int32_t) :: loc(1)
    loc = 0
    status = int(rm_fftlog_is_finite(v, loc, last_detail))
    if (status == 0) then
      out = loc(1) /= 0
    else
      out = .false.
    end if
  end function is_finite_f

  function ln_f(v, out) result(status)
    real(c_double), intent(in) :: v
    real(c_double), intent(out) :: out
    integer :: status
    real(c_double) :: loc(1)
    loc = 0
    status = int(rm_fftlog_ln(v, loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function ln_f

  function atan2_f(v, x, out) result(status)
    real(c_double), intent(in) :: v
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: out
    integer :: status
    real(c_double) :: loc(1)
    loc = 0
    status = int(rm_fftlog_atan2(v, x, loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function atan2_f

  function hypot_f(v, y, out) result(status)
    real(c_double), intent(in) :: v
    real(c_double), intent(in) :: y
    real(c_double), intent(out) :: out
    integer :: status
    real(c_double) :: loc(1)
    loc = 0
    status = int(rm_fftlog_hypot(v, y, loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function hypot_f

  function amplitude_phase_std(re, im, var_re, var_im, cov, out) result(status)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: im
    real(c_double), intent(in) :: var_re
    real(c_double), intent(in) :: var_im
    real(c_double), intent(in) :: cov
    real(c_double), intent(out) :: out
    integer :: status
    real(c_double) :: loc(1)
    loc = 0
    status = int(rm_fftlog_amplitude_phase_std(re, im, var_re, var_im, cov, loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function amplitude_phase_std

  function mellin_scratch_len(n, out) result(status)
    integer, intent(in) :: n
    integer(c_size_t), intent(out) :: out
    integer :: status
    integer(c_size_t) :: loc(1)
    loc = 0
    status = int(rm_fftlog_mellin_scratch_len(int(n, c_size_t), loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function mellin_scratch_len

  function fht_u_scratch_len(n, out) result(status)
    integer, intent(in) :: n
    integer(c_size_t), intent(out) :: out
    integer :: status
    integer(c_size_t) :: loc(1)
    loc = 0
    status = int(rm_fftlog_fht_u_scratch_len(int(n, c_size_t), loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function fht_u_scratch_len

  function log_grid(center, dln, out) result(status)
    real(c_double), intent(in) :: center, dln
    real(c_double), intent(out) :: out(:)
    integer :: status
    status = int(rm_fftlog_log_grid(center, dln, out, size(out, kind=c_size_t), last_detail))
  end function log_grid

  function coefficients(mu, bias, n, dln, offset, out) result(status)
    real(c_double), intent(in) :: mu, bias, dln, offset
    integer, intent(in) :: n
    complex(c_double), intent(out) :: out(:)
    integer :: status, i
    type(rm_complex), allocatable :: raw(:), work(:)
    if (n < 0) then
      status = fail(RM_INVALID, 'n', 'must not be negative')
      return
    end if
    allocate(raw(size(out)), work(n / 2 + 1))
    status = int(rm_fftlog_coefficients(mu, bias, int(n, c_size_t), dln, offset, raw, size(raw, kind=c_size_t), &
      work, size(work, kind=c_size_t), last_detail))
    if (status == 0) then
      do i = 1, size(out)
        out(i) = cmplx(raw(i)%re, raw(i)%im, kind=c_double)
      end do
    end if
  end function coefficients

  function fht(a, mu, dln, offset, bias, out, std_dev, out_std) result(status)
    real(c_double), intent(in) :: a(:), mu, dln, offset, bias
    real(c_double), intent(out) :: out(:)
    real(c_double), intent(in), optional :: std_dev(:)
    real(c_double), intent(out), optional :: out_std(:)
    integer :: status
    integer(c_size_t) :: m, ms(1)
    type(rm_complex), allocatable :: scratch(:)
    if (present(std_dev) .neqv. present(out_std)) then
      status = fail(RM_INVALID, 'std_dev', 'give std_dev and out_std together')
      return
    end if
    if (present(std_dev)) then
      ms = 0
      status = int(rm_fftlog_fht_u_scratch_len(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
      if (status /= 0) return
      allocate(scratch(m))
      status = int(rm_fftlog_fht_u(a, size(a, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), mu, dln, &
        offset, bias, out, size(out, kind=c_size_t), out_std, size(out_std, kind=c_size_t), scratch, m, last_detail))
    else
      ms = 0
      status = int(rm_fftlog_fht_scratch_len(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
      if (status /= 0) return
      allocate(scratch(m))
      status = int(rm_fftlog_fht(a, size(a, kind=c_size_t), mu, dln, offset, bias, out, &
        size(out, kind=c_size_t), scratch, m, last_detail))
    end if
  end function fht

  function ifht(a, mu, dln, offset, bias, out, std_dev, out_std) result(status)
    real(c_double), intent(in) :: a(:), mu, dln, offset, bias
    real(c_double), intent(out) :: out(:)
    real(c_double), intent(in), optional :: std_dev(:)
    real(c_double), intent(out), optional :: out_std(:)
    integer :: status
    integer(c_size_t) :: m, ms(1)
    type(rm_complex), allocatable :: scratch(:)
    if (present(std_dev) .neqv. present(out_std)) then
      status = fail(RM_INVALID, 'std_dev', 'give std_dev and out_std together')
      return
    end if
    if (present(std_dev)) then
      ms = 0
      status = int(rm_fftlog_fht_u_scratch_len(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
      if (status /= 0) return
      allocate(scratch(m))
      status = int(rm_fftlog_ifht_u(a, size(a, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), mu, dln, &
        offset, bias, out, size(out, kind=c_size_t), out_std, size(out_std, kind=c_size_t), scratch, m, last_detail))
    else
      ms = 0
      status = int(rm_fftlog_fht_scratch_len(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
      if (status /= 0) return
      allocate(scratch(m))
      status = int(rm_fftlog_ifht(a, size(a, kind=c_size_t), mu, dln, offset, bias, out, &
        size(out, kind=c_size_t), scratch, m, last_detail))
    end if
  end function ifht

  function spherical_bessel(a, l, dln, offset, bias, out, std_dev, out_std) result(status)
    real(c_double), intent(in) :: a(:), l, dln, offset, bias
    real(c_double), intent(out) :: out(:)
    real(c_double), intent(in), optional :: std_dev(:)
    real(c_double), intent(out), optional :: out_std(:)
    integer :: status
    integer(c_size_t) :: m, ms(1)
    type(rm_complex), allocatable :: scratch(:)
    if (present(std_dev) .neqv. present(out_std)) then
      status = fail(RM_INVALID, 'std_dev', 'give std_dev and out_std together')
      return
    end if
    if (present(std_dev)) then
      ms = 0
      status = int(rm_fftlog_fht_u_scratch_len(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
      if (status /= 0) return
      allocate(scratch(m))
      status = int(rm_fftlog_spherical_bessel_u(a, size(a, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), l, dln, &
        offset, bias, out, size(out, kind=c_size_t), out_std, size(out_std, kind=c_size_t), scratch, m, last_detail))
    else
      ms = 0
      status = int(rm_fftlog_fht_scratch_len(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
      if (status /= 0) return
      allocate(scratch(m))
      status = int(rm_fftlog_spherical_bessel(a, size(a, kind=c_size_t), l, dln, offset, bias, out, &
        size(out, kind=c_size_t), scratch, m, last_detail))
    end if
  end function spherical_bessel

  function ispherical_bessel(a, l, dln, offset, bias, out, std_dev, out_std) result(status)
    real(c_double), intent(in) :: a(:), l, dln, offset, bias
    real(c_double), intent(out) :: out(:)
    real(c_double), intent(in), optional :: std_dev(:)
    real(c_double), intent(out), optional :: out_std(:)
    integer :: status
    integer(c_size_t) :: m, ms(1)
    type(rm_complex), allocatable :: scratch(:)
    if (present(std_dev) .neqv. present(out_std)) then
      status = fail(RM_INVALID, 'std_dev', 'give std_dev and out_std together')
      return
    end if
    if (present(std_dev)) then
      ms = 0
      status = int(rm_fftlog_fht_u_scratch_len(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
      if (status /= 0) return
      allocate(scratch(m))
      status = int(rm_fftlog_ispherical_bessel_u(a, size(a, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), l, dln, &
        offset, bias, out, size(out, kind=c_size_t), out_std, size(out_std, kind=c_size_t), scratch, m, last_detail))
    else
      ms = 0
      status = int(rm_fftlog_fht_scratch_len(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
      if (status /= 0) return
      allocate(scratch(m))
      status = int(rm_fftlog_ispherical_bessel(a, size(a, kind=c_size_t), l, dln, offset, bias, out, &
        size(out, kind=c_size_t), scratch, m, last_detail))
    end if
  end function ispherical_bessel

  function mellin(a, dln, c, out, std_dev, out_std) result(status)
    real(c_double), intent(in) :: a(:), dln, c
    complex(c_double), intent(out) :: out(:)
    real(c_double), intent(in), optional :: std_dev(:)
    real(c_double), intent(out), optional :: out_std(:, :)
    integer :: status, i
    integer(c_size_t) :: m, ms(1)
    type(rm_complex), allocatable :: scratch(:), raw(:)
    real(c_double), allocatable :: flat(:)
    if (present(std_dev) .neqv. present(out_std)) then
      status = fail(RM_INVALID, 'std_dev', 'give std_dev and out_std together')
      return
    end if
    ms = 0
      status = int(rm_fftlog_mellin_scratch_len(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
    if (status /= 0) return
    allocate(scratch(m), raw(size(out)))
    if (present(std_dev)) then
      if (size(out_std, 1) /= 3) then
        status = fail(RM_LENGTH, 'out_std', 'needs 3 rows: var_re, var_im, cov')
        return
      end if
      allocate(flat(size(out_std)))
      status = int(rm_fftlog_mellin_u(a, size(a, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), dln, c, raw, &
        size(raw, kind=c_size_t), flat, size(flat, kind=c_size_t), scratch, m, last_detail))
      if (status == 0) out_std = reshape(flat, shape(out_std))
    else
      status = int(rm_fftlog_mellin(a, size(a, kind=c_size_t), dln, c, raw, size(raw, kind=c_size_t), scratch, m, &
        last_detail))
    end if
    if (status == 0) then
      do i = 1, size(out)
        out(i) = cmplx(raw(i)%re, raw(i)%im, kind=c_double)
      end do
    end if
  end function mellin

  function inverse_mellin(a, dln, c, out) result(status)
    complex(c_double), intent(in) :: a(:)
    real(c_double), intent(in) :: dln, c
    real(c_double), intent(out) :: out(:)
    integer :: status, i
    integer(c_size_t) :: m, ms(1)
    type(rm_complex), allocatable :: scratch(:), raw(:)
    ms = 0
      status = int(rm_fftlog_mellin_scratch_len(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
    if (status /= 0) return
    allocate(scratch(m), raw(size(a)))
    do i = 1, size(a)
      raw(i) = rm_complex(real(a(i)), aimag(a(i)))
    end do
    status = int(rm_fftlog_inverse_mellin(raw, size(raw, kind=c_size_t), dln, c, out, size(out, kind=c_size_t), &
      scratch, m, last_detail))
  end function inverse_mellin

  function ln_gamma_f32(z, out) result(status)
    complex(c_float), intent(in) :: z
    complex(c_float), intent(out) :: out
    integer :: status
    type(rm_complex_f32) :: loc(1)
    loc(1)%re = 0
    loc(1)%im = 0
    status = int(rm_fftlog_ln_gamma_f32(rm_complex_f32(real(z, c_float), aimag(z)), loc, last_detail))
    if (status == 0) then
      out = cmplx(loc(1)%re, loc(1)%im, kind=c_float)
    else
      out = (0, 0)
    end if
  end function ln_gamma_f32

  function reciprocal_center_f32(center, offset, out) result(status)
    real(c_float), intent(in) :: center
    real(c_float), intent(in) :: offset
    real(c_float), intent(out) :: out
    integer :: status
    real(c_float) :: loc(1)
    loc = 0
    status = int(rm_fftlog_reciprocal_center_f32(center, offset, loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function reciprocal_center_f32

  function low_ringing_offset_f32(mu, bias, dln, initial, out) result(status)
    real(c_float), intent(in) :: mu
    real(c_float), intent(in) :: bias
    real(c_float), intent(in) :: dln
    real(c_float), intent(in) :: initial
    real(c_float), intent(out) :: out
    integer :: status
    real(c_float) :: loc(1)
    loc = 0
    status = int(rm_fftlog_low_ringing_offset_f32(mu, bias, dln, initial, loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function low_ringing_offset_f32

  function fht_scratch_len_f32(n, out) result(status)
    integer, intent(in) :: n
    integer(c_size_t), intent(out) :: out
    integer :: status
    integer(c_size_t) :: loc(1)
    loc = 0
    status = int(rm_fftlog_fht_scratch_len_f32(int(n, c_size_t), loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function fht_scratch_len_f32

  function new_complex_f32(re, im, out) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: im
    complex(c_float), intent(out) :: out
    integer :: status
    type(rm_complex_f32) :: loc(1)
    loc(1)%re = 0
    loc(1)%im = 0
    status = int(rm_fftlog_new_f32(re, im, loc, last_detail))
    if (status == 0) then
      out = cmplx(loc(1)%re, loc(1)%im, kind=c_float)
    else
      out = (0, 0)
    end if
  end function new_complex_f32

  function from_f64_f32(v, out) result(status)
    real(c_double), intent(in) :: v
    real(c_float), intent(out) :: out
    integer :: status
    real(c_float) :: loc(1)
    loc = 0
    status = int(rm_fftlog_from_f64_f32(v, loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function from_f64_f32

  function to_f64_f32(v, out) result(status)
    real(c_float), intent(in) :: v
    real(c_double), intent(out) :: out
    integer :: status
    real(c_double) :: loc(1)
    loc = 0
    status = int(rm_fftlog_to_f64_f32(v, loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function to_f64_f32

  function is_finite_f_f32(v, out) result(status)
    real(c_float), intent(in) :: v
    logical, intent(out) :: out
    integer :: status
    integer(c_int32_t) :: loc(1)
    loc = 0
    status = int(rm_fftlog_is_finite_f32(v, loc, last_detail))
    if (status == 0) then
      out = loc(1) /= 0
    else
      out = .false.
    end if
  end function is_finite_f_f32

  function ln_f_f32(v, out) result(status)
    real(c_float), intent(in) :: v
    real(c_float), intent(out) :: out
    integer :: status
    real(c_float) :: loc(1)
    loc = 0
    status = int(rm_fftlog_ln_f32(v, loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function ln_f_f32

  function atan2_f_f32(v, x, out) result(status)
    real(c_float), intent(in) :: v
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: out
    integer :: status
    real(c_float) :: loc(1)
    loc = 0
    status = int(rm_fftlog_atan2_f32(v, x, loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function atan2_f_f32

  function hypot_f_f32(v, y, out) result(status)
    real(c_float), intent(in) :: v
    real(c_float), intent(in) :: y
    real(c_float), intent(out) :: out
    integer :: status
    real(c_float) :: loc(1)
    loc = 0
    status = int(rm_fftlog_hypot_f32(v, y, loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function hypot_f_f32

  function amplitude_phase_std_f32(re, im, var_re, var_im, cov, out) result(status)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: im
    real(c_float), intent(in) :: var_re
    real(c_float), intent(in) :: var_im
    real(c_float), intent(in) :: cov
    real(c_float), intent(out) :: out
    integer :: status
    real(c_float) :: loc(1)
    loc = 0
    status = int(rm_fftlog_amplitude_phase_std_f32(re, im, var_re, var_im, cov, loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function amplitude_phase_std_f32

  function mellin_scratch_len_f32(n, out) result(status)
    integer, intent(in) :: n
    integer(c_size_t), intent(out) :: out
    integer :: status
    integer(c_size_t) :: loc(1)
    loc = 0
    status = int(rm_fftlog_mellin_scratch_len_f32(int(n, c_size_t), loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function mellin_scratch_len_f32

  function fht_u_scratch_len_f32(n, out) result(status)
    integer, intent(in) :: n
    integer(c_size_t), intent(out) :: out
    integer :: status
    integer(c_size_t) :: loc(1)
    loc = 0
    status = int(rm_fftlog_fht_u_scratch_len_f32(int(n, c_size_t), loc, last_detail))
    if (status == 0) then
      out = loc(1)
    else
      out = 0
    end if
  end function fht_u_scratch_len_f32

  function log_grid_f32(center, dln, out) result(status)
    real(c_float), intent(in) :: center, dln
    real(c_float), intent(out) :: out(:)
    integer :: status
    status = int(rm_fftlog_log_grid_f32(center, dln, out, size(out, kind=c_size_t), last_detail))
  end function log_grid_f32

  function coefficients_f32(mu, bias, n, dln, offset, out) result(status)
    real(c_float), intent(in) :: mu, bias, dln, offset
    integer, intent(in) :: n
    complex(c_float), intent(out) :: out(:)
    integer :: status, i
    type(rm_complex_f32), allocatable :: raw(:), work(:)
    if (n < 0) then
      status = fail(RM_INVALID, 'n', 'must not be negative')
      return
    end if
    allocate(raw(size(out)), work(n / 2 + 1))
    status = int(rm_fftlog_coefficients_f32(mu, bias, int(n, c_size_t), dln, offset, raw, size(raw, kind=c_size_t), &
      work, size(work, kind=c_size_t), last_detail))
    if (status == 0) then
      do i = 1, size(out)
        out(i) = cmplx(raw(i)%re, raw(i)%im, kind=c_float)
      end do
    end if
  end function coefficients_f32

  function fht_f32(a, mu, dln, offset, bias, out, std_dev, out_std) result(status)
    real(c_float), intent(in) :: a(:), mu, dln, offset, bias
    real(c_float), intent(out) :: out(:)
    real(c_float), intent(in), optional :: std_dev(:)
    real(c_float), intent(out), optional :: out_std(:)
    integer :: status
    integer(c_size_t) :: m, ms(1)
    type(rm_complex_f32), allocatable :: scratch(:)
    if (present(std_dev) .neqv. present(out_std)) then
      status = fail(RM_INVALID, 'std_dev', 'give std_dev and out_std together')
      return
    end if
    if (present(std_dev)) then
      ms = 0
      status = int(rm_fftlog_fht_u_scratch_len_f32(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
      if (status /= 0) return
      allocate(scratch(m))
      status = int(rm_fftlog_fht_u_f32(a, size(a, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), mu, dln, &
        offset, bias, out, size(out, kind=c_size_t), out_std, size(out_std, kind=c_size_t), scratch, m, last_detail))
    else
      ms = 0
      status = int(rm_fftlog_fht_scratch_len_f32(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
      if (status /= 0) return
      allocate(scratch(m))
      status = int(rm_fftlog_fht_f32(a, size(a, kind=c_size_t), mu, dln, offset, bias, out, &
        size(out, kind=c_size_t), scratch, m, last_detail))
    end if
  end function fht_f32

  function ifht_f32(a, mu, dln, offset, bias, out, std_dev, out_std) result(status)
    real(c_float), intent(in) :: a(:), mu, dln, offset, bias
    real(c_float), intent(out) :: out(:)
    real(c_float), intent(in), optional :: std_dev(:)
    real(c_float), intent(out), optional :: out_std(:)
    integer :: status
    integer(c_size_t) :: m, ms(1)
    type(rm_complex_f32), allocatable :: scratch(:)
    if (present(std_dev) .neqv. present(out_std)) then
      status = fail(RM_INVALID, 'std_dev', 'give std_dev and out_std together')
      return
    end if
    if (present(std_dev)) then
      ms = 0
      status = int(rm_fftlog_fht_u_scratch_len_f32(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
      if (status /= 0) return
      allocate(scratch(m))
      status = int(rm_fftlog_ifht_u_f32(a, size(a, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), mu, dln, &
        offset, bias, out, size(out, kind=c_size_t), out_std, size(out_std, kind=c_size_t), scratch, m, last_detail))
    else
      ms = 0
      status = int(rm_fftlog_fht_scratch_len_f32(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
      if (status /= 0) return
      allocate(scratch(m))
      status = int(rm_fftlog_ifht_f32(a, size(a, kind=c_size_t), mu, dln, offset, bias, out, &
        size(out, kind=c_size_t), scratch, m, last_detail))
    end if
  end function ifht_f32

  function spherical_bessel_f32(a, l, dln, offset, bias, out, std_dev, out_std) result(status)
    real(c_float), intent(in) :: a(:), l, dln, offset, bias
    real(c_float), intent(out) :: out(:)
    real(c_float), intent(in), optional :: std_dev(:)
    real(c_float), intent(out), optional :: out_std(:)
    integer :: status
    integer(c_size_t) :: m, ms(1)
    type(rm_complex_f32), allocatable :: scratch(:)
    if (present(std_dev) .neqv. present(out_std)) then
      status = fail(RM_INVALID, 'std_dev', 'give std_dev and out_std together')
      return
    end if
    if (present(std_dev)) then
      ms = 0
      status = int(rm_fftlog_fht_u_scratch_len_f32(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
      if (status /= 0) return
      allocate(scratch(m))
      status = int(rm_fftlog_spherical_bessel_u_f32(a, size(a, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), l, dln, &
        offset, bias, out, size(out, kind=c_size_t), out_std, size(out_std, kind=c_size_t), scratch, m, last_detail))
    else
      ms = 0
      status = int(rm_fftlog_fht_scratch_len_f32(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
      if (status /= 0) return
      allocate(scratch(m))
      status = int(rm_fftlog_spherical_bessel_f32(a, size(a, kind=c_size_t), l, dln, offset, bias, out, &
        size(out, kind=c_size_t), scratch, m, last_detail))
    end if
  end function spherical_bessel_f32

  function ispherical_bessel_f32(a, l, dln, offset, bias, out, std_dev, out_std) result(status)
    real(c_float), intent(in) :: a(:), l, dln, offset, bias
    real(c_float), intent(out) :: out(:)
    real(c_float), intent(in), optional :: std_dev(:)
    real(c_float), intent(out), optional :: out_std(:)
    integer :: status
    integer(c_size_t) :: m, ms(1)
    type(rm_complex_f32), allocatable :: scratch(:)
    if (present(std_dev) .neqv. present(out_std)) then
      status = fail(RM_INVALID, 'std_dev', 'give std_dev and out_std together')
      return
    end if
    if (present(std_dev)) then
      ms = 0
      status = int(rm_fftlog_fht_u_scratch_len_f32(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
      if (status /= 0) return
      allocate(scratch(m))
      status = int(rm_fftlog_ispherical_bessel_u_f32(a, size(a, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), l, dln, &
        offset, bias, out, size(out, kind=c_size_t), out_std, size(out_std, kind=c_size_t), scratch, m, last_detail))
    else
      ms = 0
      status = int(rm_fftlog_fht_scratch_len_f32(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
      if (status /= 0) return
      allocate(scratch(m))
      status = int(rm_fftlog_ispherical_bessel_f32(a, size(a, kind=c_size_t), l, dln, offset, bias, out, &
        size(out, kind=c_size_t), scratch, m, last_detail))
    end if
  end function ispherical_bessel_f32

  function mellin_f32(a, dln, c, out, std_dev, out_std) result(status)
    real(c_float), intent(in) :: a(:), dln, c
    complex(c_float), intent(out) :: out(:)
    real(c_float), intent(in), optional :: std_dev(:)
    real(c_float), intent(out), optional :: out_std(:, :)
    integer :: status, i
    integer(c_size_t) :: m, ms(1)
    type(rm_complex_f32), allocatable :: scratch(:), raw(:)
    real(c_float), allocatable :: flat(:)
    if (present(std_dev) .neqv. present(out_std)) then
      status = fail(RM_INVALID, 'std_dev', 'give std_dev and out_std together')
      return
    end if
    ms = 0
      status = int(rm_fftlog_mellin_scratch_len_f32(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
    if (status /= 0) return
    allocate(scratch(m), raw(size(out)))
    if (present(std_dev)) then
      if (size(out_std, 1) /= 3) then
        status = fail(RM_LENGTH, 'out_std', 'needs 3 rows: var_re, var_im, cov')
        return
      end if
      allocate(flat(size(out_std)))
      status = int(rm_fftlog_mellin_u_f32(a, size(a, kind=c_size_t), std_dev, size(std_dev, kind=c_size_t), dln, c, raw, &
        size(raw, kind=c_size_t), flat, size(flat, kind=c_size_t), scratch, m, last_detail))
      if (status == 0) out_std = reshape(flat, shape(out_std))
    else
      status = int(rm_fftlog_mellin_f32(a, size(a, kind=c_size_t), dln, c, raw, size(raw, kind=c_size_t), scratch, m, &
        last_detail))
    end if
    if (status == 0) then
      do i = 1, size(out)
        out(i) = cmplx(raw(i)%re, raw(i)%im, kind=c_float)
      end do
    end if
  end function mellin_f32

  function inverse_mellin_f32(a, dln, c, out) result(status)
    complex(c_float), intent(in) :: a(:)
    real(c_float), intent(in) :: dln, c
    real(c_float), intent(out) :: out(:)
    integer :: status, i
    integer(c_size_t) :: m, ms(1)
    type(rm_complex_f32), allocatable :: scratch(:), raw(:)
    ms = 0
      status = int(rm_fftlog_mellin_scratch_len_f32(size(a, kind=c_size_t), ms, last_detail))
      m = ms(1)
    if (status /= 0) return
    allocate(scratch(m), raw(size(a)))
    do i = 1, size(a)
      raw(i) = rm_complex_f32(real(a(i)), aimag(a(i)))
    end do
    status = int(rm_fftlog_inverse_mellin_f32(raw, size(raw, kind=c_size_t), dln, c, out, size(out, kind=c_size_t), &
      scratch, m, last_detail))
  end function inverse_mellin_f32

  function hankel_ogata_nodes(nu, k, n, h, out) result(status)
    integer, intent(in) :: nu, n
    real(c_double), intent(in) :: k, h
    real(c_double), intent(out) :: out(:)
    integer :: status
    if (n < 0) then
      status = fail(RM_INVALID, 'n', 'must not be negative')
      return
    end if
    status = int(rm_fftlog_hankel_ogata_nodes(int(nu, c_int32_t), k, int(n, c_size_t), h, out, &
      size(out, kind=c_size_t), last_detail))
  end function hankel_ogata_nodes

  function hankel_ogata(a, nu, k, n, h, value, error) result(status)
    real(c_double), intent(in) :: a(:), k, h
    integer, intent(in) :: nu, n
    real(c_double), intent(out) :: value, error
    integer :: status
    real(c_double) :: res(2)
    res = 0
    value = 0
    error = 0
    if (n < 0) then
      status = fail(RM_INVALID, 'n', 'must not be negative')
      return
    end if
    status = int(rm_fftlog_hankel_ogata(a, size(a, kind=c_size_t), int(nu, c_int32_t), k, int(n, c_size_t), h, &
      res, 2_c_size_t, last_detail))
    value = res(1)
    error = res(2)
  end function hankel_ogata

end module ricemath_fftlog
