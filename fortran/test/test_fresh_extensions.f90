! Given the independent mpmath rows of tests/sverif/generated/fresh_points.tsv, replay the
! variance and phase extensions in f64 and f32 through the Fortran module.
program test_fresh_extensions
  use ricemath_czt
  implicit none
  character(65536) :: line
  character(32768) :: fields(5), args(16)
  type(complex64), allocatable :: x(:), sd(:), out(:), scratch(:)
  type(variance64), allocatable :: variance(:)
  real(c_double), allocatable :: numbers(:), sigma(:), want(:), real_x(:), real_sd(:)
  real(c_float) :: amplitude32, phase32
  real(c_double) :: start, step, scale, bound, amplitude, phase
  type(error_detail) :: detail
  integer(c_int32_t) :: status
  integer :: unit, ios, m, n, i, rows, count, parts, phases
  open(newunit=unit, file='../tests/sverif/generated/fresh_points.tsv', status='old', action='read')
  rows = 0
  phases = 0
  do
    read(unit, '(A)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == '#' .or. line(1:8) == 'function' .or. len_trim(line) == 0) cycle
    call split(trim(line), achar(9), fields, count)
    call require(count == 5, 'fresh columns')
    if (trim(fields(1)) /= 'amplitude_phase_u' .and. fields(1)(len_trim(fields(1))-1:) /= '_u') cycle
    read(fields(5), *) scale
    call split(trim(fields(2)), ';', args, parts)
    call parse_numbers(trim(fields(3)), want)
    select case (trim(fields(1)))
    case ('amplitude_phase_u')
      call require(parts == 5, 'phase args')
      allocate(numbers(5))
      do i = 1, 5
        read(args(i), *) numbers(i)
      end do
      status = amplitude_phase_u(complex64(numbers(1), numbers(2)), &
        variance64(numbers(3), numbers(4), numbers(5)), amplitude, phase, detail)
      call require(status == status_ok, 'phase status')
      call require(abs(amplitude - want(1)) <= 64 * epsilon(1.0_c_double), 'amplitude')
      call require(abs(phase - want(2)) <= 64 * epsilon(1.0_c_double), 'phase')
      status = amplitude_phase_u(complex32(real(numbers(1), c_float), real(numbers(2), c_float)), &
        variance32(real(numbers(3), c_float), real(numbers(4), c_float), real(numbers(5), c_float)), &
        amplitude32, phase32, detail)
      call require(status == status_ok, 'f32 phase status')
      call require(abs(real(amplitude32, c_double) - want(1)) <= 64 * epsilon(1.0_c_float), 'f32 amplitude')
      call require(abs(real(phase32, c_double) - want(2)) <= 64 * epsilon(1.0_c_float), 'f32 phase')
      phases = phases + 1
      deallocate(numbers)
    case ('czt_u', 'frft_u', 'dtft_band_u', 'dtft_band_real_u', 'zoom_fft_u')
      read(args(1), *) start
      read(args(2), *) step
      read(args(3), *) m
      call parse_numbers(trim(args(4)), numbers)
      call parse_numbers(trim(args(5)), sigma)
      n = size(numbers) / 2
      allocate(x(n), sd(n), out(m), variance(m), scratch(4096), real_x(n), real_sd(n))
      do i = 1, n
        x(i) = complex64(numbers(2*i-1), numbers(2*i))
        sd(i) = complex64(sigma(2*i-1), sigma(2*i))
        real_x(i) = numbers(2*i-1)
        real_sd(i) = sigma(2*i-1)
      end do
      select case (trim(fields(1)))
      case ('czt_u')
        status = czt_u(x, sd, start, step, out, variance, scratch, detail)
      case ('frft_u')
        status = frft_u(x, sd, step, out, variance, scratch, detail)
      case ('dtft_band_u')
        status = dtft_band_u(x, sd, start, step, out, variance, scratch, detail)
      case ('dtft_band_real_u')
        status = dtft_band_real_u(real_x, real_sd, start, step, out, variance, scratch, detail)
      case ('zoom_fft_u')
        status = zoom_fft_u(real_x, real_sd, start, start + m * step, 1.0_c_double, 0_c_int32_t, &
          out, variance, scratch, detail)
      end select
      call require(status == status_ok, 'variance status')
      bound = max(1.0_c_double, scale) * 32 * (n+1) * (m+1) * epsilon(1.0_c_double)
      do i = 1, m
        call require(abs(out(i)%re - want(2*i-1)) <= bound, 'value real')
        call require(abs(out(i)%im - want(2*i)) <= bound, 'value imaginary')
        call require(abs(variance(i)%re - want(2*m+3*i-2)) <= bound, 'variance re')
        call require(abs(variance(i)%im - want(2*m+3*i-1)) <= bound, 'variance im')
        call require(abs(variance(i)%cov - want(2*m+3*i)) <= bound, 'variance cov')
      end do
      call replay32()
      rows = rows + 1
      deallocate(x, sd, out, variance, scratch, real_x, real_sd, numbers, sigma)
    end select
    deallocate(want)
  end do
  close(unit)
  call require(rows >= 100 .and. phases >= 20, 'fresh extension coverage')
  print '(A,I0,A,I0,A)', 'Fortran: ', rows, ' variance rows and ', phases, ' phase rows PASS against mpmath'
contains
  subroutine replay32()
    type(complex32) :: xf(n), sf(n), output(m), work(4096)
    type(variance32) :: vf(m)
    real(c_float) :: rx(n), rs(n), lo, inc, limit
    integer :: j
    do j = 1, n
      xf(j) = complex32(real(x(j)%re, c_float), real(x(j)%im, c_float))
      sf(j) = complex32(real(sd(j)%re, c_float), real(sd(j)%im, c_float))
    end do
    rx = real(real_x, c_float)
    rs = real(real_sd, c_float)
    lo = real(start, c_float)
    inc = real(step, c_float)
    select case (trim(fields(1)))
    case ('czt_u')
      status = czt_u(xf, sf, lo, inc, output, vf, work, detail)
    case ('frft_u')
      status = frft_u(xf, sf, inc, output, vf, work, detail)
    case ('dtft_band_u')
      status = dtft_band_u(xf, sf, lo, inc, output, vf, work, detail)
    case ('dtft_band_real_u')
      status = dtft_band_real_u(rx, rs, lo, inc, output, vf, work, detail)
    case ('zoom_fft_u')
      status = zoom_fft_u(rx, rs, lo, real(start + m * step, c_float), 1.0_c_float, 0_c_int32_t, &
        output, vf, work, detail)
    end select
    call require(status == status_ok, 'f32 variance status')
    limit = real(max(1.0_c_double, scale), c_float) * 32 * (n+1) * (m+1) * epsilon(1.0_c_float)
    do j = 1, m
      call require(abs(real(output(j)%re, c_double) - want(2*j-1)) <= limit, 'f32 value real')
      call require(abs(real(output(j)%im, c_double) - want(2*j)) <= limit, 'f32 value imaginary')
      call require(abs(real(vf(j)%re, c_double) - want(2*m+3*j-2)) <= limit, 'f32 variance re')
      call require(abs(real(vf(j)%im, c_double) - want(2*m+3*j-1)) <= limit, 'f32 variance im')
      call require(abs(real(vf(j)%cov, c_double) - want(2*m+3*j)) <= limit, 'f32 variance cov')
    end do
  end subroutine

  subroutine require(ok, label)
    logical, intent(in) :: ok
    character(*), intent(in) :: label
    if (.not. ok) then
      print *, trim(label), ' at fresh row ', rows + phases + 1
      stop 1
    end if
  end subroutine

  subroutine split(text, delimiter, fields, count)
    character(*), intent(in) :: text, delimiter
    character(*), intent(out) :: fields(:)
    integer, intent(out) :: count
    integer :: first, i
    fields = ''
    count = 1
    first = 1
    do i = 1, len_trim(text)
      if (text(i:i) == delimiter) then
        fields(count) = text(first:i-1)
        count = count + 1
        call require(count <= size(fields), 'split capacity')
        first = i + 1
      end if
    end do
    fields(count) = text(first:)
  end subroutine

  subroutine parse_numbers(text, values)
    character(*), intent(in) :: text
    real(c_double), allocatable, intent(out) :: values(:)
    integer :: count, i
    count = 1
    do i = 1, len_trim(text)
      if (text(i:i) == ',') count = count + 1
    end do
    allocate(values(count))
    read(text, *) values
  end subroutine
end program
