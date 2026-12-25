package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::Czt qw();

# The expected values are an independent sum in Perl (tolerance) and, for the
# uncertainty functions, the exact bits of the function without uncertainty
# (the C library promises the same bits). The Rust core bits are in %RUST.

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

# Bits of the Rust core: little-endian bytes in hex, written from one run of
# the Rust functions on the same inputs (key: function, width, input index).
# An uncertainty function lists its values, then its variances (re, im, cov).
my %RUST = (
    'czt_direct:64:0' =>
        'a607efe8db881240c39acafa116600c0260e78df4fd708c090ecc2794928debf000000000000e03ffeffffffffffe7bf0c445c1e7d12f73ffe4d29a5cd5d0f40',
    'czt:64:0' =>
        'a607efe8db881240c39acafa116600c0250e78df4fd708c0bcecc2794928debff5ffffffffffdf3f060000000000e8bf0c445c1e7d12f73ffd4d29a5cd5d0f40',
    'czt_batch:64:0' =>
        '0000000000000440010000000000f43f00000000000004c00300000000000ac0070000000000e03ffdffffffffffe7bfffffffffffff0b4002000000000006400000000000000440010000000000f43f00000000000004c00300000000000ac0070000000000e03ffdffffffffffe7bfffffffffffff0b400200000000000640',
    'frft:64:0' =>
        '0100000000000440040000000000f43f0008a39efaf1a53f95d1dcac02a713c07ead8c301575d33feed2d4e6c915fc3f000f1f51f095fdbf3808d9d27a0df43f',
    'frft_inverse:64:0' =>
        '000000000000e43ffeffffffffffd33f010000000000ec3f000000000000e63ffeffffffffffbf3ffbffffffffffc7bf000000000000e4bfffffffffffffe9bf',
    'dtft_band:64:0' =>
        'a607efe8db881240c39acafa116600c0250e78df4fd708c0bcecc2794928debff5ffffffffffdf3f060000000000e8bf0c445c1e7d12f73ffd4d29a5cd5d0f40',
    'czt_spiral:64:0' =>
        '000000000000214000000000000018c08195438b6ce71d40816abc7493180ac0153b1a87fadd18406496766a2e37f8bf',
    'band_frequencies:64:0' =>
        '00000000000000009a9999999999b93f9a9999999999c93f333333333333d33f9a9999999999d93f',
    'zoom_fft:64:0' =>
        '767c9f6015170340759f19848202eebf11c939447b47ff3fa3ec19db116af5bf030000000000f83f010000000000fcbf4dc8017c2c40e43f7ff372d4e62d01c0',
    'czt_u:64:0' =>
        'a607efe8db881240c39acafa116600c0250e78df4fd708c0bcecc2794928debff5ffffffffffdf3f060000000000e8bf0c445c1e7d12f73ffd4d29a5cd5d0f40e208df4560c9ba3f542a54edd269b83f7fa318ac69378d3f68d89bce4d7eb63fce5a9764e5b4bc3fe8b24704880e82bf7d14ae47e17aa43f7c14ae47e17ac43f000000000000803c69d89bce4d7eb63fcd5a9764e5b4bc3ff4b24704880e823f',
    'frft_u:64:0' =>
        '0100000000000440040000000000f43f0008a39efaf1a53f95d1dcac02a713c07ead8c301575d33feed2d4e6c915fc3f000f1f51f095fdbf3808d9d27a0df43f7c14ae47e17aa43f7c14ae47e17ac43f0000000000004ebc68d89bce4d7eb63fce5a9764e5b4bc3feeb24704880e823fe208df4560c9ba3f542a54edd269b83f92a318ac69378dbfe208df4560c9ba3f542a54edd269b83f79a318ac69378d3f',
    'dtft_band_u:64:0' =>
        'a607efe8db881240c39acafa116600c0250e78df4fd708c0bcecc2794928debff5ffffffffffdf3f060000000000e8bf0c445c1e7d12f73ffd4d29a5cd5d0f40e208df4560c9ba3f542a54edd269b83f7fa318ac69378d3f68d89bce4d7eb63fce5a9764e5b4bc3fe8b24704880e82bf7d14ae47e17aa43f7c14ae47e17ac43f000000000000803c69d89bce4d7eb63fcd5a9764e5b4bc3ff4b24704880e823f',
    'zoom_fft_u:64:0' =>
        '767c9f6015170340759f19848202eebf11c939447b47ff3fa3ec19db116af5bf030000000000f83f010000000000fcbf4dc8017c2c40e43f7ff372d4e62d01c0c72afc61d8e5923f31fe5f2dea0f963fac17bb72467a73bf00d8df4fb6e0993fefa1f87e182a8e3fa2015af58a5b4bbf7c14ae47e17a943f7c14ae47e17a943faa5a7845527d393c00d8df4fb6e0993fefa1f87e182a8e3f7c015af58a5b4b3f',
    'amplitude_phase_u:64:0' => '531c81c86cddc03feac044c77306973f',
    'czt_direct:64:1'        =>
        '404bb55c40970240593255d16a1cfabfcdbe8d2d688ffcbfbfe241af710df83fffffffffffffff3f000000000000a03cea0969203b7f0dc050759dad940ebfbf',
    'czt:64:1' =>
        '3d4bb55c40970240583255d16a1cfabfccbe8d2d688ffcbfbbe241af710df83f0000000000000040000000000000b8bce90969203b7f0dc060759dad940ebfbf',
    'czt_batch:64:1' =>
        '0000000000001040020000000000004000000000000000c0000000000000b03c0000000000000040042e8a1913d3c23c00000000000010c0fdffffffffffff3f0000000000001040020000000000004000000000000000c0000000000000b03c0000000000000040042e8a1913d3c23c00000000000010c0fdffffffffffff3f',
    'frft:64:1' =>
        'feffffffffff0f40000000000000004025caf591f0abf2bfb93786c27f7cf6bfab43a53b1296e63f00ec6fe6a3a6034028e28a9a6710debf51e63bb45f9800c0',
    'frft_inverse:64:1' =>
        '565555555555f53f565555555555e53fe56e1df82892eebf91bb75e0a348dabf8a771a650331d8bf7288e59afccee73f',
    'dtft_band:64:1' =>
        '3d4bb55c40970240583255d16a1cfabfccbe8d2d688ffcbfbbe241af710df83f0000000000000040000000000000b8bce90969203b7f0dc060759dad940ebfbf',
    'czt_spiral:64:1' =>
        '000000000000004000000000000014c00ad7a3703d0a0740cecccccccccc0cc038b4c876be9f0a409de61da7e84802c0',
    'band_frequencies:64:1' =>
        '00000000000000009a9999999999b93f9a9999999999c93f333333333333d33f9a9999999999d93f',
    'zoom_fft:64:1' =>
        '40e92f37efc6d33fd1a709917c07f5bfe091468fae12f2bfe5bcf219cf43e7bffffffffffffff7bf020000000000f03ff01621cdbb5cccbf6f451bd583120440',
    'czt_u:64:1' =>
        '3d4bb55c40970240583255d16a1cfabfccbe8d2d688ffcbfbbe241af710df83f0000000000000040000000000000b8bce90969203b7f0dc060759dad940ebfbf48e17a14ae47b13f2085eb51b81eb53f382b30d8f8a2973f49e17a14ae47b13f1f85eb51b81eb53f3ee1a14fc351763fb81e85eb51b89e3fba1e85eb51b8be3f000000000000683c47e17a14ae47b13f2185eb51b81eb53f2ae1a14fc35176bf',
    'frft_u:64:1' =>
        'feffffffffff0f40000000000000004025caf591f0abf2bfb93786c27f7cf6bfab43a53b1296e63f00ec6fe6a3a6034028e28a9a6710debf51e63bb45f9800c0b81e85eb51b89e3fba1e85eb51b8be3f00000000000062bc48e17a14ae47b13f2085eb51b81eb53f30e1a14fc35176bf48e17a14ae47b13f2085eb51b81eb53f3b2b30d8f8a297bf49e17a14ae47b13f1f85eb51b81eb53f382b30d8f8a2973f',
    'dtft_band_u:64:1' =>
        '3d4bb55c40970240583255d16a1cfabfccbe8d2d688ffcbfbbe241af710df83f0000000000000040000000000000b8bce90969203b7f0dc060759dad940ebfbf48e17a14ae47b13f2085eb51b81eb53f382b30d8f8a2973f49e17a14ae47b13f1f85eb51b81eb53f3ee1a14fc351763fb81e85eb51b89e3fba1e85eb51b8be3f000000000000683c47e17a14ae47b13f2185eb51b81eb53f2ae1a14fc35176bf',
    'zoom_fft_u:64:1' =>
        '40e92f37efc6d33fd1a709917c07f5bfe091468fae12f2bfe5bcf219cf43e7bffffffffffffff7bf020000000000f03ff01621cdbb5cccbf6f451bd583120440ec51b81e85eb913f9c9999999999893ff48e9575f6837fbfec198bc2d8c68f3f88237f14cba98d3f0e35e3c09145473f7c14ae47e17a943f7c14ae47e17a843f00000000000042bcea198bc2d8c68f3f8a237f14cba98d3fd334e3c0914547bf',
    'amplitude_phase_u:64:1' => '531c81c86cddc03feac044c77306973f',
    'czt_direct:32:0'        => 'e0469440913003c07fba46c03442f1be0200003f020040bffd93b83f6cee7a40',
    'czt:32:0'               => 'e0469440923003c080ba46c04c42f1bef1ffff3e040040bfee93b83f6fee7a40',
    'czt_batch:32:0'         =>
        '00002040ffff9f3f000020c0feff4fc0fbffff3e030040bf01006040ffff2f4000002040ffff9f3f000020c0feff4fc0fbffff3e030040bf01006040ffff2f40',
    'frft:32:0'             => '02002040feff9f3f00902f3d16389dc0c0a89b3e52aee03f84afecbfdc6ba03f',
    'frft_inverse:32:0'     => '0000203f0000a03e0100603fffff2f3ffeffff3d010040be000020bffeff4fbf',
    'dtft_band:32:0'        => 'e0469440923003c080ba46c04c42f1bef1ffff3e040040bfee93b83f6fee7a40',
    'czt_spiral:32:0'       => '000008410000c0c0643bef409ac450c0d2efc6406db9c1bf',
    'band_frequencies:32:0' => '00000000cdcccc3dcdcc4c3e9a99993ecdcccc3e',
    'zoom_fft:32:0'         => 'aab81840121470bfd83bfa3f8e50abbf0300c03f0000e0bf5c01223f366f09c0',
    'czt_u:32:0'            =>
        'e0469440923003c080ba46c04c42f1bef1ffff3e040040bfee93b83f6fee7a40034bd63d994ec33d4abb693c70f2b33d2ca7e53d417410bc0ed7233d0ad7233e0000003270f2b33d2ca7e53d4374103c',
    'frft_u:32:0' =>
        '02002040feff9f3f00902f3d16389dc0c0a89b3e52aee03f84afecbfdc6ba03f0cd7233d0bd7233e0000403070f2b33d2ca7e53d4374103c034bd63d994ec33d52bb69bc034bd63d994ec33d43bb693c',
    'dtft_band_u:32:0' =>
        'e0469440923003c080ba46c04c42f1bef1ffff3e040040bfee93b83f6fee7a40034bd63d994ec33d4abb693c70f2b33d2ca7e53d417410bc0ed7233d0ad7233e0000003270f2b33d2ca7e53d4374103c',
    'zoom_fft_u:32:0' =>
        'aab81840121470bfd83bfa3f8e50abbf0300c03f0000e0bf5c01223f366f09c0c42e973c527fb03c34d29bbbb405cf3cc550713c64dc5aba0bd7a33c0bd7a33c91ea4b30b305cf3cc650713c30dc5a3a',
    'amplitude_phase_u:32:0' => '66eb063e9e33b83c',
    'czt_direct:32:1'        => '02ba144058e3d0bf407be4bf8f6bc03f00000040000000b4def96bc07073f8bd',
    'czt:32:1'               => '03ba144058e3d0bf3f7be4bf926bc03ffdffff3f000040b5dbf96bc05074f8bd',
    'czt_batch:32:1'         =>
        '00008040faffff3ffeffffbf000000350000004097deedb4feff7fc0ffffff3f00008040faffff3ffeffffbf000000350000004097deedb4feff7fc0ffffff3f',
    'frft:32:1'             => '0000804000000040875f95bffce3b3bf98b0343f1f351d405283f0befec204c0',
    'frft_inverse:32:1'     => 'abaaaa3facaa2a3f469174bf2845d2be2688c1bee3773e3f',
    'dtft_band:32:1'        => '03ba144058e3d0bf3f7be4bf926bc03ffdffff3f000040b5dbf96bc05074f8bd',
    'czt_spiral:32:1'       => '000000400000a0c0ec513840656666c0f4fd5440414712c0',
    'band_frequencies:32:1' => '00000000cdcccc3dcdcc4c3e9a99993ecdcccc3e',
    'zoom_fft:32:1'         => '7e379e3ee43ba8bf759590bf781e3abf0100c0bffeff7f3fe0e562be1e942040',
    'czt_u:32:1'            =>
        '03ba144058e3d0bf3f7be4bf926bc03ffdffff3f000040b5dbf96bc05074f8bd713d8a3dc3f5a83dc617bd3c713d8a3dc3f5a83d178eb23b92c2f53c90c2f53d00008031713d8a3dc3f5a83d1c8eb2bb',
    'frft_u:32:1' =>
        '0000804000000040875f95bffce3b3bf98b0343f1f351d405283f0befec204c090c2f53c90c2f53d000000b0713d8a3dc3f5a83d188eb2bb713d8a3dc3f5a83dc717bdbc723d8a3dc2f5a83dc617bd3c',
    'dtft_band_u:32:1' =>
        '03ba144058e3d0bf3f7be4bf926bc03ffdffff3f000040b5dbf96bc05074f8bd713d8a3dc3f5a83dc617bd3c713d8a3dc3f5a83d178eb23b92c2f53c90c2f53d00008031713d8a3dc3f5a83d1c8eb2bb',
    'zoom_fft_u:32:1' =>
        '7e379e3ee43ba8bf759590bf781e3abf0100c0bffeff7f3fe0e562be1e9420402a5c8f3ccdcc4c3cb51ffcbbc7367e3c594e6d3c902c3a3a0bd7a33c0ad7233c000000b0c6367e3c5a4e6d3c852c3aba',
    'amplitude_phase_u:32:1' => '66eb063e9e33b83c',
);

