! C interface and array wrappers for capi/include/ricemath_czt.h.
module ricemath_czt
  use, intrinsic :: iso_c_binding
  implicit none
  private
  public :: c_double, c_float, c_size_t, c_int32_t, c_char, c_null_char
  ! C layout: re, im.
  type, bind(C), public :: complex64
    real(c_double) :: re
    real(c_double) :: im
  end type
  ! C layout: re, im, cov.
  type, bind(C), public :: variance64
    real(c_double) :: re
    real(c_double) :: im
    real(c_double) :: cov
  end type
  ! C layout: re, im.
  type, bind(C), public :: complex32
    real(c_float) :: re
    real(c_float) :: im
  end type
  ! C layout: re, im, cov.
  type, bind(C), public :: variance32
    real(c_float) :: re
    real(c_float) :: im
    real(c_float) :: cov
  end type
  ! C status, argument name, and reason. Text ends with c_null_char.
  type, bind(C), public :: error_detail
    integer(c_int32_t) :: kind
    character(c_char) :: name(32)
    character(c_char) :: reason(64)
  end type
  integer(c_int32_t), parameter, public :: status_ok = 0
  integer(c_int32_t), parameter, public :: status_invalid_input = 1
  integer(c_int32_t), parameter, public :: status_length = 2
  integer(c_int32_t), parameter, public :: status_overflow = 3
  integer(c_int32_t), parameter, public :: status_null_pointer = 4
  integer(c_int32_t), parameter, public :: status_internal = 5
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = czt_scratch_len( merge(2_c_size_t, 0_c_size_t, bad == 0), 4_c_size_t, count, detail)
  public :: czt_scratch_len
  interface czt_scratch_len
    module procedure czt_scratch_len_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! needed = status_message(status_length, text)
  public :: status_message
  interface status_message
    module procedure status_message_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = czt_direct( x(:n), 0.125_c_double, 0.0625_c_double, out, detail)
  public :: czt_direct
  interface czt_direct
    module procedure czt_direct_impl, czt_direct_f32_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = czt( x(:n), 0.125_c_double, 0.0625_c_double, out, scratch, detail)
  public :: czt
  interface czt
    module procedure czt_impl, czt_f32_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = czt_spiral( x(:n), complex64(merge(1.1_c_double, 0.0_c_double, bad == 0), 0.0_c_double),
  ! complex64(0.9_c_double, 0.1_c_double), out, scratch, detail)
  public :: czt_spiral
  interface czt_spiral
    module procedure czt_spiral_impl, czt_spiral_f32_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = band_frequencies( merge(0.5_c_double, -1.0_c_double, bad == 0), 1.5_c_double, 1_c_int32_t,
  ! values, detail)
  public :: band_frequencies
  interface band_frequencies
    module procedure band_frequencies_impl, band_frequencies_f32_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = zoom_fft( real_x(:n), merge(0.5_c_double, -1.0_c_double, bad == 0), 1.5_c_double, 4.0_c_double,
  ! 1_c_int32_t, out, scratch, detail)
  public :: zoom_fft
  interface zoom_fft
    module procedure zoom_fft_impl, zoom_fft_f32_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = frft( x(:n), 0.25_c_double, out, scratch, detail)
  public :: frft
  interface frft
    module procedure frft_impl, frft_f32_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = frft_inverse( x(:n), out, scratch, detail)
  public :: frft_inverse
  interface frft_inverse
    module procedure frft_inverse_impl, frft_inverse_f32_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = dtft_band( x(:n), 0.125_c_double, 0.0625_c_double, out, scratch, detail)
  public :: dtft_band
  interface dtft_band
    module procedure dtft_band_impl, dtft_band_f32_impl, dtft_band_real_impl, dtft_band_real_f32_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = dtft_band_real( real_x(:n), 0.125_c_double, 0.0625_c_double, out, scratch, detail)
  public :: dtft_band_real
  interface dtft_band_real
    module procedure dtft_band_real_impl, dtft_band_real_f32_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = czt_batch( x(:n), merge(2_c_size_t, 0_c_size_t, bad == 0), 0.125_c_double, 0.0625_c_double, out,
  ! scratch, detail)
  public :: czt_batch
  interface czt_batch
    module procedure czt_batch_impl, czt_batch_f32_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = czt_u( x(:n), sigma, 0.125_c_double, 0.0625_c_double, out, variance, scratch, detail)
  public :: czt_u
  interface czt_u
    module procedure czt_u_impl, czt_u_f32_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = frft_u( x(:n), sigma, 0.25_c_double, out, variance, scratch, detail)
  public :: frft_u
  interface frft_u
    module procedure frft_u_impl, frft_u_f32_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = dtft_band_u( x(:n), sigma, 0.125_c_double, 0.0625_c_double, out, variance, scratch, detail)
  public :: dtft_band_u
  interface dtft_band_u
    module procedure dtft_band_u_impl, dtft_band_u_f32_impl, dtft_band_real_u_impl, dtft_band_real_u_f32_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = dtft_band_real_u( real_x(:n), real_sigma, 0.125_c_double, 0.0625_c_double, out, variance,
  ! scratch, detail)
  public :: dtft_band_real_u
  interface dtft_band_real_u
    module procedure dtft_band_real_u_impl, dtft_band_real_u_f32_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = zoom_fft_u( real_x(:n), real_sigma, merge(0.5_c_double, -1.0_c_double, bad == 0), 1.5_c_double,
  ! 4.0_c_double, 1_c_int32_t, out, variance, scratch, detail)
  public :: zoom_fft_u
  interface zoom_fft_u
    module procedure zoom_fft_u_impl, zoom_fft_u_f32_impl
  end interface
  ! Example, tested in test/test_binding.f90 (or test/test_edges.f90):
  ! status = amplitude_phase_u( complex64(merge(10.0_c_double, 0.0_c_double, bad == 0), 0.0_c_double),
  ! variance64(0.01_c_double, 0.04_c_double, 0.0_c_double), values(1), values(2), detail)
  public :: amplitude_phase_u
  interface amplitude_phase_u
    module procedure amplitude_phase_u_impl, amplitude_phase_u_f32_impl
  end interface
  interface
    function c_czt_scratch_len( &
      n, &
      m, &
      out, &
      detail) bind(C, name="rm_czt_czt_scratch_len") result(status)
      import
      integer(c_size_t), value :: n
      integer(c_size_t), value :: m
      integer(c_size_t) :: out
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_status_message( &
      status, &
      buffer, &
      size) bind(C, name="rm_czt_status_message") result(needed)
      import
      integer(c_int32_t), value :: status
      character(c_char) :: buffer(*)
      integer(c_size_t), value :: size
      integer(c_size_t) :: needed
    end function
    function c_czt_direct( &
      x, &
      x_len, &
      start, &
      step, &
      out, &
      out_len, &
      detail) bind(C, name="rm_czt_czt_direct") result(status)
      import
      type(complex64) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: start
      real(c_double), value :: step
      type(complex64) :: out(*)
      integer(c_size_t), value :: out_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_czt( &
      x, &
      x_len, &
      start, &
      step, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_czt") result(status)
      import
      type(complex64) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: start
      real(c_double), value :: step
      type(complex64) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex64) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_czt_spiral( &
      x, &
      x_len, &
      a, &
      w, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_czt_spiral") result(status)
      import
      type(complex64) :: x(*)
      integer(c_size_t), value :: x_len
      type(complex64), value :: a
      type(complex64), value :: w
      type(complex64) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex64) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_band_frequencies( &
      low, &
      high, &
      include_high, &
      out, &
      out_len, &
      detail) bind(C, name="rm_czt_band_frequencies") result(status)
      import
      real(c_double), value :: low
      real(c_double), value :: high
      integer(c_int32_t), value :: include_high
      real(c_double) :: out(*)
      integer(c_size_t), value :: out_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_zoom_fft( &
      x, &
      x_len, &
      low, &
      high, &
      rate, &
      include_high, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_zoom_fft") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: low
      real(c_double), value :: high
      real(c_double), value :: rate
      integer(c_int32_t), value :: include_high
      type(complex64) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex64) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_czt_direct_f32( &
      x, &
      x_len, &
      start, &
      step, &
      out, &
      out_len, &
      detail) bind(C, name="rm_czt_czt_direct_f32") result(status)
      import
      type(complex32) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: start
      real(c_float), value :: step
      type(complex32) :: out(*)
      integer(c_size_t), value :: out_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_czt_f32( &
      x, &
      x_len, &
      start, &
      step, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_czt_f32") result(status)
      import
      type(complex32) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: start
      real(c_float), value :: step
      type(complex32) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex32) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_czt_spiral_f32( &
      x, &
      x_len, &
      a, &
      w, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_czt_spiral_f32") result(status)
      import
      type(complex32) :: x(*)
      integer(c_size_t), value :: x_len
      type(complex32), value :: a
      type(complex32), value :: w
      type(complex32) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex32) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_band_frequencies_f32( &
      low, &
      high, &
      include_high, &
      out, &
      out_len, &
      detail) bind(C, name="rm_czt_band_frequencies_f32") result(status)
      import
      real(c_float), value :: low
      real(c_float), value :: high
      integer(c_int32_t), value :: include_high
      real(c_float) :: out(*)
      integer(c_size_t), value :: out_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_zoom_fft_f32( &
      x, &
      x_len, &
      low, &
      high, &
      rate, &
      include_high, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_zoom_fft_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: low
      real(c_float), value :: high
      real(c_float), value :: rate
      integer(c_int32_t), value :: include_high
      type(complex32) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex32) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_frft( &
      x, &
      x_len, &
      alpha, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_frft") result(status)
      import
      type(complex64) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: alpha
      type(complex64) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex64) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_frft_f32( &
      x, &
      x_len, &
      alpha, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_frft_f32") result(status)
      import
      type(complex32) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: alpha
      type(complex32) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex32) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_frft_inverse( &
      x, &
      x_len, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_frft_inverse") result(status)
      import
      type(complex64) :: x(*)
      integer(c_size_t), value :: x_len
      type(complex64) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex64) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_frft_inverse_f32( &
      x, &
      x_len, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_frft_inverse_f32") result(status)
      import
      type(complex32) :: x(*)
      integer(c_size_t), value :: x_len
      type(complex32) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex32) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_dtft_band( &
      x, &
      x_len, &
      start, &
      step, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_dtft_band") result(status)
      import
      type(complex64) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: start
      real(c_double), value :: step
      type(complex64) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex64) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_dtft_band_f32( &
      x, &
      x_len, &
      start, &
      step, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_dtft_band_f32") result(status)
      import
      type(complex32) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: start
      real(c_float), value :: step
      type(complex32) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex32) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_dtft_band_real( &
      x, &
      x_len, &
      start, &
      step, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_dtft_band_real") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: start
      real(c_double), value :: step
      type(complex64) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex64) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_dtft_band_real_f32( &
      x, &
      x_len, &
      start, &
      step, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_dtft_band_real_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: start
      real(c_float), value :: step
      type(complex32) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex32) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_czt_batch( &
      x, &
      x_len, &
      n, &
      start, &
      step, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_czt_batch") result(status)
      import
      type(complex64) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), value :: n
      real(c_double), value :: start
      real(c_double), value :: step
      type(complex64) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex64) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_czt_batch_f32( &
      x, &
      x_len, &
      n, &
      start, &
      step, &
      out, &
      out_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_czt_batch_f32") result(status)
      import
      type(complex32) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), value :: n
      real(c_float), value :: start
      real(c_float), value :: step
      type(complex32) :: out(*)
      integer(c_size_t), value :: out_len
      type(complex32) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_czt_u( &
      x, &
      x_len, &
      std_dev, &
      std_dev_len, &
      start, &
      step, &
      out, &
      out_len, &
      variance, &
      variance_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_czt_u") result(status)
      import
      type(complex64) :: x(*)
      integer(c_size_t), value :: x_len
      type(complex64) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_double), value :: start
      real(c_double), value :: step
      type(complex64) :: out(*)
      integer(c_size_t), value :: out_len
      type(variance64) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(complex64) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_czt_u_f32( &
      x, &
      x_len, &
      std_dev, &
      std_dev_len, &
      start, &
      step, &
      out, &
      out_len, &
      variance, &
      variance_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_czt_u_f32") result(status)
      import
      type(complex32) :: x(*)
      integer(c_size_t), value :: x_len
      type(complex32) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_float), value :: start
      real(c_float), value :: step
      type(complex32) :: out(*)
      integer(c_size_t), value :: out_len
      type(variance32) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(complex32) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_frft_u( &
      x, &
      x_len, &
      std_dev, &
      std_dev_len, &
      alpha, &
      out, &
      out_len, &
      variance, &
      variance_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_frft_u") result(status)
      import
      type(complex64) :: x(*)
      integer(c_size_t), value :: x_len
      type(complex64) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_double), value :: alpha
      type(complex64) :: out(*)
      integer(c_size_t), value :: out_len
      type(variance64) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(complex64) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_frft_u_f32( &
      x, &
      x_len, &
      std_dev, &
      std_dev_len, &
      alpha, &
      out, &
      out_len, &
      variance, &
      variance_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_frft_u_f32") result(status)
      import
      type(complex32) :: x(*)
      integer(c_size_t), value :: x_len
      type(complex32) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_float), value :: alpha
      type(complex32) :: out(*)
      integer(c_size_t), value :: out_len
      type(variance32) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(complex32) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_dtft_band_u( &
      x, &
      x_len, &
      std_dev, &
      std_dev_len, &
      start, &
      step, &
      out, &
      out_len, &
      variance, &
      variance_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_dtft_band_u") result(status)
      import
      type(complex64) :: x(*)
      integer(c_size_t), value :: x_len
      type(complex64) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_double), value :: start
      real(c_double), value :: step
      type(complex64) :: out(*)
      integer(c_size_t), value :: out_len
      type(variance64) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(complex64) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_dtft_band_u_f32( &
      x, &
      x_len, &
      std_dev, &
      std_dev_len, &
      start, &
      step, &
      out, &
      out_len, &
      variance, &
      variance_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_dtft_band_u_f32") result(status)
      import
      type(complex32) :: x(*)
      integer(c_size_t), value :: x_len
      type(complex32) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_float), value :: start
      real(c_float), value :: step
      type(complex32) :: out(*)
      integer(c_size_t), value :: out_len
      type(variance32) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(complex32) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_dtft_band_real_u( &
      x, &
      x_len, &
      std_dev, &
      std_dev_len, &
      start, &
      step, &
      out, &
      out_len, &
      variance, &
      variance_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_dtft_band_real_u") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_double), value :: start
      real(c_double), value :: step
      type(complex64) :: out(*)
      integer(c_size_t), value :: out_len
      type(variance64) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(complex64) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_dtft_band_real_u_f32( &
      x, &
      x_len, &
      std_dev, &
      std_dev_len, &
      start, &
      step, &
      out, &
      out_len, &
      variance, &
      variance_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_dtft_band_real_u_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_float), value :: start
      real(c_float), value :: step
      type(complex32) :: out(*)
      integer(c_size_t), value :: out_len
      type(variance32) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(complex32) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_zoom_fft_u( &
      x, &
      x_len, &
      std_dev, &
      std_dev_len, &
      low, &
      high, &
      rate, &
      include_high, &
      out, &
      out_len, &
      variance, &
      variance_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_zoom_fft_u") result(status)
      import
      real(c_double) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_double), value :: low
      real(c_double), value :: high
      real(c_double), value :: rate
      integer(c_int32_t), value :: include_high
      type(complex64) :: out(*)
      integer(c_size_t), value :: out_len
      type(variance64) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(complex64) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_zoom_fft_u_f32( &
      x, &
      x_len, &
      std_dev, &
      std_dev_len, &
      low, &
      high, &
      rate, &
      include_high, &
      out, &
      out_len, &
      variance, &
      variance_len, &
      scratch, &
      scratch_len, &
      detail) bind(C, name="rm_czt_zoom_fft_u_f32") result(status)
      import
      real(c_float) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float) :: std_dev(*)
      integer(c_size_t), value :: std_dev_len
      real(c_float), value :: low
      real(c_float), value :: high
      real(c_float), value :: rate
      integer(c_int32_t), value :: include_high
      type(complex32) :: out(*)
      integer(c_size_t), value :: out_len
      type(variance32) :: variance(*)
      integer(c_size_t), value :: variance_len
      type(complex32) :: scratch(*)
      integer(c_size_t), value :: scratch_len
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_amplitude_phase_u( &
      value, &
      variance, &
      amplitude, &
      phase, &
      detail) bind(C, name="rm_czt_amplitude_phase_u") result(status)
      import
      type(complex64), value :: value
      type(variance64), value :: variance
      real(c_double) :: amplitude
      real(c_double) :: phase
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
    function c_amplitude_phase_u_f32( &
      value, &
      variance, &
      amplitude, &
      phase, &
      detail) bind(C, name="rm_czt_amplitude_phase_u_f32") result(status)
      import
      type(complex32), value :: value
      type(variance32), value :: variance
      real(c_float) :: amplitude
      real(c_float) :: phase
      type(error_detail) :: detail
      integer(c_int32_t) :: status
    end function
  end interface
