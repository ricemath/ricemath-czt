package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;

# Coverage: every function of the C header has a Perl function, or an exception with a reason.
# The test reads the source text only, so it runs without FFI::Platypus.

# Header names that Perl does not offer, each with its reason.
my %EXCEPTIONS
    = ( status_message =>
        'returns the text of a status code; Perl raises the error classes of Math::RiceMath::Czt::Error',
    );

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

sub header_base_names {
    my ($text) = @_;
    my %seen;
    while ( $text =~ m{ \b rm_czt_ ([a-z0-9_]+) \s* \( }xmsg ) {
        my $name = $1;
        $name =~ s/_f32\z//xms;
        $seen{$name} = 1;
    }
    my @names = sort keys %seen;
    return @names;
}

sub table_names {
    my ($text) = @_;
    my %seen;
    while ( $text =~ m{ \[ \s* '([a-z0-9_]+)' }xmsg ) {
        $seen{$1} = 1;
    }
    return \%seen;
}

# Returns the header names that have no Perl function and no exception.
sub missing_names {
    my ( $header, $table ) = @_;
    return grep { !$table->{$_} && !exists $EXCEPTIONS{$_} } header_base_names($header);
}

my $header = read_text('capi/include/ricemath_czt.h');
my $table  = table_names( read_text('perl/lib/Math/RiceMath/Czt.pm') );

my @header_names = header_base_names($header);
ok( scalar @header_names, 'the header names functions' );
is( [ missing_names( $header, $table ) ], [], 'every header function has a Perl function' );

# The check itself: a header with one more name is reported by name.
my $extra = $header . "\nint32_t rm_czt_no_such_function(void);\n";
is( [ missing_names( $extra, $table ) ],
    ['no_such_function'],
    'a missing name is reported by name'
);

for my $name ( sort keys %EXCEPTIONS ) {
    ok( length $EXCEPTIONS{$name}, "exception $name has a reason" );
}

done_testing;

1;