my @cin = ( [ [ 1, 0 ], [ 2, -1 ], [ 0.5, 0.25 ], [ -1, 2 ] ], [ [ 0, 1 ], [ 1, 1 ], [ 3, 0 ] ], );
my @rin = ( [ 1, 2, -0.5, 0.25 ], [ 0.5, -1, 2 ] );

sub hexbits {
    my ( $got, $code ) = @_;
    my @flat = map { ref $_ eq 'HASH' ? @{$_}{qw(re im cov)} : ref $_ ? @{$_} : $_ } @{$got};
    return join q{}, map { unpack 'H*', pack $code, $_ } @flat;
}

sub rust_cases {
    my ( $i, $sfx ) = @_;
    my ( $x, $xr )  = ( $cin[$i], $rin[$i] );
    my @sd   = ( [ 0.1, 0.2 ] );
    my @xb   = ( @{$x}, @{$x} );
    my $pkg  = 'Math::RiceMath::Czt';
    my %call = (
        czt_direct => sub { return $pkg->can("czt_direct$sfx")->( $x, 0.1, 0.2, 4 ) },
        czt        => sub { return $pkg->can("czt$sfx")->( $x, 0.1, 0.2, 4 ) },
        czt_batch  => sub { return $pkg->can("czt_batch$sfx")->( \@xb, scalar @{$x}, 0, 0.25, 8 ) },
        frft       => sub { return $pkg->can("frft$sfx")->( $x, 0.2, 4 ) },
        frft_inverse => sub { return $pkg->can("frft_inverse$sfx")->($x) },
        dtft_band    => sub { return $pkg->can("dtft_band$sfx")->( $x, 0.1, 0.2, 4 ) },
        czt_spiral   =>
            sub { return $pkg->can("czt_spiral$sfx")->( $x, [ 0.5, 0.5 ], [ 0.9, 0.1 ], 3 ) },
        band_frequencies => sub { return $pkg->can("band_frequencies$sfx")->( 0, 0.5, 0, 5 ) },
        zoom_fft         => sub { return $pkg->can("zoom_fft$sfx")->( $xr, 0.1, 0.4, 1, 0, 4 ) },
        czt_u            => sub {
            my $r = $pkg->can("czt_u$sfx")->( $x, \@sd, 0.1, 0.2, 4 );
            return [ @{ $r->{out} }, @{ $r->{variance} } ];
        },
        frft_u => sub {
            my $r = $pkg->can("frft_u$sfx")->( $x, \@sd, 0.2, 4 );
            return [ @{ $r->{out} }, @{ $r->{variance} } ];
        },
        dtft_band_u => sub {
            my $r = $pkg->can("dtft_band_u$sfx")->( $x, \@sd, 0.1, 0.2, 4 );
            return [ @{ $r->{out} }, @{ $r->{variance} } ];
        },
        zoom_fft_u => sub {
            my $r = $pkg->can("zoom_fft_u$sfx")->( $xr, [0.1], 0.1, 0.4, 1, 0, 4 );
            return [ @{ $r->{out} }, @{ $r->{variance} } ];
        },
        amplitude_phase_u => sub {
            my $r = $pkg->can("amplitude_phase_u$sfx")
                ->( [ 3, 4 ], { re => 0.01, im => 0.02, cov => 0.001 } );
            return [ @{$r}{qw(amplitude phase)} ];
        },
    );
    return %call;
}