contains

  ! Write the needed size of the scratch slice of `czt`. `n` and `m` are counts of items.
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function czt_scratch_len_impl( &
      n, &
      m, &
      out, &
      detail) result(status)
    integer(c_size_t), intent(in) :: n
    integer(c_size_t), intent(in) :: m
    integer(c_size_t), intent(inout) :: out
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_czt_scratch_len( &
      n, &
      m, &
      out, &
      detail)
  end function

  ! Write the text of a status into a buffer.
  ! Return its needed size with the zero end. An empty buffer is a size query.
  ! No error is raised. A short buffer gets text cut to fit with a zero end.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function status_message_impl( &
      status, &
      buffer) result(needed)
    integer(c_int32_t), intent(in) :: status
    character(c_char), intent(inout) :: buffer(:)
    integer(c_size_t) :: needed
    needed = c_status_message( &
      status, &
      buffer, &
      size(buffer, kind=c_size_t))
  end function

  ! The transform of `x` by the defining sum, for `f64` (`czt_direct`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function czt_direct_impl( &
      x, &
      start, &
      step, &
      out, &
      detail) result(status)
    type(complex64), intent(in) :: x(:)
    real(c_double), intent(in) :: start
    real(c_double), intent(in) :: step
    type(complex64), intent(inout) :: out(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_czt_direct( &
      x, &
      size(x, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      detail)
  end function

  ! The fast transform of `x`, for `f64` (`czt`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function czt_impl( &
      x, &
      start, &
      step, &
      out, &
      scratch, &
      detail, &
      std_dev, &
      variance) result(status)
    type(complex64), intent(in) :: x(:)
    real(c_double), intent(in) :: start
    real(c_double), intent(in) :: step
    type(complex64), intent(inout) :: out(:)
    type(complex64), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    type(complex64), intent(in), optional :: std_dev(:)
    type(variance64), intent(inout), optional :: variance(:)
    integer(c_int32_t) :: status
    if (present(std_dev) .neqv. present(variance)) then
      status = status_length
      detail%kind = status
      call set_text(detail%name, 'std_dev')
      call set_text(detail%reason, 'std_dev and variance must both be present')
      return
    end if
    if (present(std_dev) .and. present(variance)) then
      status = c_czt_u( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
      return
    end if
    status = c_czt( &
      x, &
      size(x, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The transform of `x` on a spiral, for `f64` (`czt_spiral`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function czt_spiral_impl( &
      x, &
      a, &
      w, &
      out, &
      scratch, &
      detail) result(status)
    type(complex64), intent(in) :: x(:)
    type(complex64), intent(in) :: a
    type(complex64), intent(in) :: w
    type(complex64), intent(inout) :: out(:)
    type(complex64), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_czt_spiral( &
      x, &
      size(x, kind=c_size_t), &
      a, &
      w, &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! Equally spaced frequencies of a band, for `f64` (`band_frequencies`). A nonzero `include_high` includes `high`.
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function band_frequencies_impl( &
      low, &
      high, &
      include_high, &
      out, &
      detail) result(status)
    real(c_double), intent(in) :: low
    real(c_double), intent(in) :: high
    integer(c_int32_t), intent(in) :: include_high
    real(c_double), intent(inout) :: out(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_band_frequencies( &
      low, &
      high, &
      include_high, &
      out, &
      size(out, kind=c_size_t), &
      detail)
  end function

  ! The transform of a real signal in a band, for `f64` (`zoom_fft`). A nonzero `include_high` includes `high`.
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function zoom_fft_impl( &
      x, &
      low, &
      high, &
      rate, &
      include_high, &
      out, &
      scratch, &
      detail, &
      std_dev, &
      variance) result(status)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(in) :: low
    real(c_double), intent(in) :: high
    real(c_double), intent(in) :: rate
    integer(c_int32_t), intent(in) :: include_high
    type(complex64), intent(inout) :: out(:)
    type(complex64), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: std_dev(:)
    type(variance64), intent(inout), optional :: variance(:)
    integer(c_int32_t) :: status
    if (present(std_dev) .neqv. present(variance)) then
      status = status_length
      detail%kind = status
      call set_text(detail%name, 'std_dev')
      call set_text(detail%reason, 'std_dev and variance must both be present')
      return
    end if
    if (present(std_dev) .and. present(variance)) then
      status = c_zoom_fft_u( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      low, &
      high, &
      rate, &
      include_high, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
      return
    end if
    status = c_zoom_fft( &
      x, &
      size(x, kind=c_size_t), &
      low, &
      high, &
      rate, &
      include_high, &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The transform of `x` by the defining sum, for `f32` (`czt_direct`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function czt_direct_f32_impl( &
      x, &
      start, &
      step, &
      out, &
      detail) result(status)
    type(complex32), intent(in) :: x(:)
    real(c_float), intent(in) :: start
    real(c_float), intent(in) :: step
    type(complex32), intent(inout) :: out(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_czt_direct_f32( &
      x, &
      size(x, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      detail)
  end function

  ! The fast transform of `x`, for `f32` (`czt`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function czt_f32_impl( &
      x, &
      start, &
      step, &
      out, &
      scratch, &
      detail, &
      std_dev, &
      variance) result(status)
    type(complex32), intent(in) :: x(:)
    real(c_float), intent(in) :: start
    real(c_float), intent(in) :: step
    type(complex32), intent(inout) :: out(:)
    type(complex32), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    type(complex32), intent(in), optional :: std_dev(:)
    type(variance32), intent(inout), optional :: variance(:)
    integer(c_int32_t) :: status
    if (present(std_dev) .neqv. present(variance)) then
      status = status_length
      detail%kind = status
      call set_text(detail%name, 'std_dev')
      call set_text(detail%reason, 'std_dev and variance must both be present')
      return
    end if
    if (present(std_dev) .and. present(variance)) then
      status = c_czt_u_f32( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
      return
    end if
    status = c_czt_f32( &
      x, &
      size(x, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The transform of `x` on a spiral, for `f32` (`czt_spiral`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function czt_spiral_f32_impl( &
      x, &
      a, &
      w, &
      out, &
      scratch, &
      detail) result(status)
    type(complex32), intent(in) :: x(:)
    type(complex32), intent(in) :: a
    type(complex32), intent(in) :: w
    type(complex32), intent(inout) :: out(:)
    type(complex32), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_czt_spiral_f32( &
      x, &
      size(x, kind=c_size_t), &
      a, &
      w, &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! Equally spaced frequencies of a band, for `f32` (`band_frequencies`). A nonzero `include_high` includes `high`.
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function band_frequencies_f32_impl( &
      low, &
      high, &
      include_high, &
      out, &
      detail) result(status)
    real(c_float), intent(in) :: low
    real(c_float), intent(in) :: high
    integer(c_int32_t), intent(in) :: include_high
    real(c_float), intent(inout) :: out(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_band_frequencies_f32( &
      low, &
      high, &
      include_high, &
      out, &
      size(out, kind=c_size_t), &
      detail)
  end function

  ! The transform of a real signal in a band, for `f32` (`zoom_fft`). A nonzero `include_high` includes `high`.
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function zoom_fft_f32_impl( &
      x, &
      low, &
      high, &
      rate, &
      include_high, &
      out, &
      scratch, &
      detail, &
      std_dev, &
      variance) result(status)
    real(c_float), intent(in) :: x(:)
    real(c_float), intent(in) :: low
    real(c_float), intent(in) :: high
    real(c_float), intent(in) :: rate
    integer(c_int32_t), intent(in) :: include_high
    type(complex32), intent(inout) :: out(:)
    type(complex32), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    real(c_float), intent(in), optional :: std_dev(:)
    type(variance32), intent(inout), optional :: variance(:)
    integer(c_int32_t) :: status
    if (present(std_dev) .neqv. present(variance)) then
      status = status_length
      detail%kind = status
      call set_text(detail%name, 'std_dev')
      call set_text(detail%reason, 'std_dev and variance must both be present')
      return
    end if
    if (present(std_dev) .and. present(variance)) then
      status = c_zoom_fft_u_f32( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      low, &
      high, &
      rate, &
      include_high, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
      return
    end if
    status = c_zoom_fft_f32( &
      x, &
      size(x, kind=c_size_t), &
      low, &
      high, &
      rate, &
      include_high, &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The fractional Fourier sum of `x` at `alpha`, for `f64` (`frft`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function frft_impl( &
      x, &
      alpha, &
      out, &
      scratch, &
      detail, &
      std_dev, &
      variance) result(status)
    type(complex64), intent(in) :: x(:)
    real(c_double), intent(in) :: alpha
    type(complex64), intent(inout) :: out(:)
    type(complex64), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    type(complex64), intent(in), optional :: std_dev(:)
    type(variance64), intent(inout), optional :: variance(:)
    integer(c_int32_t) :: status
    if (present(std_dev) .neqv. present(variance)) then
      status = status_length
      detail%kind = status
      call set_text(detail%name, 'std_dev')
      call set_text(detail%reason, 'std_dev and variance must both be present')
      return
    end if
    if (present(std_dev) .and. present(variance)) then
      status = c_frft_u( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      alpha, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
      return
    end if
    status = c_frft( &
      x, &
      size(x, kind=c_size_t), &
      alpha, &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The fractional Fourier sum of `x` at `alpha`, for `f32` (`frft`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function frft_f32_impl( &
      x, &
      alpha, &
      out, &
      scratch, &
      detail, &
      std_dev, &
      variance) result(status)
    type(complex32), intent(in) :: x(:)
    real(c_float), intent(in) :: alpha
    type(complex32), intent(inout) :: out(:)
    type(complex32), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    type(complex32), intent(in), optional :: std_dev(:)
    type(variance32), intent(inout), optional :: variance(:)
    integer(c_int32_t) :: status
    if (present(std_dev) .neqv. present(variance)) then
      status = status_length
      detail%kind = status
      call set_text(detail%name, 'std_dev')
      call set_text(detail%reason, 'std_dev and variance must both be present')
      return
    end if
    if (present(std_dev) .and. present(variance)) then
      status = c_frft_u_f32( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      alpha, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
      return
    end if
    status = c_frft_f32( &
      x, &
      size(x, kind=c_size_t), &
      alpha, &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The inverse of the fractional sum at `alpha = 1/n`, for `f64` (`frft_inverse`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function frft_inverse_impl( &
      x, &
      out, &
      scratch, &
      detail) result(status)
    type(complex64), intent(in) :: x(:)
    type(complex64), intent(inout) :: out(:)
    type(complex64), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_frft_inverse( &
      x, &
      size(x, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The inverse of the fractional sum at `alpha = 1/n`, for `f32` (`frft_inverse`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function frft_inverse_f32_impl( &
      x, &
      out, &
      scratch, &
      detail) result(status)
    type(complex32), intent(in) :: x(:)
    type(complex32), intent(inout) :: out(:)
    type(complex32), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_frft_inverse_f32( &
      x, &
      size(x, kind=c_size_t), &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The transform of complex samples in a band, in cycles per sample, for `f64` (`dtft_band`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function dtft_band_impl( &
      x, &
      start, &
      step, &
      out, &
      scratch, &
      detail, &
      std_dev, &
      variance) result(status)
    type(complex64), intent(in) :: x(:)
    real(c_double), intent(in) :: start
    real(c_double), intent(in) :: step
    type(complex64), intent(inout) :: out(:)
    type(complex64), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    type(complex64), intent(in), optional :: std_dev(:)
    type(variance64), intent(inout), optional :: variance(:)
    integer(c_int32_t) :: status
    if (present(std_dev) .neqv. present(variance)) then
      status = status_length
      detail%kind = status
      call set_text(detail%name, 'std_dev')
      call set_text(detail%reason, 'std_dev and variance must both be present')
      return
    end if
    if (present(std_dev) .and. present(variance)) then
      status = c_dtft_band_u( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
      return
    end if
    status = c_dtft_band( &
      x, &
      size(x, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The transform of complex samples in a band, in cycles per sample, for `f32` (`dtft_band`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function dtft_band_f32_impl( &
      x, &
      start, &
      step, &
      out, &
      scratch, &
      detail, &
      std_dev, &
      variance) result(status)
    type(complex32), intent(in) :: x(:)
    real(c_float), intent(in) :: start
    real(c_float), intent(in) :: step
    type(complex32), intent(inout) :: out(:)
    type(complex32), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    type(complex32), intent(in), optional :: std_dev(:)
    type(variance32), intent(inout), optional :: variance(:)
    integer(c_int32_t) :: status
    if (present(std_dev) .neqv. present(variance)) then
      status = status_length
      detail%kind = status
      call set_text(detail%name, 'std_dev')
      call set_text(detail%reason, 'std_dev and variance must both be present')
      return
    end if
    if (present(std_dev) .and. present(variance)) then
      status = c_dtft_band_u_f32( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
      return
    end if
    status = c_dtft_band_f32( &
      x, &
      size(x, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The transform of real samples in a band, in cycles per sample, for `f64` (`dtft_band_real`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function dtft_band_real_impl( &
      x, &
      start, &
      step, &
      out, &
      scratch, &
      detail, &
      std_dev, &
      variance) result(status)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(in) :: start
    real(c_double), intent(in) :: step
    type(complex64), intent(inout) :: out(:)
    type(complex64), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    real(c_double), intent(in), optional :: std_dev(:)
    type(variance64), intent(inout), optional :: variance(:)
    integer(c_int32_t) :: status
    if (present(std_dev) .neqv. present(variance)) then
      status = status_length
      detail%kind = status
      call set_text(detail%name, 'std_dev')
      call set_text(detail%reason, 'std_dev and variance must both be present')
      return
    end if
    if (present(std_dev) .and. present(variance)) then
      status = c_dtft_band_real_u( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
      return
    end if
    status = c_dtft_band_real( &
      x, &
      size(x, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The transform of real samples in a band, in cycles per sample, for `f32` (`dtft_band_real`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function dtft_band_real_f32_impl( &
      x, &
      start, &
      step, &
      out, &
      scratch, &
      detail, &
      std_dev, &
      variance) result(status)
    real(c_float), intent(in) :: x(:)
    real(c_float), intent(in) :: start
    real(c_float), intent(in) :: step
    type(complex32), intent(inout) :: out(:)
    type(complex32), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    real(c_float), intent(in), optional :: std_dev(:)
    type(variance32), intent(inout), optional :: variance(:)
    integer(c_int32_t) :: status
    if (present(std_dev) .neqv. present(variance)) then
      status = status_length
      detail%kind = status
      call set_text(detail%name, 'std_dev')
      call set_text(detail%reason, 'std_dev and variance must both be present')
      return
    end if
    if (present(std_dev) .and. present(variance)) then
      status = c_dtft_band_real_u_f32( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
      return
    end if
    status = c_dtft_band_real_f32( &
      x, &
      size(x, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The fast transform of rows of length `n` that share one chirp, for `f64` (`czt_batch`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function czt_batch_impl( &
      x, &
      n, &
      start, &
      step, &
      out, &
      scratch, &
      detail) result(status)
    type(complex64), intent(in) :: x(:)
    integer(c_size_t), intent(in) :: n
    real(c_double), intent(in) :: start
    real(c_double), intent(in) :: step
    type(complex64), intent(inout) :: out(:)
    type(complex64), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_czt_batch( &
      x, &
      size(x, kind=c_size_t), &
      n, &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The fast transform of rows of length `n` that share one chirp, for `f32` (`czt_batch`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function czt_batch_f32_impl( &
      x, &
      n, &
      start, &
      step, &
      out, &
      scratch, &
      detail) result(status)
    type(complex32), intent(in) :: x(:)
    integer(c_size_t), intent(in) :: n
    real(c_float), intent(in) :: start
    real(c_float), intent(in) :: step
    type(complex32), intent(inout) :: out(:)
    type(complex32), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_czt_batch_f32( &
      x, &
      size(x, kind=c_size_t), &
      n, &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The fast transform of `x` with the variance of each output, for `f64` (`czt_u`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function czt_u_impl( &
      x, &
      std_dev, &
      start, &
      step, &
      out, &
      variance, &
      scratch, &
      detail) result(status)
    type(complex64), intent(in) :: x(:)
    type(complex64), intent(in) :: std_dev(:)
    real(c_double), intent(in) :: start
    real(c_double), intent(in) :: step
    type(complex64), intent(inout) :: out(:)
    type(variance64), intent(inout) :: variance(:)
    type(complex64), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_czt_u( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The fast transform of `x` with the variance of each output, for `f32` (`czt_u`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function czt_u_f32_impl( &
      x, &
      std_dev, &
      start, &
      step, &
      out, &
      variance, &
      scratch, &
      detail) result(status)
    type(complex32), intent(in) :: x(:)
    type(complex32), intent(in) :: std_dev(:)
    real(c_float), intent(in) :: start
    real(c_float), intent(in) :: step
    type(complex32), intent(inout) :: out(:)
    type(variance32), intent(inout) :: variance(:)
    type(complex32), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_czt_u_f32( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The fractional Fourier sum of `x` with the variance of each output, for `f64` (`frft_u`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function frft_u_impl( &
      x, &
      std_dev, &
      alpha, &
      out, &
      variance, &
      scratch, &
      detail) result(status)
    type(complex64), intent(in) :: x(:)
    type(complex64), intent(in) :: std_dev(:)
    real(c_double), intent(in) :: alpha
    type(complex64), intent(inout) :: out(:)
    type(variance64), intent(inout) :: variance(:)
    type(complex64), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_frft_u( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      alpha, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The fractional Fourier sum of `x` with the variance of each output, for `f32` (`frft_u`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function frft_u_f32_impl( &
      x, &
      std_dev, &
      alpha, &
      out, &
      variance, &
      scratch, &
      detail) result(status)
    type(complex32), intent(in) :: x(:)
    type(complex32), intent(in) :: std_dev(:)
    real(c_float), intent(in) :: alpha
    type(complex32), intent(inout) :: out(:)
    type(variance32), intent(inout) :: variance(:)
    type(complex32), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_frft_u_f32( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      alpha, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The band transform of complex samples with the variance of each output, for `f64` (`dtft_band_u`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function dtft_band_u_impl( &
      x, &
      std_dev, &
      start, &
      step, &
      out, &
      variance, &
      scratch, &
      detail) result(status)
    type(complex64), intent(in) :: x(:)
    type(complex64), intent(in) :: std_dev(:)
    real(c_double), intent(in) :: start
    real(c_double), intent(in) :: step
    type(complex64), intent(inout) :: out(:)
    type(variance64), intent(inout) :: variance(:)
    type(complex64), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_dtft_band_u( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The band transform of complex samples with the variance of each output, for `f32` (`dtft_band_u`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function dtft_band_u_f32_impl( &
      x, &
      std_dev, &
      start, &
      step, &
      out, &
      variance, &
      scratch, &
      detail) result(status)
    type(complex32), intent(in) :: x(:)
    type(complex32), intent(in) :: std_dev(:)
    real(c_float), intent(in) :: start
    real(c_float), intent(in) :: step
    type(complex32), intent(inout) :: out(:)
    type(variance32), intent(inout) :: variance(:)
    type(complex32), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_dtft_band_u_f32( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The band transform of real samples with the variance of each output, for `f64` (`dtft_band_real_u`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function dtft_band_real_u_impl( &
      x, &
      std_dev, &
      start, &
      step, &
      out, &
      variance, &
      scratch, &
      detail) result(status)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(in) :: std_dev(:)
    real(c_double), intent(in) :: start
    real(c_double), intent(in) :: step
    type(complex64), intent(inout) :: out(:)
    type(variance64), intent(inout) :: variance(:)
    type(complex64), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_dtft_band_real_u( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The band transform of real samples with the variance of each output, for `f32` (`dtft_band_real_u`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function dtft_band_real_u_f32_impl( &
      x, &
      std_dev, &
      start, &
      step, &
      out, &
      variance, &
      scratch, &
      detail) result(status)
    real(c_float), intent(in) :: x(:)
    real(c_float), intent(in) :: std_dev(:)
    real(c_float), intent(in) :: start
    real(c_float), intent(in) :: step
    type(complex32), intent(inout) :: out(:)
    type(variance32), intent(inout) :: variance(:)
    type(complex32), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_dtft_band_real_u_f32( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      start, &
      step, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The transform of a real signal in a band with the variance of each output, for `f64` (`zoom_fft_u`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function zoom_fft_u_impl( &
      x, &
      std_dev, &
      low, &
      high, &
      rate, &
      include_high, &
      out, &
      variance, &
      scratch, &
      detail) result(status)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(in) :: std_dev(:)
    real(c_double), intent(in) :: low
    real(c_double), intent(in) :: high
    real(c_double), intent(in) :: rate
    integer(c_int32_t), intent(in) :: include_high
    type(complex64), intent(inout) :: out(:)
    type(variance64), intent(inout) :: variance(:)
    type(complex64), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_zoom_fft_u( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      low, &
      high, &
      rate, &
      include_high, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The transform of a real signal in a band with the variance of each output, for `f32` (`zoom_fft_u`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function zoom_fft_u_f32_impl( &
      x, &
      std_dev, &
      low, &
      high, &
      rate, &
      include_high, &
      out, &
      variance, &
      scratch, &
      detail) result(status)
    real(c_float), intent(in) :: x(:)
    real(c_float), intent(in) :: std_dev(:)
    real(c_float), intent(in) :: low
    real(c_float), intent(in) :: high
    real(c_float), intent(in) :: rate
    integer(c_int32_t), intent(in) :: include_high
    type(complex32), intent(inout) :: out(:)
    type(variance32), intent(inout) :: variance(:)
    type(complex32), intent(inout) :: scratch(:)
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_zoom_fft_u_f32( &
      x, &
      size(x, kind=c_size_t), &
      std_dev, &
      size(std_dev, kind=c_size_t), &
      low, &
      high, &
      rate, &
      include_high, &
      out, &
      size(out, kind=c_size_t), &
      variance, &
      size(variance, kind=c_size_t), &
      scratch, &
      size(scratch, kind=c_size_t), &
      detail)
  end function

  ! The amplitude and the phase of `value` from its variance, for `f64` (`amplitude_phase_u`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function amplitude_phase_u_impl( &
      value, &
      variance, &
      amplitude, &
      phase, &
      detail) result(status)
    type(complex64), intent(in) :: value
    type(variance64), intent(in) :: variance
    real(c_double), intent(inout) :: amplitude
    real(c_double), intent(inout) :: phase
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_amplitude_phase_u( &
      value, &
      variance, &
      amplitude, &
      phase, &
      detail)
  end function

  ! The amplitude and the phase of `value` from its variance, for `f32` (`amplitude_phase_u`).
  ! Errors return a status and fill detail; no call stops the process.
  ! See fortran/example/spectrum.f90 and test/test_binding.f90 for calls.
  function amplitude_phase_u_f32_impl( &
      value, &
      variance, &
      amplitude, &
      phase, &
      detail) result(status)
    type(complex32), intent(in) :: value
    type(variance32), intent(in) :: variance
    real(c_float), intent(inout) :: amplitude
    real(c_float), intent(inout) :: phase
    type(error_detail), intent(inout) :: detail
    integer(c_int32_t) :: status
    status = c_amplitude_phase_u_f32( &
      value, &
      variance, &
      amplitude, &
      phase, &
      detail)
  end function

  ! Copy text to the fixed C error field and add a zero end.
  subroutine set_text(buffer, text)
    character(c_char), intent(out) :: buffer(:)
    character(*), intent(in) :: text
    integer :: i
    buffer = c_null_char
    do i = 1, min(len(text), size(buffer) - 1)
      buffer(i) = text(i:i)
    end do
  end subroutine
end module
