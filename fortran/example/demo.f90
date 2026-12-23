program demo
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_fftlog
  implicit none
  integer, parameter :: dp = c_double
  complex(dp) :: lg
  real(dp) :: grid(3), x(4), y(4), bad(2)
  integer :: st

  st = ln_gamma((5.0_dp, 0.0_dp), lg)
  print '(a,f9.6)', 'ln_gamma(5) = ', real(lg)
  st = log_grid(1.0_dp, 0.5_dp, grid)
  print '(a,3f10.6)', 'log_grid    = ', grid
  x = [1.0_dp, 2.0_dp, 3.0_dp, 4.0_dp]
  st = fht(x, 0.0_dp, 0.25_dp, 0.0_dp, 0.0_dp, y)
  print '(a,4f10.6)', 'fht         = ', y
  st = log_grid(-1.0_dp, 0.5_dp, bad)
  if (st /= RM_OK) print '(2a)', 'error: ', last_error_message()
end program demo
