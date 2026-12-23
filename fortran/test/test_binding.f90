! Given valid and rejected inputs, compare every export with a C caller.
program test_binding
  use ricemath_czt
  implicit none
  interface
    function oracle64(op, bad, out, variance, values, count, detail, text) bind(C) result(status)
      import
      integer(c_int32_t), value :: op, bad
      type(complex64) :: out(*)
      type(variance64) :: variance(*)
      real(c_double) :: values(*)
      integer(c_size_t) :: count
      type(error_detail) :: detail
      character(c_char) :: text(*)
      integer(c_int32_t) :: status
    end function
    function oracle32(op, bad, out, variance, values, count, detail, text) bind(C) result(status)
      import
      integer(c_int32_t), value :: op, bad
      type(complex32) :: out(*)
      type(variance32) :: variance(*)
      real(c_float) :: values(*)
      integer(c_size_t) :: count
      type(error_detail) :: detail
      character(c_char) :: text(*)
      integer(c_int32_t) :: status
    end function
  end interface
  call test64()
  call test32()
  print '(A)', 'Fortran: all C exports, optional uncertainty, and rejected inputs PASS'
contains
  subroutine test64()
    type(complex64) :: x(4), sigma(4), out(4), expected(4), scratch(256)
    type(variance64) :: variance(4), expected_variance(4)
    real(c_double) :: real_x(4), real_sigma(4), values(4), expected_values(4)
    type(error_detail) :: detail, expected_detail
    character(c_char) :: text(64), expected_text(64)
    integer(c_size_t) :: count, expected_count, n
    integer(c_int32_t) :: status, expected_status, op, bad
    x = [complex64(1.0_c_double, 0.0_c_double), complex64(2.0_c_double, -1.0_c_double), &
         complex64(3.0_c_double, 0.5_c_double), complex64(4.0_c_double, 2.0_c_double)]
    sigma = [complex64(0.1_c_double, 0.2_c_double), complex64(0.2_c_double, 0.3_c_double), &
             complex64(0.3_c_double, 0.4_c_double), complex64(0.4_c_double, 0.5_c_double)]
    real_x = [1, 2, 3, 4]
    real_sigma = [0.1_c_double, 0.2_c_double, 0.3_c_double, 0.4_c_double]
    do bad = 0, 1
      n = 4_c_size_t
      if (bad == 1) n = 0_c_size_t
      do op = 1, 18
        out = complex64(-99.0_c_double, -99.0_c_double)
        expected = out
        variance = variance64(-99.0_c_double, -99.0_c_double, -99.0_c_double)
        expected_variance = variance
        values = -99.0_c_double
        expected_values = values
        count = 99_c_size_t
        expected_count = count
        detail%kind = -99
        detail%name = c_null_char
        detail%reason = c_null_char
        expected_detail = detail
        text = c_null_char
        expected_text = text
        expected_status = oracle64(op, bad, expected, expected_variance, &
          expected_values, expected_count, expected_detail, expected_text)
        select case (op)
        case (1)
          ! czt_scratch_len
          status = czt_scratch_len( &
            merge(2_c_size_t, 0_c_size_t, bad == 0), &
            4_c_size_t, &
            count, &
            detail)
        case (2)
          ! status_message
          count = status_message( &
            status_length, &
            text)
          status = status_ok
        case (3)
          ! czt_direct
          status = czt_direct( &
            x(:n), &
            0.125_c_double, &
            0.0625_c_double, &
            out, &
            detail)
        case (4)
          ! czt
          status = czt( &
            x(:n), &
            0.125_c_double, &
            0.0625_c_double, &
            out, &
            scratch, &
            detail)
        case (5)
          ! czt_spiral
          status = czt_spiral( &
            x(:n), &
            complex64(merge(1.1_c_double, 0.0_c_double, bad == 0), 0.0_c_double), &
            complex64(0.9_c_double, 0.1_c_double), &
            out, &
            scratch, &
            detail)
        case (6)
          ! band_frequencies
          status = band_frequencies( &
            merge(0.5_c_double, -1.0_c_double, bad == 0), &
            1.5_c_double, &
            1_c_int32_t, &
            values, &
            detail)
        case (7)
          ! zoom_fft
          status = zoom_fft( &
            real_x(:n), &
            merge(0.5_c_double, -1.0_c_double, bad == 0), &
            1.5_c_double, &
            4.0_c_double, &
            1_c_int32_t, &
            out, &
            scratch, &
            detail)
        case (8)
          ! frft
          status = frft( &
            x(:n), &
            0.25_c_double, &
            out, &
            scratch, &
            detail)
        case (9)
          ! frft_inverse
          status = frft_inverse( &
            x(:n), &
            out, &
            scratch, &
            detail)
        case (10)
          ! dtft_band
          status = dtft_band( &
            x(:n), &
            0.125_c_double, &
            0.0625_c_double, &
            out, &
            scratch, &
            detail)
        case (11)
          ! dtft_band_real
          status = dtft_band_real( &
            real_x(:n), &
            0.125_c_double, &
            0.0625_c_double, &
            out, &
            scratch, &
            detail)
        case (12)
          ! czt_batch
          status = czt_batch( &
            x(:n), &
            merge(2_c_size_t, 0_c_size_t, bad == 0), &
            0.125_c_double, &
            0.0625_c_double, &
            out, &
            scratch, &
            detail)
        case (13)
          ! czt_u
          status = czt_u( &
            x(:n), &
            sigma, &
            0.125_c_double, &
            0.0625_c_double, &
            out, &
            variance, &
            scratch, &
            detail)
          call check(status == expected_status, op, bad)
          call check(all(abs(out%re - expected%re) < 1e-12_c_double), op, bad)
          call check(all(abs(variance%cov - expected_variance%cov) < 1e-12_c_double), op, bad)
          call check(all(abs(out%im - expected%im) < 1e-12_c_double), op, bad)
          call check(all(abs(variance%re - expected_variance%re) < 1e-12_c_double), op, bad)
          call check(all(abs(variance%im - expected_variance%im) < 1e-12_c_double), op, bad)
          out = complex64(-99.0_c_double, -99.0_c_double)
          variance = variance64(-99.0_c_double, -99.0_c_double, -99.0_c_double)
          status = czt( &
            x(:n), &
            0.125_c_double, &
            0.0625_c_double, &
            out, &
            scratch, &
            detail, &
            std_dev=sigma, &
            variance=variance)
        case (14)
          ! frft_u
          status = frft_u( &
            x(:n), &
            sigma, &
            0.25_c_double, &
            out, &
            variance, &
            scratch, &
            detail)
          call check(status == expected_status, op, bad)
          call check(all(abs(out%re - expected%re) < 1e-12_c_double), op, bad)
          call check(all(abs(variance%cov - expected_variance%cov) < 1e-12_c_double), op, bad)
          call check(all(abs(out%im - expected%im) < 1e-12_c_double), op, bad)
          call check(all(abs(variance%re - expected_variance%re) < 1e-12_c_double), op, bad)
          call check(all(abs(variance%im - expected_variance%im) < 1e-12_c_double), op, bad)
          out = complex64(-99.0_c_double, -99.0_c_double)
          variance = variance64(-99.0_c_double, -99.0_c_double, -99.0_c_double)
          status = frft( &
            x(:n), &
            0.25_c_double, &
            out, &
            scratch, &
            detail, &
            std_dev=sigma, &
            variance=variance)
        case (15)
          ! dtft_band_u
          status = dtft_band_u( &
            x(:n), &
            sigma, &
            0.125_c_double, &
            0.0625_c_double, &
            out, &
            variance, &
            scratch, &
            detail)
          call check(status == expected_status, op, bad)
          call check(all(abs(out%re - expected%re) < 1e-12_c_double), op, bad)
          call check(all(abs(variance%cov - expected_variance%cov) < 1e-12_c_double), op, bad)
          call check(all(abs(out%im - expected%im) < 1e-12_c_double), op, bad)
          call check(all(abs(variance%re - expected_variance%re) < 1e-12_c_double), op, bad)
          call check(all(abs(variance%im - expected_variance%im) < 1e-12_c_double), op, bad)
          out = complex64(-99.0_c_double, -99.0_c_double)
          variance = variance64(-99.0_c_double, -99.0_c_double, -99.0_c_double)
          status = dtft_band( &
            x(:n), &
            0.125_c_double, &
            0.0625_c_double, &
            out, &
            scratch, &
            detail, &
            std_dev=sigma, &
            variance=variance)
        case (16)
          ! dtft_band_real_u
          status = dtft_band_real_u( &
            real_x(:n), &
            real_sigma, &
            0.125_c_double, &
            0.0625_c_double, &
            out, &
            variance, &
            scratch, &
            detail)
          call check(status == expected_status, op, bad)
          call check(all(abs(out%re - expected%re) < 1e-12_c_double), op, bad)
          call check(all(abs(variance%cov - expected_variance%cov) < 1e-12_c_double), op, bad)
          call check(all(abs(out%im - expected%im) < 1e-12_c_double), op, bad)
          call check(all(abs(variance%re - expected_variance%re) < 1e-12_c_double), op, bad)
          call check(all(abs(variance%im - expected_variance%im) < 1e-12_c_double), op, bad)
          out = complex64(-99.0_c_double, -99.0_c_double)
          variance = variance64(-99.0_c_double, -99.0_c_double, -99.0_c_double)
          status = dtft_band_real( &
            real_x(:n), &
            0.125_c_double, &
            0.0625_c_double, &
            out, &
            scratch, &
            detail, &
            std_dev=real_sigma, &
            variance=variance)
        case (17)
          ! zoom_fft_u
          status = zoom_fft_u( &
            real_x(:n), &
            real_sigma, &
            merge(0.5_c_double, -1.0_c_double, bad == 0), &
            1.5_c_double, &
            4.0_c_double, &
            1_c_int32_t, &
            out, &
            variance, &
            scratch, &
            detail)
          call check(status == expected_status, op, bad)
          call check(all(abs(out%re - expected%re) < 1e-12_c_double), op, bad)
          call check(all(abs(variance%cov - expected_variance%cov) < 1e-12_c_double), op, bad)
          call check(all(abs(out%im - expected%im) < 1e-12_c_double), op, bad)
          call check(all(abs(variance%re - expected_variance%re) < 1e-12_c_double), op, bad)
          call check(all(abs(variance%im - expected_variance%im) < 1e-12_c_double), op, bad)
          out = complex64(-99.0_c_double, -99.0_c_double)
          variance = variance64(-99.0_c_double, -99.0_c_double, -99.0_c_double)
          status = zoom_fft( &
            real_x(:n), &
            merge(0.5_c_double, -1.0_c_double, bad == 0), &
            1.5_c_double, &
            4.0_c_double, &
            1_c_int32_t, &
            out, &
            scratch, &
            detail, &
            std_dev=real_sigma, &
            variance=variance)
        case (18)
          ! amplitude_phase_u
          status = amplitude_phase_u( &
            complex64(merge(10.0_c_double, 0.0_c_double, bad == 0), 0.0_c_double), &
            variance64(0.01_c_double, 0.04_c_double, 0.0_c_double), &
            values(1), &
            values(2), &
            detail)
        end select
        call check(status == expected_status, op, bad)
        call check(all(abs(out%re - expected%re) < 1e-12_c_double), op, bad)
        call check(all(abs(out%im - expected%im) < 1e-12_c_double), op, bad)
        call check(all(abs(variance%re - expected_variance%re) < 1e-12_c_double), op, bad)
        call check(all(abs(variance%im - expected_variance%im) < 1e-12_c_double), op, bad)
        call check(all(abs(variance%cov - expected_variance%cov) < 1e-12_c_double), op, bad)
        call check(all(abs(values - expected_values) < 1e-12_c_double), op, bad)
        call check(count == expected_count, op, bad)
        call check(detail%kind == expected_detail%kind, op, bad)
        call check(all(detail%name == expected_detail%name), op, bad)
        call check(all(detail%reason == expected_detail%reason), op, bad)
        call check(all(text == expected_text), op, bad)
      end do
    end do
  end subroutine
  subroutine test32()
    type(complex32) :: x(4), sigma(4), out(4), expected(4), scratch(256)
    type(variance32) :: variance(4), expected_variance(4)
    real(c_float) :: real_x(4), real_sigma(4), values(4), expected_values(4)
    type(error_detail) :: detail, expected_detail
    character(c_char) :: text(64), expected_text(64)
    integer(c_size_t) :: count, expected_count, n
    integer(c_int32_t) :: status, expected_status, op, bad
    x = [complex32(1.0_c_float, 0.0_c_float), complex32(2.0_c_float, -1.0_c_float), &
         complex32(3.0_c_float, 0.5_c_float), complex32(4.0_c_float, 2.0_c_float)]
    sigma = [complex32(0.1_c_float, 0.2_c_float), complex32(0.2_c_float, 0.3_c_float), &
             complex32(0.3_c_float, 0.4_c_float), complex32(0.4_c_float, 0.5_c_float)]
    real_x = [1, 2, 3, 4]
    real_sigma = [0.1_c_float, 0.2_c_float, 0.3_c_float, 0.4_c_float]
    do bad = 0, 1
      n = 4_c_size_t
      if (bad == 1) n = 0_c_size_t
      do op = 1, 16
        out = complex32(-99.0_c_float, -99.0_c_float)
        expected = out
        variance = variance32(-99.0_c_float, -99.0_c_float, -99.0_c_float)
        expected_variance = variance
        values = -99.0_c_float
        expected_values = values
        count = 99_c_size_t
        expected_count = count
        detail%kind = -99
        detail%name = c_null_char
        detail%reason = c_null_char
        expected_detail = detail
        text = c_null_char
        expected_text = text
        expected_status = oracle32(op, bad, expected, expected_variance, &
          expected_values, expected_count, expected_detail, expected_text)
        select case (op)
        case (1)
          ! czt_direct_f32
          status = czt_direct( &
            x(:n), &
            0.125_c_float, &
            0.0625_c_float, &
            out, &
            detail)
        case (2)
          ! czt_f32
          status = czt( &
            x(:n), &
            0.125_c_float, &
            0.0625_c_float, &
            out, &
            scratch, &
            detail)
        case (3)
          ! czt_spiral_f32
          status = czt_spiral( &
            x(:n), &
            complex32(merge(1.1_c_float, 0.0_c_float, bad == 0), 0.0_c_float), &
            complex32(0.9_c_float, 0.1_c_float), &
            out, &
            scratch, &
            detail)
        case (4)
          ! band_frequencies_f32
          status = band_frequencies( &
            merge(0.5_c_float, -1.0_c_float, bad == 0), &
            1.5_c_float, &
            1_c_int32_t, &
            values, &
            detail)
        case (5)
          ! zoom_fft_f32
          status = zoom_fft( &
            real_x(:n), &
            merge(0.5_c_float, -1.0_c_float, bad == 0), &
            1.5_c_float, &
            4.0_c_float, &
            1_c_int32_t, &
            out, &
            scratch, &
            detail)
        case (6)
          ! frft_f32
          status = frft( &
            x(:n), &
            0.25_c_float, &
            out, &
            scratch, &
            detail)
        case (7)
          ! frft_inverse_f32
          status = frft_inverse( &
            x(:n), &
            out, &
            scratch, &
            detail)
        case (8)
          ! dtft_band_f32
          status = dtft_band( &
            x(:n), &
            0.125_c_float, &
            0.0625_c_float, &
            out, &
            scratch, &
            detail)
        case (9)
          ! dtft_band_real_f32
          status = dtft_band_real( &
            real_x(:n), &
            0.125_c_float, &
            0.0625_c_float, &
            out, &
            scratch, &
            detail)
        case (10)
          ! czt_batch_f32
          status = czt_batch( &
            x(:n), &
            merge(2_c_size_t, 0_c_size_t, bad == 0), &
            0.125_c_float, &
            0.0625_c_float, &
            out, &
            scratch, &
            detail)
        case (11)
          ! czt_u_f32
          status = czt_u( &
            x(:n), &
            sigma, &
            0.125_c_float, &
            0.0625_c_float, &
            out, &
            variance, &
            scratch, &
            detail)
          call check(status == expected_status, op, bad)
          call check(all(abs(out%re - expected%re) < 1e-5_c_float), op, bad)
          call check(all(abs(variance%cov - expected_variance%cov) < 1e-5_c_float), op, bad)
          call check(all(abs(out%im - expected%im) < 1e-5_c_float), op, bad)
          call check(all(abs(variance%re - expected_variance%re) < 1e-5_c_float), op, bad)
          call check(all(abs(variance%im - expected_variance%im) < 1e-5_c_float), op, bad)
          out = complex32(-99.0_c_float, -99.0_c_float)
          variance = variance32(-99.0_c_float, -99.0_c_float, -99.0_c_float)
          status = czt( &
            x(:n), &
            0.125_c_float, &
            0.0625_c_float, &
            out, &
            scratch, &
            detail, &
            std_dev=sigma, &
            variance=variance)
        case (12)
          ! frft_u_f32
          status = frft_u( &
            x(:n), &
            sigma, &
            0.25_c_float, &
            out, &
            variance, &
            scratch, &
            detail)
          call check(status == expected_status, op, bad)
          call check(all(abs(out%re - expected%re) < 1e-5_c_float), op, bad)
          call check(all(abs(variance%cov - expected_variance%cov) < 1e-5_c_float), op, bad)
          call check(all(abs(out%im - expected%im) < 1e-5_c_float), op, bad)
          call check(all(abs(variance%re - expected_variance%re) < 1e-5_c_float), op, bad)
          call check(all(abs(variance%im - expected_variance%im) < 1e-5_c_float), op, bad)
          out = complex32(-99.0_c_float, -99.0_c_float)
          variance = variance32(-99.0_c_float, -99.0_c_float, -99.0_c_float)
          status = frft( &
            x(:n), &
            0.25_c_float, &
            out, &
            scratch, &
            detail, &
            std_dev=sigma, &
            variance=variance)
        case (13)
          ! dtft_band_u_f32
          status = dtft_band_u( &
            x(:n), &
            sigma, &
            0.125_c_float, &
            0.0625_c_float, &
            out, &
            variance, &
            scratch, &
            detail)
          call check(status == expected_status, op, bad)
          call check(all(abs(out%re - expected%re) < 1e-5_c_float), op, bad)
          call check(all(abs(variance%cov - expected_variance%cov) < 1e-5_c_float), op, bad)
          call check(all(abs(out%im - expected%im) < 1e-5_c_float), op, bad)
          call check(all(abs(variance%re - expected_variance%re) < 1e-5_c_float), op, bad)
          call check(all(abs(variance%im - expected_variance%im) < 1e-5_c_float), op, bad)
          out = complex32(-99.0_c_float, -99.0_c_float)
          variance = variance32(-99.0_c_float, -99.0_c_float, -99.0_c_float)
          status = dtft_band( &
            x(:n), &
            0.125_c_float, &
            0.0625_c_float, &
            out, &
            scratch, &
            detail, &
            std_dev=sigma, &
            variance=variance)
        case (14)
          ! dtft_band_real_u_f32
          status = dtft_band_real_u( &
            real_x(:n), &
            real_sigma, &
            0.125_c_float, &
            0.0625_c_float, &
            out, &
            variance, &
            scratch, &
            detail)
          call check(status == expected_status, op, bad)
          call check(all(abs(out%re - expected%re) < 1e-5_c_float), op, bad)
          call check(all(abs(variance%cov - expected_variance%cov) < 1e-5_c_float), op, bad)
          call check(all(abs(out%im - expected%im) < 1e-5_c_float), op, bad)
          call check(all(abs(variance%re - expected_variance%re) < 1e-5_c_float), op, bad)
          call check(all(abs(variance%im - expected_variance%im) < 1e-5_c_float), op, bad)
          out = complex32(-99.0_c_float, -99.0_c_float)
          variance = variance32(-99.0_c_float, -99.0_c_float, -99.0_c_float)
          status = dtft_band_real( &
            real_x(:n), &
            0.125_c_float, &
            0.0625_c_float, &
            out, &
            scratch, &
            detail, &
            std_dev=real_sigma, &
            variance=variance)
        case (15)
          ! zoom_fft_u_f32
          status = zoom_fft_u( &
            real_x(:n), &
            real_sigma, &
            merge(0.5_c_float, -1.0_c_float, bad == 0), &
            1.5_c_float, &
            4.0_c_float, &
            1_c_int32_t, &
            out, &
            variance, &
            scratch, &
            detail)
          call check(status == expected_status, op, bad)
          call check(all(abs(out%re - expected%re) < 1e-5_c_float), op, bad)
          call check(all(abs(variance%cov - expected_variance%cov) < 1e-5_c_float), op, bad)
          call check(all(abs(out%im - expected%im) < 1e-5_c_float), op, bad)
          call check(all(abs(variance%re - expected_variance%re) < 1e-5_c_float), op, bad)
          call check(all(abs(variance%im - expected_variance%im) < 1e-5_c_float), op, bad)
          out = complex32(-99.0_c_float, -99.0_c_float)
          variance = variance32(-99.0_c_float, -99.0_c_float, -99.0_c_float)
          status = zoom_fft( &
            real_x(:n), &
            merge(0.5_c_float, -1.0_c_float, bad == 0), &
            1.5_c_float, &
            4.0_c_float, &
            1_c_int32_t, &
            out, &
            scratch, &
            detail, &
            std_dev=real_sigma, &
            variance=variance)
        case (16)
          ! amplitude_phase_u_f32
          status = amplitude_phase_u( &
            complex32(merge(10.0_c_float, 0.0_c_float, bad == 0), 0.0_c_float), &
            variance32(0.01_c_float, 0.04_c_float, 0.0_c_float), &
            values(1), &
            values(2), &
            detail)
        end select
        call check(status == expected_status, op, bad)
        call check(all(abs(out%re - expected%re) < 1e-5_c_float), op, bad)
        call check(all(abs(out%im - expected%im) < 1e-5_c_float), op, bad)
        call check(all(abs(variance%re - expected_variance%re) < 1e-5_c_float), op, bad)
        call check(all(abs(variance%im - expected_variance%im) < 1e-5_c_float), op, bad)
        call check(all(abs(variance%cov - expected_variance%cov) < 1e-5_c_float), op, bad)
        call check(all(abs(values - expected_values) < 1e-5_c_float), op, bad)
        call check(count == expected_count, op, bad)
        call check(detail%kind == expected_detail%kind, op, bad)
        call check(all(detail%name == expected_detail%name), op, bad)
        call check(all(detail%reason == expected_detail%reason), op, bad)
        call check(all(text == expected_text), op, bad)
      end do
    end do
  end subroutine
  subroutine check(ok, op, bad)
    logical, intent(in) :: ok
    integer(c_int32_t), intent(in) :: op, bad
    if (.not. ok) then
      print *, 'C comparison failed: operation and bad-input flag', op, bad
      stop 1
    end if
  end subroutine
end program
