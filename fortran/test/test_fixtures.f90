! Given the repository fixtures, replay their arrays in both precisions.
program test_fixtures
  use ricemath_czt
  implicit none
  character(65536) :: line
  character(32768) :: fields(5), args(6)
  type(complex64), allocatable :: x(:), out(:), scratch(:), expected(:)
  type(complex32), allocatable :: x32(:), out32(:), scratch32(:)
  real(c_double), allocatable :: numbers(:), frequencies(:), want(:), real_x(:)
  real(c_float), allocatable :: frequencies32(:), real_x32(:)
  real(c_double) :: start, step, low, high, rate, ar, ai, wr, wi, scale, bound
  type(error_detail) :: detail
  integer(c_int32_t) :: status, include_high
  integer :: unit, ios, m, n, i, rows, count, parts
  open(newunit=unit, file='../tests/fixtures/values.tsv', status='old', action='read')
  rows = 0
  do
    read(unit, '(A)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == '#' .or. line(1:8) == 'function' .or. len_trim(line) == 0) cycle
    call split(trim(line), achar(9), fields, count)
    call require(count == 5, 'fixture columns')
    call require(len_trim(fields(3)) == 0, 'unexpected error fixture')
    call split(trim(fields(2)), ';', args, parts)
    scale = 1.0_c_double
    if (len_trim(fields(5)) > 0) read(fields(5), *) scale
    if (trim(fields(1)) == 'band_frequencies') then
      read(args(1), *) low
      read(args(2), *) high
      read(args(3), *) m
      read(args(4), *) include_high
      call parse_numbers(trim(fields(4)), want)
      allocate(frequencies(m), frequencies32(m))
      status = band_frequencies(low, high, include_high, frequencies, detail)
      call require(status == status_ok, 'band status')
      call require(all(abs(frequencies - want) <= max(1.0_c_double, scale) * 8 * epsilon(low)), 'band f64')
      status = band_frequencies(real(low, c_float), real(high, c_float), include_high, frequencies32, detail)
      call require(status == status_ok, 'band f32 status')
      call require(all(abs(real(frequencies32, c_double) - want) <= &
        max(1.0_c_double, scale) * 8 * epsilon(1.0_c_float)), 'band f32')
      deallocate(frequencies, frequencies32, want)
    else
      select case (trim(fields(1)))
      case ('czt')
        read(args(1), *) start
        read(args(2), *) step
        read(args(3), *) m
        call parse_numbers(trim(args(4)), numbers)
      case ('czt_spiral')
        read(args(1), *) ar
        read(args(2), *) ai
        read(args(3), *) wr
        read(args(4), *) wi
        read(args(5), *) m
        call parse_numbers(trim(args(6)), numbers)
      case ('zoom_fft')
        read(args(1), *) low
        read(args(2), *) high
        read(args(3), *) rate
        read(args(4), *) m
        read(args(5), *) include_high
        call parse_numbers(trim(args(6)), numbers)
      case default
        call require(.false., 'unknown fixture function')
      end select
      n = size(numbers) / 2
      allocate(x(n), x32(n), out(m), out32(m), scratch(4096), scratch32(4096), expected(m))
      do i = 1, n
        x(i) = complex64(numbers(2*i-1), numbers(2*i))
        x32(i) = complex32(real(x(i)%re, c_float), real(x(i)%im, c_float))
      end do
      real_x = x%re
      real_x32 = x32%re
      deallocate(numbers)
      call parse_numbers(trim(fields(4)), numbers)
      do i = 1, m
        expected(i) = complex64(numbers(2*i-1), numbers(2*i))
      end do
      select case (trim(fields(1)))
      case ('czt')
        status = czt(x, start, step, out, scratch, detail)
      case ('czt_spiral')
        status = czt_spiral(x, complex64(ar, ai), complex64(wr, wi), out, scratch, detail)
      case ('zoom_fft')
        status = zoom_fft(real_x, low, high, rate, include_high, out, scratch, detail)
      end select
      call require(status == status_ok, 'transform f64 status')
      bound = max(1.0_c_double, scale) * 32 * (n+1) * (m+1) * epsilon(1.0_c_double)
      call require(all(abs(out%re - expected%re) <= bound), 'transform f64 real')
      call require(all(abs(out%im - expected%im) <= bound), 'transform f64 imaginary')
      if (trim(fields(1)) == 'czt') then
        status = czt_direct(x, start, step, out, detail)
        call require(status == status_ok, 'direct f64 status')
        call require(all(abs(out%re - expected%re) <= bound), 'direct f64 real')
        call require(all(abs(out%im - expected%im) <= bound), 'direct f64 imaginary')
      end if
      select case (trim(fields(1)))
      case ('czt')
        status = czt(x32, real(start, c_float), real(step, c_float), out32, scratch32, detail)
      case ('czt_spiral')
        status = czt_spiral(x32, complex32(real(ar, c_float), real(ai, c_float)), &
          complex32(real(wr, c_float), real(wi, c_float)), out32, scratch32, detail)
      case ('zoom_fft')
        status = zoom_fft(real_x32, real(low, c_float), real(high, c_float), real(rate, c_float), &
          include_high, out32, scratch32, detail)
      end select
      call require(status == status_ok, 'transform f32 status')
      bound = max(1.0_c_double, scale) * 32 * (n+1) * (m+1) * epsilon(1.0_c_float)
      call require(all(abs(real(out32%re, c_double) - expected%re) <= bound), 'transform f32 real')
      call require(all(abs(real(out32%im, c_double) - expected%im) <= bound), 'transform f32 imaginary')
      if (trim(fields(1)) == 'czt') then
        status = czt_direct(x32, real(start, c_float), real(step, c_float), out32, detail)
        call require(status == status_ok, 'direct f32 status')
        call require(all(abs(real(out32%re, c_double) - expected%re) <= bound), 'direct f32 real')
        call require(all(abs(real(out32%im, c_double) - expected%im) <= bound), 'direct f32 imaginary')
      end if
      deallocate(x, x32, out, out32, scratch, scratch32, expected, numbers, real_x, real_x32)
    end if
    rows = rows + 1
  end do
  close(unit)
  call require(rows > 90, 'fixture coverage')
  print '(A,I0,A)', 'Fortran: ', rows, ' fixture rows PASS in both precisions'
contains
  subroutine require(ok, label)
    logical, intent(in) :: ok
    character(*), intent(in) :: label
    if (.not. ok) then
      print *, trim(label), ' at fixture row ', rows + 1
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
