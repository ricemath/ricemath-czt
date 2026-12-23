package Replay;

use strict;
use warnings;
use Carp qw(croak);
use Exporter 'import';

our @EXPORT_OK = qw(read_results read_function_names bits_of decode_args call_row table);

# Argument kinds of a fixture row: f float, i integer, c complex number,
# sx slice of complex numbers, sr slice of real numbers.
# 'order' gives, for each argument of the public sub, the position of the
# fixture argument.
my %TABLE = (
    czt              => { sub => 'czt',        kinds => [qw(f f i sx)], order => [ 3, 0, 1, 2 ] },
    czt_spiral       => { sub => 'czt_spiral', kinds => [qw(c c i sx)], order => [ 3, 0, 1, 2 ] },
    band_frequencies =>
        { sub => 'band_frequencies', kinds => [qw(f f i i)], order => [ 0, 1, 3, 2 ] },
    zoom_fft => { sub => 'zoom_fft', kinds => [qw(f f f i i sr)], order => [ 5, 0, 1, 2, 4, 3 ] },
);

sub table { return \%TABLE }

# The 64 and 32 bit helpers.
sub bits_of {
    my ( $bits, $value ) = @_;
    return $bits == 32
        ? sprintf( '%08x',  unpack 'L<', pack 'f<', $value )
        : sprintf( '%016x', unpack 'Q<', pack 'd<', $value );
}

sub float_of {
    my ( $bits, $hex ) = @_;
    return $bits == 32
        ? unpack( 'f>', pack 'H8',  $hex )
        : unpack( 'd>', pack 'H16', $hex );
}

sub read_results {
    my ($path) = @_;
    open my $fh, q{<}, $path or croak "cannot read $path: $!";
    my @lines = <$fh>;
    close $fh or croak "cannot close $path: $!";
    my ( @rows, $end );
    for my $line (@lines) {
        chomp $line;
        next if $line eq q{};
        my @f = split /\t/xms, $line, -1;
        if ( $f[0] eq 'R' ) {
            croak "bad R line: $line" if @f != 8;
            push @rows,
                {
                type    => $f[1],
                number  => $f[2],
                name    => $f[3],
                args    => $f[4],
                results => $f[5],
                status  => $f[6],
                detail  => $f[7],
                };
        }
        elsif ( $line =~ /^END[ \t]+(\d+)$/xms ) {
            $end = $1;
        }
    }
    return ( \@rows, $end );
}

sub read_function_names {
    my ($path) = @_;
    open my $fh, '<', $path or croak "cannot read $path: $!";
    my %seen;
    while ( my $line = <$fh> ) {
        next if $line =~ /^\#/xms;
        my ($name) = split /\t/xms, $line;
        next if !defined $name || $name eq 'function' || $name eq q{};
        $seen{$name} = 1;
    }
    close $fh or croak "cannot close $path: $!";
    return [ sort keys %seen ];
}

sub _complex {
    my ( $bits, $tok ) = @_;
    my $re = float_of( $bits, shift @{$tok} );
    my $im = float_of( $bits, shift @{$tok} );
    return [ $re, $im ];
}

# Decode the argument list of an R line into Perl values, one for each kind.
sub decode_args {
    my ( $bits, $kinds, $text ) = @_;
    my @tok = $text eq q{-} ? () : split /,/xms, $text;
    my @out;
    for my $kind ( @{$kinds} ) {
        if ( $kind eq 'f' ) {
            push @out, float_of( $bits, shift @tok );
        }
        elsif ( $kind eq 'i' ) {
            my $t = shift @tok;
            my ($v) = $t =~ /^i(-?\d+)$/xms or croak "bad integer $t";
            push @out, $v + 0;
        }
        elsif ( $kind eq 'c' ) {
            push @out, _complex( $bits, \@tok );
        }
        else {
            my $t = shift @tok;
            my ($n) = $t =~ /^n(\d+)$/xms or croak "bad slice $t";
            if ( $kind eq 'sx' ) {
                push @out, [ map { _complex( $bits, \@tok ) } 1 .. $n ];
            }
            else {
                push @out, [ map { float_of( $bits, shift @tok ) } 1 .. $n ];
            }
        }
    }
    croak 'extra argument tokens' if @tok;
    return \@out;
}

# Flatten a result of a public sub into the list of its numbers.
sub flatten {
    my ($value) = @_;
    return map { ref $_ eq 'ARRAY' ? @{$_} : $_ } @{$value};
}

# Run one R line through the public sub. Returns [status, results, detail].
sub call_row {
    my ( $module, $row ) = @_;
    my ($function) = split /:/xms, $row->{name};
    my $entry      = $TABLE{$function} or return;
    my $bits       = $row->{type} eq 'f32' ? 32 : 64;
    my $name       = $entry->{sub} . ( $bits == 32 ? '_f32' : q{} );
    my $code       = $module->can($name) or croak "no public sub $name";
    my $args       = decode_args( $bits, $entry->{kinds}, $row->{args} );
    my @call       = map { $args->[$_] } @{ $entry->{order} };
    my $got        = eval { $code->(@call) };
    my $err        = $@;

    if ($err) {
        if ( ref $err && $err->isa('Math::RiceMath::Czt::Error') ) {
            my $field = $err->field;
            return [ $err->status, q{-}, ( defined $field && $field ne q{} ? $field : q{-} ) ];
        }
        croak $err;
    }
    my $text = join q{,}, map { bits_of( $bits, $_ ) } flatten($got);
    return [ 0, ( $text eq q{} ? q{-} : $text ), q{-} ];
}

=head1 NAME

Replay - helpers of the fixture replay test 10-replay.t

=head1 DESCRIPTION

Reads the fixture results file of the Rust core, decodes the bits of each
row and calls the public subs of Math::RiceMath::Czt.

=cut

1;
