package Math::RiceMath::Czt;

use strict;
use warnings;
use Exporter 'import';
use Math::RiceMath::Czt::Error ();
use Math::RiceMath::Czt::FFI   ();

our $VERSION = '0.1.0';
our @EXPORT_OK;

my $FFI = 'Math::RiceMath::Czt::FFI';

# One line for each public function: name and argument tokens (kind:name).
# cx complex array, rx real array, f number, z count, b flag, cv complex
# value, vv variance value, m output count, mn output count of the input,
# co complex out, ro real out, vo variance out, sc scratch, so size out,
# am amplitude and phase out. The C name is the name with a prefix.
my @TABLE = (
    [ 'czt_direct',       'cx:x f:start f:step m:m co:out' ],
    [ 'czt_scratch_len',  'z:n z:m so:out' ],
    [ 'czt',              'cx:x f:start f:step m:m co:out sc:scratch' ],
    [ 'czt_batch',        'cx:x z:n f:start f:step m:m co:out sc:scratch' ],
    [ 'frft',             'cx:x f:alpha m:m co:out sc:scratch' ],
    [ 'frft_inverse',     'cx:x mn:m co:out sc:scratch' ],
    [ 'dtft_band',        'cx:x f:start f:step m:m co:out sc:scratch' ],
    [ 'czt_spiral',       'cx:x cv:a cv:w m:m co:out sc:scratch' ],
    [ 'band_frequencies', 'f:low f:high b:include_high m:m ro:out' ],
    [ 'zoom_fft',         'rx:x f:low f:high f:rate b:include_high m:m co:out sc:scratch' ],
    [ 'czt_u',            'cx:x cx:std_dev f:start f:step m:m co:out vo:variance sc:scratch' ],
    [ 'frft_u',           'cx:x cx:std_dev f:alpha m:m co:out vo:variance sc:scratch' ],
    [ 'dtft_band_u',      'cx:x cx:std_dev f:start f:step m:m co:out vo:variance sc:scratch' ],
    [ 'dtft_band_real',   'rx:x f:start f:step m:m co:out sc:scratch' ],
    [ 'dtft_band_real_u', 'rx:x rx:std_dev f:start f:step m:m co:out vo:variance sc:scratch' ],
    [   'zoom_fft_u',
        'rx:x rx:std_dev f:low f:high f:rate b:include_high m:m co:out vo:variance sc:scratch'
    ],
    [ 'amplitude_phase_u', 'cv:value vv:variance am:result' ],
);

sub _push {
    my ( $st, $type, $value ) = @_;
    push @{ $st->{types} }, $type;
    push @{ $st->{cargs} }, $value;
    return;
}

sub _size {
    my ( $st, $value ) = @_;
    return _push( $st, 'size_t', $value );
}

sub _pointer {
    my ( $st, $buffer ) = @_;
    push @{ $st->{keep} }, $buffer;
    return _push( $st, 'opaque', $FFI->can('pointer_of')->( \$st->{keep}[-1] ) );
}

sub _array {
    my ( $st, $name, $width ) = @_;
    my $data = shift @{ $st->{args} };
    my $flat = $width == 2 ? [ map { @{$_} } @{$data} ] : $data;
    _pointer( $st, pack "$st->{code}*", @{$flat} );
    $st->{len} //= scalar @{$data};
    return _size( $st, scalar @{$data} );
}

sub _value {
    my ( $st, $class, $width ) = @_;
    my $v     = shift @{ $st->{args} };
    my @names = ( 're', 'im', 'cov' )[ 0 .. $width - 1 ];
    my @items = ref $v eq 'HASH' ? @{$v}{@names} : @{$v};
    my %init;
    @init{@names} = @items;
    my $kind = $class . $st->{bits};
    return _push( $st, $FFI->can('record_type')->($kind),
        $FFI->can('new_record')->( $kind, %init ) );
}

sub _out {
    my ( $st, $width, $key ) = @_;
    my $count = $st->{m};
    my $buf   = "\0" x ( $count * $width * $st->{size} );
    push @{ $st->{outs} }, [ $key, \$buf, $width ];
    _push( $st, 'opaque', $FFI->can('pointer_of')->( \$buf ) );
    return _size( $st, $count );
}

sub _scratch_len {
    my ( $n, $m ) = @_;
    my $detail = $FFI->can('new_record')->('Detail');
    my $buf    = "\0" x 8;
    my $fn     = $FFI->can('bind_function')->(
        'czt_scratch_len', 'size_t', 'size_t', 'opaque',
        $FFI->can('record_type')->('Detail') . q{*}
    );
    $FFI->can('check')->( $fn->( $n, $m, $FFI->can('pointer_of')->( \$buf ), $detail ), $detail );
    return unpack 'J', $buf;
}

