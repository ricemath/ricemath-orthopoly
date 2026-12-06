package Math::RiceMath::Orthopoly::FFI;
use strict;
use warnings;
use FFI::Platypus 2.00;
use File::Basename                   qw(dirname);
use File::Spec                       ();
use Math::RiceMath::Orthopoly::Error ();

sub load {
    my $root = dirname(__FILE__);
    $root = dirname($root) for 1 .. 5;
    my $suffix   = $^O eq 'darwin' ? 'dylib' : 'so';
    my $default  = File::Spec->rel2abs("$root/target/release/libricemath_orthopoly_capi.$suffix");
    my $override = $ENV{RICEMATH_ORTHOPOLY_LIB};
    my $ffi      = FFI::Platypus->new( api => 2 );
    my $path     = $override // $default;
    if ( !-f $path || !eval { $ffi->lib($path); $ffi->find_symbol('rm_orthopoly_version') } ) {
        Math::RiceMath::Orthopoly::Error->throw(
            status  => 10,
            message => 'Cannot load RICEMATH_ORTHOPOLY_LIB='
                . ( $override // '(unset)' )
                . "; repository library: $default"
        );
    }
    $ffi->type( 'record(Math::RiceMath::Orthopoly::FFI::Detail)' => 'detail' );
    return $ffi;
}
{
    ## no critic (Modules::ProhibitMultiplePackages) -- Keep the sole ABI record beside its internal loader.
    package Math::RiceMath::Orthopoly::FFI::Detail;
    use FFI::Platypus::Record;
    record_layout_1(
        'uint64'     => 'value',
        'uint64'     => 'limit',
        'sint32'     => 'status',
        'string(20)' => 'name',
        'string(64)' => 'reason'
    );
}
1;
__END__
=head1 NAME

Math::RiceMath::Orthopoly::FFI - internal loader and ABI record

=head1 DESCRIPTION

Loads RICEMATH_ORTHOPOLY_LIB when set, otherwise the repository release library.
The detail record matches rm_orthopoly_error in the C header, including its
20-byte name and 64-byte reason. The ABI returns scalar outputs through pointers.

=head1 LICENSE

MIT OR Apache-2.0

=cut
