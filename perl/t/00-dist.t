package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find ();

sub read_lines {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    my @lines = <$fh>;
    close $fh or croak "$path: $!";
    chomp @lines;
    return @lines;
}

sub cargo_version {
    my @hits = grep { m{ \A version \s* = \s* " }xms } read_lines('Cargo.toml');
    my ($v) = $hits[0] =~ m{ " ([^"]+) " }xms;
    return $v;
}

my %on_disk;
File::Find::find(
    {
        no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            ( my $p = $File::Find::name ) =~ s{ \A perl/ }{}xms;
            $on_disk{$p} = 1;
            return;
        },
    },
    'perl',
);

my %listed = map { ( $_ => 1 ) } grep { m{ \S }xms } read_lines('perl/MANIFEST');

is( [ sort grep { !$listed{$_} } keys %on_disk ], [], 'every file of perl/ is in MANIFEST' );
is( [ sort grep { !-e "perl/$_" } keys %listed ], [], 'every MANIFEST line exists' );

require Math::RiceMath::Czt;
is( $Math::RiceMath::Czt::VERSION, cargo_version(), 'VERSION equals Cargo.toml' );
ok( Math::RiceMath::Czt->can('import'), 'the module loads' );

done_testing;

1;
