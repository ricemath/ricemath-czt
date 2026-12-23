package main;

use strict;
use warnings;
use Carp           qw(croak);
use Cwd            ();
use File::Basename ();
use File::Copy     ();
use File::Find     ();
use File::Path     ();
use File::Spec     ();
use File::Temp     ();
use Test2::V0;

# Run a command and return its status and its output.
sub run {
    my (@cmd) = @_;
    open my $fh, '-|', @cmd or return ( -1, q{} );
    local $/ = undef;
    my $text = <$fh>;
    my $ok   = close $fh;
    return ( $ok ? 0 : 1, $text // q{} );
}

my ($have_make) = run( 'make', '--version' );
skip_all('make is not installed') if $have_make != 0;

my $root = Cwd::getcwd();
my $tmp  = File::Temp->newdir( 'czt-perl-dist-XXXXXX', TMPDIR => 1, CLEANUP => 1 );
my $copy = File::Spec->catdir( $tmp->dirname, 'perl' );

File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            ( my $rel = $File::Find::name ) =~ s{ \A perl/ }{}xms;
            my $to = File::Spec->catfile( $copy, $rel );
            File::Path::make_path( File::Basename::dirname($to) );
            File::Copy::copy( $File::Find::name, $to ) or croak "copy $rel: $!";
            return;
        },
    },
    'perl',
);

chdir $copy or croak "chdir: $!";

my ( $st, $out ) = run( $^X, 'Makefile.PL' );
is( $st, 0, 'perl Makefile.PL works' ) or diag $out;

( $st, $out ) = run( 'make', 'distcheck' );
is( $st, 0, 'make distcheck works' ) or diag $out;
unlike( $out, qr{ Not \s in \s MANIFEST | No \s such \s file }xms, 'distcheck finds no gap' );

( $st, $out ) = run( 'make', 'dist' );
is( $st, 0, 'make dist works' ) or diag $out;
my @tar = glob 'Math-RiceMath-Czt-*.tar.gz';
is( scalar @tar, 1, 'make dist writes one tarball' );

chdir $root or croak "chdir: $!";

done_testing;

1;
