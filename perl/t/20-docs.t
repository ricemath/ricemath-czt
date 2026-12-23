package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

sub run_example {
    open my $fh, '-|', $^X, '-Iperl/lib', 'perl/examples/example.pl'
        or croak "example.pl: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak 'example.pl exited with a fault';
    return $text;
}

my $doc    = read_text('docs/perl.md');
my $script = read_text('perl/examples/example.pl');

my ($first_perl) = $doc =~ m{ ^ ```perl \n (.*?) ^ ``` $ }xms;
is( $first_perl, $script, 'the first perl block of docs/perl.md equals perl/examples/example.pl' );

my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $doc =~ m{ \Q$marker\E \n+ ```text \n (.*?) ^ ``` $ }xms;
ok( defined $expected, 'the marker is followed by a text block' );

require Math::RiceMath::Czt;
my @names = @Math::RiceMath::Czt::EXPORT_OK;
ok( scalar @names, 'the module exports names' );
for my $name (@names) {
    ok( index( $doc, "`$name`" ) >= 0, "docs/perl.md names $name" );
}

SKIP: {
    skip 'FFI::Platypus is not installed', 1 if !eval { require FFI::Platypus; 1 };
    my @want  = split /\n/xms, $expected // q{};
    my @got   = split /\n/xms, run_example();
    my $count = @want > @got ? scalar @want : scalar @got;
    my @bad;
    for my $i ( 0 .. $count - 1 ) {
        my $w = $want[$i] // '(no line)';
        my $g = $got[$i]  // '(no line)';
        if ( $w ne $g ) {
            push @bad, 'output line ' . ( $i + 1 ) . ": document has '$w', run gives '$g'";
        }
    }
    is( \@bad, [], 'the example output equals the text block of docs/perl.md' );
}

done_testing;

1;
