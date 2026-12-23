package Math::RiceMath::Czt::FFI;

use strict;
use warnings;
use Carp           ();
use File::Basename ();
use File::Spec;
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer ();
use FFI::Platypus::Record;
use Math::RiceMath::Czt::Error ();

our $VERSION = '0.0.0';

my $PREFIX = 'Math::RiceMath::Czt::FFI::';

# Record classes: field order and types as the C header.
# The C detail has char name[32] and char reason[64].
my %RECORD = (
    Complex64  => [ double => 're',   double       => 'im' ],
    Complex32  => [ float  => 're',   float        => 'im' ],
    Variance64 => [ double => 're',   double       => 'im',   double       => 'cov' ],
    Variance32 => [ float  => 're',   float        => 'im',   float        => 'cov' ],
    Detail     => [ sint32 => 'kind', 'string(32)' => 'name', 'string(64)' => 'reason' ],
);

for my $name ( sort keys %RECORD ) {
    my $class  = $PREFIX . $name;
    my $layout = join q{, }, map { q{'} . $_ . q{'} } @{ $RECORD{$name} };
    ## no critic (BuiltinFunctions::ProhibitStringyEval) -- record_layout_1 reads the calling package
    eval "package $class; use FFI::Platypus::Record; record_layout_1($layout); 1"
        or Carp::croak($@);
}

sub library_path {
    my $env     = $ENV{RICEMATH_CZT_LIB};
    my $ext     = $^O eq 'darwin' ? 'dylib' : 'so';
    my $dir     = File::Basename::dirname( File::Spec->rel2abs(__FILE__) );
    my $root    = File::Spec->catdir( $dir, ('..') x 5 );
    my $default = File::Spec->catfile( $root, 'target', 'release', "libricemath_czt_capi.$ext" );
    $default = File::Spec->canonpath($default);
    return $env     if defined $env && length $env && -f $env;
    return $default if -f $default;
    return Math::RiceMath::Czt::Error::LibraryNotFound->throw(
        status    => -1,
        kind      => -1,
        kind_name => 'library_not_found',
        field     => 'RICEMATH_CZT_LIB',
        reason    => 'not found: RICEMATH_CZT_LIB=' . ( $env // q{} ) . " or $default",
    );
}

my ( $ffi, %bound );

sub platypus {
    return $ffi if $ffi;
    my $new = FFI::Platypus->new( api => 2 );
    $new->lib( library_path() );
    $ffi = $new;
    return $ffi;
}

# Bind a C function once: name without the prefix, argument types.
sub bind_function {
    my ( $name, @types ) = @_;
    my $key = join q{ }, $name, @types;
    $bound{$key} //= platypus()->function( "rm_czt_$name" => \@types => 'sint32' );
    return $bound{$key};
}

sub new_record {
    my ( $name, @args ) = @_;
    return ( $PREFIX . $name )->new(@args);
}

sub record_type {
    my ($name) = @_;
    return 'record(' . $PREFIX . $name . ')';
}

sub pointer_of {
    my ($ref) = @_;
    my ( $pointer, $size ) = FFI::Platypus::Buffer::scalar_to_buffer( ${$ref} );
    return $pointer;
}

# Throw the class of a non-zero status, with the fields of the detail record.
sub check {
    my ( $status, $detail ) = @_;
    return 1 if $status == 0;
    return Math::RiceMath::Czt::Error->from_status( $status, $detail->name, $detail->reason );
}

1;

__END__

=head1 NAME

Math::RiceMath::Czt::FFI - FFI::Platypus plumbing of Math::RiceMath::Czt (internal)

=head1 DESCRIPTION

This module finds the C library, defines the record classes of its structs
and binds its functions. It is not a public interface.
The library is the file in C<RICEMATH_CZT_LIB>, else
F<target/release/libricemath_czt_capi.so> (F<.dylib> on macOS) under the repository root.
A missing library throws C<Math::RiceMath::Czt::Error::LibraryNotFound>.

=head1 FUNCTIONS

=head2 library_path

The path of the library.

=head2 platypus

The FFI::Platypus object, made once.

=head2 bind_function

Bind a C function by name and argument types.

=head2 new_record

Make a record of one of the classes C<Complex64>, C<Complex32>, C<Variance64>, C<Variance32> or C<Detail>.

=head2 record_type

The Platypus type text of a record class.

=head2 pointer_of

The address of the bytes of a Perl string.

=head2 check

Return true for status 0; else throw the error class of the status.

=head1 LICENSE

MIT OR Apache-2.0

=cut
