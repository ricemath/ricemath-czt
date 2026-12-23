use strict;
use warnings;
use Test2::V0;
use File::Find ();

my %on_disk;
File::Find::find(
    {
        no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            ( my $p = $File::Find::name ) =~ s{^perl/}{};
            $on_disk{$p} = 1;
        },
    },
    'perl',
);

open my $fh, '<', 'perl/MANIFEST' or die "perl/MANIFEST: $!";
my %listed = map { chomp; ( $_ => 1 ) } grep { /\S/ } <$fh>;
close $fh;

is( [ sort grep { !$listed{$_} } keys %on_disk ], [], 'every file of perl/ is in MANIFEST' );
is( [ sort grep { !-e "perl/$_" } keys %listed ], [], 'every MANIFEST line exists' );

open my $cargo, '<', 'Cargo.toml' or die "Cargo.toml: $!";
my ($want) = map { /^version\s*=\s*"([^"]+)"/ ? $1 : () } <$cargo>;
close $cargo;

require Math::RiceMath::Czt;
is( $Math::RiceMath::Czt::VERSION, $want, 'VERSION equals Cargo.toml' );
ok( Math::RiceMath::Czt->can('import'), 'the module loads' );

done_testing;
