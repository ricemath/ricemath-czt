package Math::RiceMath::Czt::Error;

use strict;
use warnings;
use Carp ();

our $VERSION = '0.0.0';

use overload
    q{""}    => \&message,
    q{bool}  => sub {1},
    fallback => 1;

# Status code of the C library -> subclass and kind name.
my %KIND = (
    1 => [ 'InvalidInput', 'invalid_input' ],
    2 => [ 'Length',       'length' ],
    3 => [ 'Overflow',     'overflow' ],
    4 => [ 'NullPointer',  'null_pointer' ],
    5 => [ 'Internal',     'internal' ],
);

my @FIELDS = qw(status kind kind_name field reason position);

for my $field (@FIELDS) {
    my $code = sub { return $_[0]{$field} };
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- accessors are made from one list
    no strict 'refs';
    *{ __PACKAGE__ . "::$field" } = $code;
}

for my $entry ( values %KIND, ['LibraryNotFound'] ) {
    my $class = __PACKAGE__ . q{::} . $entry->[0];
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- subclasses are made from one list
    no strict 'refs';
    @{ $class . '::ISA' } = (__PACKAGE__);
}

sub new {
    my ( $class, %arg ) = @_;
    return bless {%arg}, $class;
}

sub throw {
    my ( $class, %arg ) = @_;
    if ( ref $class ) {
        Carp::croak($class);
    }
    my $self = $class->new(%arg);
    $self->{message} //= $self->_default_message;
    Carp::croak($self);
}

sub _default_message {
    my ($self) = @_;
    my $field  = defined $self->{field}  ? $self->{field}  : q{};
    my $reason = defined $self->{reason} ? $self->{reason} : q{};
    return "$self->{kind_name}: $field: $reason";
}

sub message {
    my ($self) = @_;
    return $self->{message};
}

# Throw the subclass of a C status, with the fields of the C detail.
sub from_status {
    my ( $class, $status, $field, $reason ) = @_;
    my $entry = $KIND{$status} // $KIND{5};
    my $sub   = __PACKAGE__ . q{::} . $entry->[0];
    return $sub->throw(
        status    => $status,
        kind      => $status,
        kind_name => $entry->[1],
        field     => $field,
        reason    => $reason,
    );
}

1;

__END__

=head1 NAME

Math::RiceMath::Czt::Error - exceptions of Math::RiceMath::Czt

=head1 SYNOPSIS

    use Math::RiceMath::Czt::Error ();
    eval { Math::RiceMath::Czt::czt_direct( [], 0, 1, 4 ); 1 }
        or print $@->kind_name, q{ }, $@->field, "\n";

=head1 DESCRIPTION

A call that the C library refuses throws an object of a subclass of this class.
The object stringifies to its message.

=head1 METHODS

=head2 throw

Make an object from key and value pairs and die with it.

=head2 from_status

Throw the subclass of a C status, with the C<field> and C<reason> of the C detail.

=head2 status

The status code of the C library.

=head2 kind

The kind of the C detail. It is the same as the status.

=head2 kind_name

The kind as a short name.

=head2 field

The name of the argument that the C library names.

=head2 reason

The reason text of the C detail.

=head2 position

The position of the fault, or undef when the C detail has none.

=head2 message

The text of the exception.

=head1 CLASSES

The subclasses are C<InvalidInput>, C<Length>, C<Overflow>, C<NullPointer>,
C<Internal> and C<LibraryNotFound>, each in the namespace of this class.

=head1 LICENSE

MIT OR Apache-2.0

=cut
