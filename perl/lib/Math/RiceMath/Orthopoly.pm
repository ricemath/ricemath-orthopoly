package Math::RiceMath::Orthopoly;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Orthopoly - orthogonal polynomials over the ricemath-orthopoly C library

=head1 SYNOPSIS

    use Math::RiceMath::Orthopoly ();
    print "version $Math::RiceMath::Orthopoly::VERSION\n";

=head1 DESCRIPTION

This module binds the C library of the ricemath-orthopoly crate with
L<FFI::Platypus>. This part holds the dist only; later parts add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
