! Replays tests/fixtures/values.tsv through the Fortran binding, then checks the other
! functions, uncertainty, errors and the single precision functions.
program check
  use, intrinsic :: iso_c_binding, only: c_double, c_float, c_size_t
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_positive_inf
  use ricemath_fftlog
  implicit none
  integer, parameter :: dp = c_double
  integer :: failures = 0, checks = 0

  call replay_fixtures()
  call test_helpers()
  call test_transforms()
  call test_uncertainty()
  call test_mellin_ogata()
  call test_single_precision()
  call test_errors()

  if (failures /= 0) then
    print '(a,i0,a,i0,a)', 'FAILED: ', failures, ' of ', checks, ' checks'
    error stop 1
  end if
  print '(a,i0,a)', 'ok: ', checks, ' checks'

contains

  subroutine expect(cond, label)
    logical, intent(in) :: cond
    character(*), intent(in) :: label
    checks = checks + 1
    if (.not. cond) then
      failures = failures + 1
      print '(2a)', 'check failed: ', label
    end if
  end subroutine expect

  ! Split text at a separator. Empty fields are kept.
  subroutine split(text, sep, parts, n)
    character(*), intent(in) :: text
    character(1), intent(in) :: sep
    character(len=:), allocatable, intent(out) :: parts(:)
    integer, intent(out) :: n
    integer :: i, start, w
    w = max(len(text), 1)
    allocate(character(len=w) :: parts(count_sep(text, sep) + 1))
    n = 0
    start = 1
    do i = 1, len(text) + 1
      if (i == len(text) + 1 .or. text(min(i, len(text)):min(i, len(text))) == sep) then
        if (i == len(text) + 1 .or. len(text) > 0) then
          n = n + 1
          if (i > start) then
            parts(n) = text(start:i - 1)
          else
            parts(n) = ''
          end if
          start = i + 1
        end if
      end if
    end do
  end subroutine split

  function count_sep(text, sep) result(k)
    character(*), intent(in) :: text
    character(1), intent(in) :: sep
    integer :: k, i
    k = 0
    do i = 1, len(text)
      if (text(i:i) == sep) k = k + 1
    end do
  end function count_sep

  function numbers(text) result(v)
    character(*), intent(in) :: text
    real(dp), allocatable :: v(:)
    character(len=:), allocatable :: parts(:)
    integer :: n, i
    if (len_trim(text) == 0) then
      allocate(v(0))
      return
    end if
    call split(text, ',', parts, n)
    allocate(v(n))
    do i = 1, n
      read (parts(i), *) v(i)
    end do
  end function numbers

  function close_to(got, want, tol) result(ok)
    real(dp), intent(in) :: got(:), want(:), tol
    logical :: ok
    ok = size(got) == size(want)
    if (ok) ok = all(abs(got - want) <= tol)
  end function close_to

  subroutine replay_fixtures()
    character(len=:), allocatable :: path
    character(len=20000) :: line
    character(len=:), allocatable :: f(:), a(:)
    integer :: u, ios, nf, na, count_lg, count_lr, count_co, count_fht, count_gp, st, n
    real(dp) :: scale, tol, offset
    real(dp), allocatable :: want(:), got(:), data(:)
    complex(dp) :: z, z0
    complex(dp), allocatable :: c(:)
    integer :: i
    character(len=512) :: env
    integer :: envlen

    call get_environment_variable('RM_FIXTURES', env, envlen)
    if (envlen > 0) then
      path = trim(env)
    else
      path = '../tests/fixtures/values.tsv'
    end if
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    call expect(ios == 0, 'fixture file opens')
    if (ios /= 0) return
    count_lg = 0; count_lr = 0; count_co = 0; count_fht = 0; count_gp = 0
    read (u, '(a)', iostat=ios) line
    read (u, '(a)', iostat=ios) line
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0) cycle
      call split(trim(line), char(9), f, nf)
      call split(trim(f(2)), ';', a, na)
      scale = 1
      if (nf >= 5) then
        if (len_trim(f(5)) > 0) read (f(5), *) scale
      end if
      want = numbers(trim(f(4)))
      tol = 512 * epsilon(1.0_dp) * scale
      select case (trim(f(1)))
      case ('ln_gamma')
        count_lg = count_lg + 1
        z0 = cmplx(num(a(1)), num(a(2)), kind=dp)
        st = ln_gamma(z0, z)
        call expect(st == 0, 'ln_gamma status')
        got = [real(z), aimag(z)]
        call expect(close_to(got, want, tol), 'ln_gamma ' // trim(a(1)) // ' ' // trim(a(2)))
      case ('low_ringing_offset')
        count_lr = count_lr + 1
        st = low_ringing_offset(num(a(1)), num(a(2)), num(a(3)), num(a(4)), offset)
        call expect(st == 0, 'low_ringing_offset status')
        call expect(close_to([offset], want, tol), 'low_ringing_offset ' // trim(f(2)))
      case ('coefficients')
        count_co = count_co + 1
        n = nint(num(a(3)))
        allocate(c(n / 2 + 1))
        st = coefficients(num(a(1)), num(a(2)), n, num(a(4)), num(a(5)), c)
        call expect(st == 0, 'coefficients status')
        if (allocated(got)) deallocate(got)
        allocate(got(2 * size(c)))
        do i = 1, size(c)
          got(2 * i - 1) = real(c(i))
          got(2 * i) = aimag(c(i))
        end do
        call expect(close_to(got, want, tol), 'coefficients ' // trim(f(2)))
        deallocate(c, got)
      case ('fht')
        count_fht = count_fht + 1
        data = numbers(trim(a(5)))
        if (allocated(got)) deallocate(got)
        allocate(got(size(data)))
        st = fht(data, num(a(1)), num(a(3)), num(a(4)), num(a(2)), got)
        call expect(st == 0, 'fht status')
        call expect(close_to(got, want, tol), 'fht ' // trim(a(1)) // ' ' // trim(a(2)))
        deallocate(got)
      case ('gaussian_pair')
        count_gp = count_gp + 1
        data = numbers(trim(a(3)))
        if (allocated(got)) deallocate(got)
        allocate(got(size(data)))
        st = fht(data, num(a(1)), num(a(2)), 0.0_dp, 0.0_dp, got)
        call expect(st == 0 .and. all(abs(got) < huge(1.0_dp)), 'gaussian_pair')
        deallocate(got)
      case default
        call expect(.false., 'unknown fixture function ' // trim(f(1)))
      end select
    end do
    close (u)
    call expect(count_lg == 72, 'ln_gamma fixture count')
    call expect(count_lr == 18, 'low_ringing_offset fixture count')
    call expect(count_co == 36, 'coefficients fixture count')
    call expect(count_fht == 18, 'fht fixture count')
    call expect(count_gp == 2, 'gaussian_pair fixture count')
  end subroutine replay_fixtures

  function num(text) result(v)
    character(*), intent(in) :: text
    real(dp) :: v
    read (text, *) v
  end function num

  subroutine test_helpers()
    integer :: st
    integer(c_size_t) :: m
    real(dp) :: g(5), x
    complex(dp) :: z
    logical :: fin
    st = fht_scratch_len(8, m)
    call expect(st == 0 .and. m == 13, 'fht_scratch_len 8')
    st = fht_u_scratch_len(8, m)
    call expect(st == 0 .and. m == 16, 'fht_u_scratch_len 8')
    st = mellin_scratch_len(8, m)
    call expect(st == 0 .and. m == 8, 'mellin_scratch_len 8')
    st = log_grid(2.0_dp, 0.5_dp, g)
    call expect(st == 0 .and. abs(g(3) - 2.0_dp) < 1.0e-13_dp, 'log_grid centre')
    st = new_complex(1.0_dp, 2.0_dp, z)
    call expect(st == 0 .and. z == (1.0_dp, 2.0_dp), 'new_complex')
    st = is_finite_f(1.0_dp, fin)
    call expect(st == 0 .and. fin, 'is_finite_f 1')
    st = is_finite_f(ieee_value(1.0_dp, ieee_positive_inf), fin)
    call expect(st == 0 .and. .not. fin, 'is_finite_f inf')
    st = hypot_f(3.0_dp, 4.0_dp, x)
    call expect(st == 0 .and. abs(x - 5.0_dp) < 1.0e-14_dp, 'hypot_f')
    st = atan2_f(0.0_dp, 1.0_dp, x)
    call expect(st == 0 .and. x == 0.0_dp, 'atan2_f')
    st = ln_f(1.0_dp, x)
    call expect(st == 0 .and. x == 0.0_dp, 'ln_f')
    st = from_f64(1.5_dp, x)
    call expect(st == 0 .and. x == 1.5_dp, 'from_f64')
    st = to_f64(1.5_dp, x)
    call expect(st == 0 .and. x == 1.5_dp, 'to_f64')
    st = reciprocal_center(1.0_dp, 0.0_dp, x)
    call expect(st == 0 .and. abs(x - 1.0_dp) < 1.0e-14_dp, 'reciprocal_center')
    st = low_ringing_offset(0.0_dp, 0.0_dp, 0.25_dp, 0.0_dp, x)
    call expect(st == 0 .and. abs(x - 0.0320812482162669_dp) < 1.0e-12_dp, 'low_ringing_offset value')
    st = amplitude_phase_std(3.0_dp, 4.0_dp, 0.01_dp, 0.01_dp, 0.0_dp, x)
    call expect(st == 0, 'amplitude_phase_std status')
  end subroutine test_helpers

  subroutine test_transforms()
    real(dp) :: x(8), y(8), back(8), s(1)
    integer :: st, i
    x = [(real(i, dp), i=1, 8)]
    st = fht(x, 0.5_dp, 0.25_dp, 0.0_dp, 0.0_dp, y)
    call expect(st == 0, 'fht status')
    st = ifht(y, 0.5_dp, 0.25_dp, 0.0_dp, 0.0_dp, back)
    call expect(st == 0 .and. all(abs(back - x) < 1.0e-10_dp), 'ifht undoes fht')
    st = spherical_bessel(x(1:4), 0.0_dp, 0.25_dp, 0.0_dp, 0.0_dp, y(1:4))
    call expect(st == 0, 'spherical_bessel status')
    st = ispherical_bessel(y(1:4), 0.0_dp, 0.25_dp, 0.0_dp, 0.0_dp, back(1:4))
    call expect(st == 0 .and. all(abs(back(1:4) - x(1:4)) < 1.0e-10_dp), 'ispherical_bessel undoes it')
    s = 0
  end subroutine test_transforms

  subroutine test_uncertainty()
    real(dp) :: x(8), plain(8), val(8), sd(8), zero(8), sig(1)
    integer :: st, i, k
    x = [(real(i, dp), i=1, 8)]
    sig = 0.1_dp
    do k = 1, 4
      select case (k)
      case (1)
        st = fht(x, 0.0_dp, 0.25_dp, 0.0_dp, 0.0_dp, plain)
        st = fht(x, 0.0_dp, 0.25_dp, 0.0_dp, 0.0_dp, val, sig, sd)
      case (2)
        st = ifht(x, 0.0_dp, 0.25_dp, 0.0_dp, 0.0_dp, plain)
        st = ifht(x, 0.0_dp, 0.25_dp, 0.0_dp, 0.0_dp, val, sig, sd)
      case (3)
        st = spherical_bessel(x, 0.0_dp, 0.25_dp, 0.0_dp, 0.0_dp, plain)
        st = spherical_bessel(x, 0.0_dp, 0.25_dp, 0.0_dp, 0.0_dp, val, sig, sd)
      case default
        st = ispherical_bessel(x, 0.0_dp, 0.25_dp, 0.0_dp, 0.0_dp, plain)
        st = ispherical_bessel(x, 0.0_dp, 0.25_dp, 0.0_dp, 0.0_dp, val, sig, sd)
      end select
      call expect(st == 0, 'uncertainty status')
      call expect(all(val == plain), 'values equal with and without std_dev')
      call expect(all(sd > 0), 'uncertainty positive')
    end do
    zero = 0
    st = fht(x, 0.0_dp, 0.25_dp, 0.0_dp, 0.0_dp, val, zero, sd)
    call expect(st == 0 .and. all(sd == 0), 'zero input uncertainty gives zero')
    st = fht(x, 0.0_dp, 0.25_dp, 0.0_dp, 0.0_dp, val, std_dev=zero)
    call expect(st /= 0, 'std_dev without out_std is rejected')
  end subroutine test_uncertainty

  subroutine test_mellin_ogata()
    real(dp) :: x(4), back(4), var(3, 4), sig(1), nodes(5), value, err
    complex(dp) :: m(4), m2(4)
    integer :: st
    x = [1.0_dp, 2.0_dp, 3.0_dp, 4.0_dp]
    st = mellin(x, 0.5_dp, 0.0_dp, m)
    call expect(st == 0, 'mellin status')
    st = inverse_mellin(m, 0.5_dp, 0.0_dp, back)
    call expect(st == 0 .and. all(abs(back - x) < 1.0e-10_dp), 'inverse_mellin undoes mellin')
    sig = 0.1_dp
    st = mellin(x, 0.5_dp, 0.0_dp, m2, sig, var)
    call expect(st == 0 .and. all(m2 == m) .and. all(var(1:2, :) >= 0), 'mellin with std_dev')
    st = hankel_ogata_nodes(0, 1.0_dp, 5, 0.005_dp, nodes)
    call expect(st == 0 .and. all(nodes > 0), 'hankel_ogata_nodes')
    st = hankel_ogata(gauss_samples(), 0, 1.0_dp, 2000, 0.005_dp, value, err)
    call expect(st == 0 .and. err >= 0, 'hankel_ogata status')
  end subroutine test_mellin_ogata

  ! Samples of exp(-x*x/2) at the Ogata nodes for nu = 0, k = 1, n = 2000, h = 0.005.
  function gauss_samples() result(v)
    real(dp), allocatable :: v(:)
    integer :: st
    allocate(v(2000))
    st = hankel_ogata_nodes(0, 1.0_dp, 2000, 0.005_dp, v)
    v = exp(-v * v / 2.0_dp)
  end function gauss_samples

  subroutine test_single_precision()
    real(c_float) :: x(8), y(8), back(8), sd(8), sig(1), plain(8)
    integer :: st, i
    complex(c_float) :: z
    real(c_float) :: r
    x = [(real(i, c_float), i=1, 8)]
    st = fht_f32(x, 0.5_c_float, 0.25_c_float, 0.0_c_float, 0.0_c_float, plain)
    call expect(st == 0, 'fht_f32 status')
    st = ifht_f32(plain, 0.5_c_float, 0.25_c_float, 0.0_c_float, 0.0_c_float, back)
    call expect(st == 0 .and. all(abs(back - x) < 1.0e-3_c_float), 'ifht_f32 undoes fht_f32')
    sig = 0.1_c_float
    st = fht_f32(x, 0.5_c_float, 0.25_c_float, 0.0_c_float, 0.0_c_float, y, sig, sd)
    call expect(st == 0 .and. all(y == plain) .and. all(sd > 0), 'fht_f32 with std_dev')
    st = ln_gamma_f32((5.0_c_float, 0.0_c_float), z)
    call expect(st == 0 .and. abs(real(z) - 3.178054_c_float) < 1.0e-4_c_float, 'ln_gamma_f32')
    st = hypot_f_f32(3.0_c_float, 4.0_c_float, r)
    call expect(st == 0 .and. abs(r - 5.0_c_float) < 1.0e-5_c_float, 'hypot_f_f32')
  end subroutine test_single_precision

  subroutine test_errors()
    real(dp) :: g(3), x(4), y(4), back(4), v, e
    complex(dp) :: c(5)
    integer :: st
    integer(c_size_t) :: m
    st = log_grid(-1.0_dp, 0.5_dp, g)
    call expect(st == RM_INVALID, 'log_grid rejects a negative centre')
    call expect(last_error_kind() == RM_INVALID, 'error kind is invalid')
    call expect(last_error_argument() == 'center', 'error names the argument')
    call expect(index(last_error_message(), 'center') == 1, 'error message starts with the argument')
    x = 1.0_dp
    st = fht(x, 0.0_dp, -0.25_dp, 0.0_dp, 0.0_dp, y)
    call expect(st == RM_INVALID, 'fht rejects a negative step')
    st = fht(x, 0.0_dp, 0.25_dp, 0.0_dp, 0.0_dp, y(1:3))
    call expect(st == RM_LENGTH, 'fht rejects a short output')
    st = fht(x, 0.0_dp, 0.25_dp, 0.0_dp, 0.0_dp, y, [-1.0_dp], back)
    call expect(st /= 0, 'fht rejects a negative std_dev')
    st = coefficients(0.0_dp, 0.0_dp, -1, 0.25_dp, 0.0_dp, c)
    call expect(st == RM_INVALID, 'coefficients rejects a negative count')
    st = coefficients(0.0_dp, 0.0_dp, 8, 0.25_dp, 0.0_dp, c(1:2))
    call expect(st /= 0, 'coefficients rejects a wrong output size')
    st = ln_gamma((-1.0_dp, 0.0_dp), c(1))
    call expect(st /= 0, 'ln_gamma rejects a pole')
    st = hankel_ogata(x, 0, -1.0_dp, 10, 0.1_dp, v, e)
    call expect(st /= 0, 'hankel_ogata rejects a negative k')
    st = hankel_ogata(x, 0, 1.0_dp, -1, 0.1_dp, v, e)
    call expect(st == RM_INVALID, 'hankel_ogata rejects a negative count')
    st = fht_scratch_len(4, m)
    call expect(st == 0, 'the library works after errors')
  end subroutine test_errors

end program check
