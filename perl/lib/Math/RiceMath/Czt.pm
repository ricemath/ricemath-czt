package Math::RiceMath::Czt;

use strict;
use warnings;

our $VERSION = '0.0.0';

use Exporter 'import';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Czt - Perl binding of the RiceMath CZT C library

=head1 SYNOPSIS

    use Math::RiceMath::Czt ();
    print $Math::RiceMath::Czt::VERSION, "\n";

=head1 DESCRIPTION

This module binds the C library built by C<capi/> with FFI::Platypus.
Later versions add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
