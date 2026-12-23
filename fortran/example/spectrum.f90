program spectrum
  use ricemath_czt
  implicit none
  type(complex64) :: x(2), out(2), scratch(8)
  type(error_detail) :: detail
  integer(c_int32_t) :: status
  x = complex64(1.0_c_double, 0.0_c_double)
  status = czt(x, 0.0_c_double, 0.5_c_double, out, scratch, detail)
  if (status /= status_ok) then
    print *, 'Transform error:', status
  else
    print '(2F8.3)', out%re
  end if
end program