# The scratch is larger than the rules of the C library need.
sub _scratch {
    my ($st)  = @_;
    my $total = $st->{len} // 0;
    my $m     = $st->{m}   // 0;
    my $rows  = $st->{row} ? int( $total / $st->{row} ) || 1 : 1;
    my $n     = $st->{row}                              || $total;
    my $count = 2 * $total + $m + _scratch_len( $n, int( $m / $rows ) );
    _pointer( $st, "\0" x ( $count * 2 * $st->{size} ) );
    return _size( $st, $count );
}

my %HANDLER = (
    cx => sub { my ( $st, $name ) = @_; return _array( $st, $name, 2 ) },
    rx => sub { my ( $st, $name ) = @_; return _array( $st, $name, 1 ) },
    f  => sub { my ($st) = @_; return _push( $st, $st->{float}, 0 + shift @{ $st->{args} } ) },
    z  => sub {
        my ( $st, $name ) = @_;
        my $value = shift @{ $st->{args} };
        $st->{row} = $value if $name eq 'n';
        return _size( $st, $value );
    },
    b  => sub { my ($st) = @_; return _push( $st, 'sint32', ( shift @{ $st->{args} } ) ? 1 : 0 ) },
    cv => sub { return _value( shift, 'Complex',  2 ) },
    vv => sub { return _value( shift, 'Variance', 3 ) },
    m  => sub { my ($st) = @_; $st->{m} = shift @{ $st->{args} }; return },
    mn => sub { my ($st) = @_; $st->{m} = $st->{len};             return },
    co => sub { return _out( shift, 2, 'out' ) },
    ro => sub { return _out( shift, 1, 'out' ) },
    vo => sub { return _out( shift, 3, 'variance' ) },
    sc => sub { return _scratch(shift) },
    so => sub {
        my ($st) = @_;
        $st->{buffer} = "\0" x 8;
        return _push( $st, 'opaque', $FFI->can('pointer_of')->( \$st->{buffer} ) );
    },
    am => sub {
        my ($st) = @_;
        $st->{pair} = "\0" x ( 2 * $st->{size} );
        my $base = $FFI->can('pointer_of')->( \$st->{pair} );
        _push( $st, 'opaque', $base );
        return _push( $st, 'opaque', $base + $st->{size} );
    },
);

sub _unpack_out {
    my ( $st, $out ) = @_;
    my ( $key, $ref, $width ) = @{$out};
    my @num = unpack "$st->{code}*", ${$ref};
    return [@num] if $width == 1;
    my @items;
    while (@num) {
        my @row = splice @num, 0, $width;
        push @items, $width == 3 ? { re => $row[0], im => $row[1], cov => $row[2] } : \@row;
    }
    return \@items;
}

sub _result {
    my ($st) = @_;
    return unpack( 'J', $st->{buffer} ) if defined $st->{buffer};
    if ( defined $st->{pair} ) {
        my ( $amplitude, $phase ) = unpack "$st->{code}2", $st->{pair};
        return { amplitude => $amplitude, phase => $phase };
    }
    my %by_key = map { $_->[0] => _unpack_out( $st, $_ ) } @{ $st->{outs} };
    return $by_key{out} if keys %by_key == 1;
    return \%by_key;
}

sub _call {
    my ( $cname, $bits, $tokens, @args ) = @_;
    my %st = (
        args  => [@args],
        bits  => $bits,
        code  => $bits == 32 ? 'f'     : 'd',
        float => $bits == 32 ? 'float' : 'double',
        size  => $bits == 32 ? 4       : 8,
        types => [],
        cargs => [],
        keep  => [],
        outs  => [],
    );
    for my $token ( @{$tokens} ) {
        my ( $kind, $name ) = split /:/xms, $token;
        $HANDLER{$kind}->( \%st, $name );
    }
    my $detail = $FFI->can('new_record')->('Detail');
    my $fn     = $FFI->can('bind_function')
        ->( $cname, @{ $st{types} }, $FFI->can('record_type')->('Detail') . q{*} );
    $FFI->can('check')->( $fn->( @{ $st{cargs} }, $detail ), $detail );
    return _result( \%st );
}

sub _make {
    my ( $cname, $bits, $tokens ) = @_;
    return sub { return _call( $cname, $bits, $tokens, @_ ) };
}

