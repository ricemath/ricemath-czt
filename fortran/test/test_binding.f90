! Given the C header, when each Fortran binding is called, then it agrees with C.
program test_binding
  use ricemath_czt
  implicit none
  type(complex64) :: x(2), out(2)
  type(error_detail) :: detail
  integer(c_int32_t) :: status
  x = complex64(1.0_c_double, 0.0_c_double)
  status = czt_direct(x, 0.0_c_double, 0.5_c_double, out, detail)
  if (status /= status_ok) stop 1
  if (abs(out(1)%re - 2.0_c_double) > 1e-12_c_double) stop 2
end program