for my $i ( 0, 1 ) {
    for my $width ( 64, 32 ) {
        my %call = rust_cases( $i, $width == 32 ? '_f32' : q{} );
        for my $name ( sort keys %call ) {
            is( hexbits( $call{$name}->(), $width == 32 ? 'f' : 'd' ),
                $RUST{"$name:$width:$i"},
                "$name width $width input $i has the bits of the Rust core"
            );
        }
    }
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

# dtft_band_real: real samples; the sum is the same as complex samples with zero imaginary part.
my $xr = [ 1, 2, 0.5, -1 ];
ok( near( Math::RiceMath::Czt::dtft_band_real( $xr, 0.1, 0.2, 4 ),
        direct_sum( [ map { [ $_, 0 ] } @{$xr} ], 0.1, 0.2, 4 ) ),
    'dtft_band_real sum'
);
is( Math::RiceMath::Czt::dtft_band_real( $xr, 0.1, 0.2, 4 ),
    Math::RiceMath::Czt::dtft_band_real_u( $xr, [ 0.1, 0.1, 0.1, 0.1 ], 0.1, 0.2, 4 )->{out},
    'dtft_band_real_u same bits'
);
ok( !eval { Math::RiceMath::Czt::dtft_band_real( $xr, 0.1, 2.0, 4 ); 1 },
    'dtft_band_real with step 2 is an error'
);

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