for my $row (@TABLE) {
    my ( $name, $spec ) = @{$row};
    my @tokens = split /\s+/xms, $spec;
    for my $bits ( 64, 32 ) {
        my $full = $name . ( $bits == 32 ? '_f32' : q{} );
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- public subs are made from the table
        no strict 'refs';
        *{ __PACKAGE__ . "::$full" }
            = _make( $name eq q{czt_scratch_len} ? $name : $full, $bits, \@tokens );
        push @EXPORT_OK, $full;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Czt - Perl binding of the RiceMath CZT C library

=head1 SYNOPSIS

    use Math::RiceMath::Czt qw(czt_direct);
    my $out = czt_direct( [ [ 1, 0 ], [ 0, 1 ] ], 0, 0.25, 4 );

=head1 DESCRIPTION

This module binds the C library built by C<capi/> with FFI::Platypus.
A complex number is an array ref C<[re, im]>. A variance is a hash ref
with the keys C<re>, C<im> and C<cov>. Each function has an C<_f32> twin
that works on single precision numbers. The last argument C<m> of a
function is the count of output items; the scratch space is made inside.
A function with uncertainty returns a hash ref with the keys C<out> and C<variance>.

=head1 ERRORS

A call that the C library refuses throws a subclass of
L<Math::RiceMath::Czt::Error> (C<InvalidInput>, C<Length>, C<Overflow>,
C<NullPointer>, C<Internal>) with the C<field> and C<reason> of the C detail.
A missing library throws C<LibraryNotFound>.

=head1 FUNCTIONS

=head2 czt_direct

The transform of C<x> by the defining sum at C<start + k step>, for k below C<m>.

=head2 czt_direct_f32

The transform of C<x> by the defining sum at C<start + k step>, for k below C<m>. Single precision.

=head2 czt_scratch_len

The scratch size that C<czt> needs for C<n> inputs and C<m> outputs.

=head2 czt_scratch_len_f32

The scratch size that C<czt> needs for C<n> inputs and C<m> outputs. Single precision.

=head2 czt

The same values as C<czt_direct> by Bluestein's method.

=head2 czt_f32

The same values as C<czt_direct> by Bluestein's method. Single precision.

=head2 czt_batch

One C<czt> for each row of C<n> samples in C<x>.

=head2 czt_batch_f32

One C<czt> for each row of C<n> samples in C<x>. Single precision.

=head2 frft

The fractional Fourier sum at C<alpha>.

=head2 frft_f32

The fractional Fourier sum at C<alpha>. Single precision.

=head2 frft_inverse

The inverse of the sum at alpha 1/n.

=head2 frft_inverse_f32

The inverse of the sum at alpha 1/n. Single precision.

=head2 dtft_band

The spectrum of complex C<x> in a band, in cycles per sample.

=head2 dtft_band_f32

The spectrum of complex C<x> in a band, in cycles per sample. Single precision.

=head2 dtft_band_real

The spectrum of real C<x> in a band, in cycles per sample.

No replay test: the fixture file has no row for C<dtft_band_real>. The coverage test in F<t/30-coverage.t> proves that the function exists.

=head2 dtft_band_real_f32

The spectrum of real C<x> in a band, in cycles per sample. Single precision.

=head2 dtft_band_real_u

C<dtft_band_real> with the variance of each output.

No replay test: the fixture file has no row for C<dtft_band_real_u>. The coverage test in F<t/30-coverage.t> proves that the function exists.

=head2 dtft_band_real_u_f32

C<dtft_band_real> with the variance of each output. Single precision.

=head2 czt_spiral

The sum of C<x> on the spiral of the complex numbers C<a> and C<w>.

=head2 czt_spiral_f32

The sum of C<x> on the spiral of the complex numbers C<a> and C<w>. Single precision.

=head2 band_frequencies

C<m> equally spaced frequencies from C<low> to C<high>.

=head2 band_frequencies_f32

C<m> equally spaced frequencies from C<low> to C<high>. Single precision.

=head2 zoom_fft

The transform of a real signal in a band.

=head2 zoom_fft_f32

The transform of a real signal in a band. Single precision.

=head2 czt_u

C<czt> with the variance of each output.

=head2 czt_u_f32

C<czt> with the variance of each output. Single precision.

=head2 frft_u

C<frft> with the variance of each output.

=head2 frft_u_f32

C<frft> with the variance of each output. Single precision.

=head2 dtft_band_u

C<dtft_band> with the variance of each output.

=head2 dtft_band_u_f32

C<dtft_band> with the variance of each output. Single precision.

=head2 zoom_fft_u

C<zoom_fft> with the variance of each output.

=head2 zoom_fft_u_f32

C<zoom_fft> with the variance of each output. Single precision.

=head2 amplitude_phase_u

The uncertainty of the amplitude and of the phase of one value, as a hash ref.

=head2 amplitude_phase_u_f32

The uncertainty of the amplitude and of the phase of one value, as a hash ref. Single precision.

=cut
