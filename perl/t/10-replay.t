package main;

use strict;
use warnings;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Test2::V0;
use Math::RiceMath::Czt qw();
use Replay              qw(read_results read_function_names call_row);

my $path = $ENV{RICEMATH_CZT_RESULTS};
if ( !defined $path || $path eq q{} ) {
    die "RICEMATH_CZT_RESULTS is not set: it names the fixture results file of the Rust core\n";
}

my ( $rows, $end ) = read_results($path);
my $names = read_function_names("$Bin/../../tests/fixtures/values.tsv");

ok( defined $end, 'the results file has an END line' )
    or diag 'NOTE: the results file has no END line';
is( scalar @{$rows}, $end, 'the R count equals END' );

my ( %seen, @diff );
for my $row ( @{$rows} ) {
    my ($function) = split /:/xms, $row->{name};
    $seen{$function}++;
    my $got = call_row( 'Math::RiceMath::Czt', $row );
    if ( !defined $got ) {
        push @diff, "$row->{name}: no public sub";
        next;
    }
    my @want  = ( $row->{status}, $row->{results}, $row->{detail} );
    my @label = qw(status results detail);
    for my $i ( 0 .. 2 ) {
        next if $want[$i] eq $got->[$i];
        push @diff,
              "$row->{name}: $label[$i] want "
            . substr( $want[$i],  0, 80 ) . ' got '
            . substr( $got->[$i], 0, 80 );
    }
}

for my $name ( @{$names} ) {
    ok( $seen{$name}, "function $name has a line" );
}

note scalar( @{$rows} ) . ' lines replayed, ' . scalar(@diff) . ' differences';
my $upto = @diff > 10 ? 9 : $#diff;
note $diff[$_] for 0 .. $upto;
is( \@diff, [], 'every R line has the same status, bits and detail' );

done_testing;

1;
