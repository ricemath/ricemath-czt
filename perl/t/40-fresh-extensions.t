package main;

use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Czt qw();

# Given the independent mpmath rows of tests/sverif/generated/fresh_points.tsv,
# when Perl runs the variance and phase extensions, then the values, the
# variances and the phases match them.

my $root = $ENV{RICEMATH_ROOT} // q{.};
my $path = "$root/tests/sverif/generated/fresh_points.tsv";
open my $fh, '<', $path or die "cannot open $path: $!";
my $eps       = 2**-52;
my $variances = 0;
my $phases    = 0;

sub numbers {
    return map { 0 + $_ } split /,/xms, $_[0];
}

sub pairs {
    my @n = @_;
    return [ map { [ $n[ 2 * $_ ], $n[ 2 * $_ + 1 ] ] } 0 .. $#n / 2 ];
}

sub flatten {
    return map { ref $_ eq 'HASH' ? @{$_}{qw(re im cov)} : ref $_ ? @{$_} : $_ } @_;
}

while ( my $line = <$fh> ) {
    chomp $line;
    next if $line eq q{} || $line =~ /\A(?:\#|function)/xms;
    my ( $name, $args, $value, undef, $scale ) = split /\t/xms, $line, -1;
    next if $name !~ /_u\z/xms;
    my @want = numbers($value);
    my @a    = split /;/xms, $args;
    $scale = $scale > 1 ? $scale : 1;
    if ( $name eq 'amplitude_phase_u' ) {
        my $r = Math::RiceMath::Czt::amplitude_phase_u( [ $a[0], $a[1] ],
            { re => $a[2], im => $a[3], cov => $a[4] } );
        ok( abs( $r->{amplitude} - $want[0] ) <= 64 * $eps, 'amplitude against mpmath' );
        ok( abs( $r->{phase} - $want[1] ) <= 64 * $eps,     'phase against mpmath' );
        $phases++;
        next;
    }
    my ( $start, $step, $m ) = @a[ 0 .. 2 ];
    my @x  = numbers( $a[3] );
    my @sd = numbers( $a[4] );
    my $r;
    if ( $name eq 'czt_u' ) {
        $r = Math::RiceMath::Czt::czt_u( pairs(@x), pairs(@sd), $start, $step, $m );
    }
    elsif ( $name eq 'frft_u' ) {
        $r = Math::RiceMath::Czt::frft_u( pairs(@x), pairs(@sd), $step, $m );
    }
    elsif ( $name eq 'dtft_band_u' ) {
        $r = Math::RiceMath::Czt::dtft_band_u( pairs(@x), pairs(@sd), $start, $step, $m );
    }
    elsif ( $name eq 'dtft_band_real_u' ) {
        my @rx = map { $x[ 2 * $_ ] } 0 .. $#x / 2;
        my @rs = map { $sd[ 2 * $_ ] } 0 .. $#sd / 2;
        $r = Math::RiceMath::Czt::dtft_band_real_u( \@rx, \@rs, $start, $step, $m );
    }
    else {
        my @rx = map { $x[ 2 * $_ ] } 0 .. $#x / 2;
        my @rs = map { $sd[ 2 * $_ ] } 0 .. $#sd / 2;
        $r = Math::RiceMath::Czt::zoom_fft_u( \@rx, \@rs, $start, $start + $m * $step, 1, 0, $m );
    }
    my @got   = ( flatten( @{ $r->{out} } ), flatten( @{ $r->{variance} } ) );
    my $bound = $scale * 32 * ( @x / 2 + 1 ) * ( $m + 1 ) * $eps;
    my $worst = 0;
    for my $i ( 0 .. $#want ) {
        my $d = abs( ( $got[$i] // 1e99 ) - $want[$i] );
        $worst = $d if $d > $worst;
    }
    is( scalar @got, scalar @want, "$name length" );
    ok( $worst <= $bound, "$name against mpmath" ) or diag("worst $worst bound $bound");
    $variances++;
}
close $fh or die "cannot close $path: $!";
ok( $variances >= 100 && $phases >= 20, 'coverage of the mpmath extension rows' );

done_testing;
