package main;

use strict;
use warnings;
use Math::RiceMath::Czt qw(czt_direct czt dtft_band czt_spiral band_frequencies);

# Print the name of the call and its numbers.
sub show {
    my ( $name, $format, @items ) = @_;
    print "$name: ", join( q{ }, map { sprintf $format, $_ } @items ), "\n";
    return;
}

sub magnitude {
    my ($z) = @_;
    return sqrt( $z->[0]**2 + $z->[1]**2 );
}

my @ones    = map { [ 1, 0 ] } 1 .. 4;
my @impulse = ( [ 1, 0 ], [ 0, 0 ], [ 0, 0 ], [ 0, 0 ] );

show( 'czt_direct', '%.3f', map { magnitude($_) } @{ czt_direct( \@ones, 0, 0.25, 4 ) } );
show( 'czt',        '%.3f', map { magnitude($_) } @{ czt( \@ones, 0, 0.25, 4 ) } );
show( 'dtft_band',  '%.3f', map { magnitude($_) } @{ dtft_band( \@impulse, 0, 0.25, 4 ) } );
show( 'czt_spiral', '%.3f',
    map { magnitude($_) } @{ czt_spiral( \@ones, [ 1, 0 ], [ 1, 0 ], 3 ) } );
show( 'band_frequencies', '%.2f', @{ band_frequencies( 0, 1, 1, 5 ) } );

# A step outside -1..1 is refused by the C library.
my $ok = eval { czt_direct( \@ones, 0, 2, 4 ); 1 };
if ( !$ok && ref $@ && $@->isa('Math::RiceMath::Czt::Error') ) {
    print 'error: ', ref $@, q{ }, $@->kind_name, "\n";
}

1;
