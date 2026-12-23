package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::Czt qw();

# The expected values are an independent sum in Perl (tolerance) and, for the
# uncertainty functions, the exact bits of the function without uncertainty
# (the C library promises the same bits). Bits of the Rust core still have
# to be added from one run of the Rust functions.

my $PI = 4 * atan2 1, 1;

sub direct_sum {
    my ( $x, $start, $step, $m ) = @_;
    my @out;
    for my $k ( 0 .. $m - 1 ) {
        my ( $re, $im ) = ( 0, 0 );
        for my $n ( 0 .. $#{$x} ) {
            my $ph = -2 * $PI * $n * ( $start + $k * $step );
            $re += $x->[$n][0] * cos($ph) - $x->[$n][1] * sin($ph);
            $im += $x->[$n][0] * sin($ph) + $x->[$n][1] * cos($ph);
        }
        push @out, [ $re, $im ];
    }
    return \@out;
}

sub bits {
    my ( $list, $code ) = @_;
    return join q{ }, map { unpack 'H*', pack $code, $_ } map { ref $_ ? @{$_} : $_ } @{$list};
}

sub near {
    my ( $got, $want ) = @_;
    my $ok = @{$got} == @{$want};
    for my $i ( 0 .. $#{$want} ) {
        for my $j ( 0, 1 ) {
            $ok &&= abs( $got->[$i][$j] - $want->[$i][$j] ) < 1e-9;
        }
    }
    return $ok;
}

my @inputs
    = ( [ [ 1, 0 ], [ 2, -1 ], [ 0.5, 0.25 ], [ -1, 2 ] ], [ [ 0, 1 ], [ 1, 1 ], [ 3, 0 ] ], );

for my $x (@inputs) {
    my $want = direct_sum( $x, 0.1, 0.2, 4 );
    ok( near( Math::RiceMath::Czt::czt_direct( $x, 0.1, 0.2, 4 ), $want ), 'czt_direct sum' );
    ok( near( Math::RiceMath::Czt::czt( $x, 0.1, 0.2, 4 ),        $want ), 'czt sum' );
    ok( near( Math::RiceMath::Czt::dtft_band( $x, 0.1, 0.2, 4 ),  $want ), 'dtft_band sum' );
    ok( near( Math::RiceMath::Czt::frft( $x, 0.2, 4 ), direct_sum( $x, 0, 0.2, 4 ) ), 'frft sum' );
    is( Math::RiceMath::Czt::czt( $x, 0.1, 0.2, 4 ),
        Math::RiceMath::Czt::czt_u( $x, [ [ 0.1, 0.2 ] ], 0.1, 0.2, 4 )->{out},
        'czt_u same bits'
    );
    is( Math::RiceMath::Czt::frft( $x, 0.2, 4 ),
        Math::RiceMath::Czt::frft_u( $x, [ [ 0.1, 0.2 ] ], 0.2, 4 )->{out},
        'frft_u same bits'
    );
    is( Math::RiceMath::Czt::dtft_band( $x, 0.1, 0.2, 4 ),
        Math::RiceMath::Czt::dtft_band_u( $x, [ [ 0.1, 0.2 ] ], 0.1, 0.2, 4 )->{out},
        'dtft_band_u same bits'
    );
    my $f32 = Math::RiceMath::Czt::czt_direct_f32( $x, 0.1, 0.2, 4 );
    is( scalar @{$f32}, 4, 'czt_direct_f32 length' );
    is( bits( $f32,                                                  'f' ),
        bits( [ map { [ unpack 'f2', pack 'f2', @{$_} ] } @{$f32} ], 'f' ),
        'f32 values are single'
    );
}

is( Math::RiceMath::Czt::czt_scratch_len( 4, 5 ) > 0, 1, 'czt_scratch_len' );
is( scalar @{ Math::RiceMath::Czt::czt_batch( [ @{ $inputs[0] }, @{ $inputs[0] } ], 4, 0, 0.25, 8 )
    },
    8, 'czt_batch'
);
is( Math::RiceMath::Czt::frft_inverse( Math::RiceMath::Czt::frft( $inputs[0], 0.25, 4 ) ) ? 1 : 0,
    1, 'frft_inverse' );
is( scalar @{ Math::RiceMath::Czt::czt_spiral( $inputs[0], [ 0.5, 0.5 ], [ 0.9, 0.1 ], 3 ) },
    3, 'czt_spiral' );
is( Math::RiceMath::Czt::band_frequencies( 0, 0.5, 0, 5 ),
    [ map { $_ * 0.1 } 0 .. 4 ],
    'band_frequencies'
);
is( scalar @{ Math::RiceMath::Czt::zoom_fft( [ 1, 2, -0.5, 0.25 ], 0.1, 0.4, 1, 0, 4 ) },
    4, 'zoom_fft' );
is( scalar @{
        Math::RiceMath::Czt::zoom_fft_u( [ 1, 2, -0.5, 0.25 ], [0.1], 0.1, 0.4, 1, 0, 4 )
            ->{variance}
    },
    4,
    'zoom_fft_u'
);
my $ap
    = Math::RiceMath::Czt::amplitude_phase_u( [ 3, 4 ], { re => 0.01, im => 0.02, cov => 0.001 } );
is( [ sort keys %{$ap} ], [ 'amplitude', 'phase' ], 'amplitude_phase_u' );

# Error cases: the class and the fields of the C detail.
my $err = dies { Math::RiceMath::Czt::band_frequencies( 0.5, 0.1, 0, 4 ) };
isa_ok( $err, ['Math::RiceMath::Czt::Error'], 'band error' );
is( $err->status, $err->kind, 'status is kind' );
ok( length $err->field && length $err->reason, 'field and reason of the detail' );
$err = dies { Math::RiceMath::Czt::czt_batch( $inputs[0], 3, 0, 0.25, 4 ) };
isa_ok( $err, ['Math::RiceMath::Czt::Error'], 'batch error' );
like( "$err", qr/\S/xms, 'stringifies to the message' );

# Every exported name has POD.
open my $fh, '<', 'perl/lib/Math/RiceMath/Czt.pm' or croak "pod: $!";
my $text = do { local $/ = undef; <$fh> };
close $fh or croak "pod: $!";
for my $name (@Math::RiceMath::Czt::EXPORT_OK) {
    like( $text, qr/^=head2[ ]\Q$name\E$/xms, "POD of $name" );
}
is( scalar @Math::RiceMath::Czt::EXPORT_OK, 30, 'thirty exported names' );

done_testing;

1;
