package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::Czt qw();

# Given mpmath rows at 50 digits, both precisions compare values, variances
# and phase with independent mathematics. Boundary checks stay in 02-part2.t.
sub read_rows {
    my ($path) = @_;
    open my $fh, '<', $path or croak "cannot open $path: $!";
    my @rows = <$fh>;
    close $fh or croak "cannot close $path: $!";
    return @rows;
}

sub numbers {
    my ($text) = @_;
    return map { 0 + $_ } split /,/xms, $text;
}

sub pairs {
    my @n = @_;
    return [ map { [ $n[ 2 * $_ ], $n[ 2 * $_ + 1 ] ] } 0 .. $#n / 2 ];
}

sub flatten {
    my @items = @_;
    return map { ref $_ eq 'HASH' ? @{$_}{qw(re im cov)} : ref $_ ? @{$_} : $_ } @items;
}

sub transform {
    my ( $name, $suffix, $a ) = @_;
    my ( $start, $step, $m )  = @{$a}[ 0 .. 2 ];
    my @x    = numbers( $a->[3] );
    my @sd   = numbers( $a->[4] );
    my @rx   = map { $x[ 2 * $_ ] } 0 .. $#x / 2;
    my @rs   = map { $sd[ 2 * $_ ] } 0 .. $#sd / 2;
    my %args = (
        czt_u            => [ pairs(@x), pairs(@sd), $start, $step, $m ],
        frft_u           => [ pairs(@x), pairs(@sd), $step,  $m ],
        dtft_band_u      => [ pairs(@x), pairs(@sd), $start, $step, $m ],
        dtft_band_real_u => [ \@rx,      \@rs,       $start, $step, $m ],
        zoom_fft_u       => [ \@rx,      \@rs,       $start, $start + $m * $step, 1, 0, $m ],
    );
    my $call = Math::RiceMath::Czt->can( $name . $suffix );
    croak "unknown function $name$suffix" if !exists $args{$name} || !$call;
    my $r = $call->( @{ $args{$name} } );
    return ( scalar(@x) / 2, flatten( @{ $r->{out} } ), flatten( @{ $r->{variance} } ) );
}

my $root = $ENV{RICEMATH_ROOT} // q{.};
my @rows = read_rows("$root/tests/sverif/generated/fresh_points.tsv");
for my $single ( 0, 1 ) {
    my $eps    = 2**( $single ? -23 : -52 );
    my $suffix = $single ? '_f32' : q{};
    my %seen;
    for my $line (@rows) {
        chomp $line;
        next if $line eq q{} || $line =~ /\A(?:\#|function)/xms;
        my ( $name, $args, $value, undef, $scale ) = split /\t/xms, $line, -1;
        next if $name !~ /_u\z/xms;
        my @want = numbers($value);
        my @a    = split /;/xms, $args;
        $scale = $scale > 1 ? $scale : 1;
        $seen{$name}++;

        if ( $name eq 'amplitude_phase_u' ) {
            my $call = Math::RiceMath::Czt->can( $name . $suffix );
            my $r    = $call->( [ $a[0], $a[1] ], { re => $a[2], im => $a[3], cov => $a[4] } );
            ok( abs( $r->{amplitude} - $want[0] ) <= 64 * $eps, "amplitude$suffix against mpmath" );
            ok( abs( $r->{phase} - $want[1] ) <= 64 * $eps,     "phase$suffix against mpmath" );
            next;
        }
        my ( $n, @got ) = transform( $name, $suffix, \@a );
        my $bound  = $scale * 32 * ( $n + 1 ) * ( $a[2] + 1 ) * $eps;
        my $worst  = 0;
        my $within = 1;
        for my $i ( 0 .. $#want ) {
            my $d = abs( ( $got[$i] // 1e99 ) - $want[$i] );
            $worst = $d if $d > $worst;
            $within &&= $d <= $bound;
        }
        is( scalar @got, scalar @want, "$name$suffix length" );
        ok( $within && $worst <= $bound, "$name$suffix against mpmath" )
            or diag("worst $worst bound $bound");
    }
    for my $name (qw(czt_u frft_u dtft_band_u dtft_band_real_u zoom_fft_u amplitude_phase_u)) {
        is( $seen{$name}, 20, "$name$suffix reference coverage" );
    }
}

done_testing;

1;
