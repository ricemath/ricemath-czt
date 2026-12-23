! Given boundary inputs, return a status and keep the caller running.
program test_edges
  use ricemath_czt
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  implicit none
  call test64()
  call test32()
  print '(A)', 'Fortran: error recovery, buffer boundaries, and array sections PASS'
contains
  subroutine test64()
    type(complex64) :: x(2), out(4), sigma(1), scratch(12)
    type(variance64) :: variance(2)
    type(error_detail) :: detail
    real(c_double) :: frequencies(1), nan
    character(c_char) :: text(64), short_text(1), empty_text(0)
    integer(c_size_t) :: needed, count
    integer(c_int32_t) :: status
    x = complex64(1.0_c_double, 0.0_c_double)
    out = complex64(-99.0_c_double, -99.0_c_double)
    sigma = complex64(0.5_c_double, 0.5_c_double)
    nan = ieee_value(0.0_c_double, ieee_quiet_nan)

    ! The complete page example also exercises output sections.
    status = czt(x, 0.0_c_double, 0.5_c_double, out(1:4:2), scratch, detail)
    call require(status == status_ok, 'page example')
    call require(abs(out(1)%re - 2.0_c_double) < 1e-5_c_double, 'page result at zero')
    call require(abs(out(3)%re) < 1e-5_c_double, 'page result at half')
    call require(abs(out(2)%re + 99.0_c_double) < epsilon(1.0_c_double), 'section gaps unchanged')

    status = czt(x, 0.0_c_double, 0.5_c_double, out(:2), scratch(:1), detail)
    call require(status == status_length, 'short scratch')
    status = czt(x, 0.0_c_double, 0.5_c_double, out(:2), scratch, detail, std_dev=sigma)
    call require(status == status_length, 'variance required with std_dev')
    call require(detail%name(1) == 's', 'argument named')
    status = czt(x, 0.0_c_double, 0.5_c_double, out(:2), scratch, detail, variance=variance)
    call require(status == status_length, 'std_dev required with variance')

    sigma = complex64(-1.0_c_double, 0.0_c_double)
    status = czt(x, 0.0_c_double, 0.5_c_double, out(:2), scratch, detail, sigma, variance)
    call require(status == status_invalid_input, 'negative uncertainty')
    call require(detail%name(1) == 's', 'C argument named')
    sigma = complex64(nan, 0.0_c_double)
    status = czt(x, 0.0_c_double, 0.5_c_double, out(:2), scratch, detail, sigma, variance)
    call require(status == status_invalid_input, 'nonfinite uncertainty')
    sigma = complex64(0.5_c_double, 0.5_c_double)
    status = czt(x, 0.0_c_double, 0.5_c_double, out(:2), scratch, detail, sigma, variance(:1))
    call require(status == status_length, 'variance length')
    status = czt(x, 0.0_c_double, 0.5_c_double, out(:2), scratch, detail, sigma(:0), variance)
    call require(status == status_length, 'empty uncertainty')

    x(1)%re = nan
    status = czt_direct(x, 0.0_c_double, 0.5_c_double, out(:2), detail)
    call require(status == status_invalid_input, 'nonfinite sample')
    x(1)%re = 1.0_c_double
    status = czt_direct(x, 2.0_c_double, 0.5_c_double, out(:2), detail)
    call require(status == status_invalid_input, 'invalid frequency')
    status = czt_direct(x, 0.0_c_double, 0.5_c_double, out(:0), detail)
    call require(status == status_ok, 'empty output')
    status = band_frequencies(0.0_c_double, 1.0_c_double, 1_c_int32_t, frequencies, detail)
    call require(status == status_ok, 'singleton band')
    status = frft_inverse(x, out(:1), scratch, detail)
    call require(status == status_length, 'inverse length')
    status = czt_scratch_len(huge(1_c_size_t), 2_c_size_t, count, detail)
    call require(status /= status_ok, 'size overflow')

    needed = status_message(status_length, text)
    call require(needed > 1_c_size_t, 'status text length')
    call require(status_message(status_length, empty_text) == needed, 'text size query')
    call require(status_message(status_length, short_text) == needed, 'short status text')
    call require(short_text(1) == c_null_char, 'text zero end')

    ! A successful call after each failure class proves that errors do not stop us.
    status = czt(x, 0.0_c_double, 0.5_c_double, out(:2), scratch, detail, sigma, variance)
    call require(status == status_ok, 'recover after errors')
    call require(all(abs(variance%re - 0.5_c_double) < 1e-5_c_double), 'page uncertainty real')
    call require(all(abs(variance%im - 0.5_c_double) < 1e-5_c_double), 'page uncertainty imaginary')
    call require(all(abs(variance%cov) < 1e-5_c_double), 'page uncertainty covariance')
  end subroutine

  subroutine test32()
    type(complex32) :: x(2), out(4), sigma(1), scratch(12)
    type(variance32) :: variance(2)
    type(error_detail) :: detail
    real(c_float) :: frequencies(1), nan
    character(c_char) :: text(64), short_text(1), empty_text(0)
    integer(c_size_t) :: needed, count
    integer(c_int32_t) :: status
    x = complex32(1.0_c_float, 0.0_c_float)
    out = complex32(-99.0_c_float, -99.0_c_float)
    sigma = complex32(0.5_c_float, 0.5_c_float)
    nan = ieee_value(0.0_c_float, ieee_quiet_nan)

    ! The complete page example also exercises output sections.
    status = czt(x, 0.0_c_float, 0.5_c_float, out(1:4:2), scratch, detail)
    call require(status == status_ok, 'page example')
    call require(abs(out(1)%re - 2.0_c_float) < 1e-5_c_float, 'page result at zero')
    call require(abs(out(3)%re) < 1e-5_c_float, 'page result at half')
    call require(abs(out(2)%re + 99.0_c_float) < epsilon(1.0_c_float), 'section gaps unchanged')

    status = czt(x, 0.0_c_float, 0.5_c_float, out(:2), scratch(:1), detail)
    call require(status == status_length, 'short scratch')
    status = czt(x, 0.0_c_float, 0.5_c_float, out(:2), scratch, detail, std_dev=sigma)
    call require(status == status_length, 'variance required with std_dev')
    call require(detail%name(1) == 's', 'argument named')
    status = czt(x, 0.0_c_float, 0.5_c_float, out(:2), scratch, detail, variance=variance)
    call require(status == status_length, 'std_dev required with variance')

    sigma = complex32(-1.0_c_float, 0.0_c_float)
    status = czt(x, 0.0_c_float, 0.5_c_float, out(:2), scratch, detail, sigma, variance)
    call require(status == status_invalid_input, 'negative uncertainty')
    call require(detail%name(1) == 's', 'C argument named')
    sigma = complex32(nan, 0.0_c_float)
    status = czt(x, 0.0_c_float, 0.5_c_float, out(:2), scratch, detail, sigma, variance)
    call require(status == status_invalid_input, 'nonfinite uncertainty')
    sigma = complex32(0.5_c_float, 0.5_c_float)
    status = czt(x, 0.0_c_float, 0.5_c_float, out(:2), scratch, detail, sigma, variance(:1))
    call require(status == status_length, 'variance length')
    status = czt(x, 0.0_c_float, 0.5_c_float, out(:2), scratch, detail, sigma(:0), variance)
    call require(status == status_length, 'empty uncertainty')

    x(1)%re = nan
    status = czt_direct(x, 0.0_c_float, 0.5_c_float, out(:2), detail)
    call require(status == status_invalid_input, 'nonfinite sample')
    x(1)%re = 1.0_c_float
    status = czt_direct(x, 2.0_c_float, 0.5_c_float, out(:2), detail)
    call require(status == status_invalid_input, 'invalid frequency')
    status = czt_direct(x, 0.0_c_float, 0.5_c_float, out(:0), detail)
    call require(status == status_ok, 'empty output')
    status = band_frequencies(0.0_c_float, 1.0_c_float, 1_c_int32_t, frequencies, detail)
    call require(status == status_ok, 'singleton band')
    status = frft_inverse(x, out(:1), scratch, detail)
    call require(status == status_length, 'inverse length')
    status = czt_scratch_len(huge(1_c_size_t), 2_c_size_t, count, detail)
    call require(status /= status_ok, 'size overflow')

    needed = status_message(status_length, text)
    call require(needed > 1_c_size_t, 'status text length')
    call require(status_message(status_length, empty_text) == needed, 'text size query')
    call require(status_message(status_length, short_text) == needed, 'short status text')
    call require(short_text(1) == c_null_char, 'text zero end')

    ! A successful call after each failure class proves that errors do not stop us.
    status = czt(x, 0.0_c_float, 0.5_c_float, out(:2), scratch, detail, sigma, variance)
    call require(status == status_ok, 'recover after errors')
    call require(all(abs(variance%re - 0.5_c_float) < 1e-5_c_float), 'page uncertainty real')
    call require(all(abs(variance%im - 0.5_c_float) < 1e-5_c_float), 'page uncertainty imaginary')
    call require(all(abs(variance%cov) < 1e-5_c_float), 'page uncertainty covariance')
  end subroutine

  subroutine require(ok, label)
    logical, intent(in) :: ok
    character(*), intent(in) :: label
    if (.not. ok) then
      print *, label
      stop 1
    end if
  end subroutine
end program
