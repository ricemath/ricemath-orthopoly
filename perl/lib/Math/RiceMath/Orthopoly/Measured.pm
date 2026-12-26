package Math::RiceMath::Orthopoly::Measured;
use strict;
use warnings;
use Carp                             qw(carp);
use Scalar::Util                     qw(blessed reftype);
use Math::RiceMath::Orthopoly::Error ();

my $error_class = 'Math::RiceMath::Orthopoly::Error';
my %cache;

sub _fail {
    my ( $field, $reason ) = @_;
    return $error_class->throw( status => 1, field => $field, reason => $reason );
}

# Turn one argument into (value, std_dev). A plain number has std_dev 0.
sub _split {
    my ( $name, $arg ) = @_;
    return ( $arg, 0 ) if !ref $arg;
    if ( blessed $arg ) {
        return _fail( $name,
            'a RiceMath Uncertain object loses correlation; pass { value, std_dev } and use the gradient'
        );
    }
    if ( ref $arg ne 'HASH' ) { return _fail( $name, 'must be a number or { value, std_dev }' ) }
    my @unknown = grep { $_ ne 'value' && $_ ne 'std_dev' } keys %{$arg};
    if (@unknown)                 { return _fail( $name, "unknown key $unknown[0]" ) }
    if ( !defined $arg->{value} ) { return _fail( $name, 'value is required' ) }
    return ( $arg->{value}, $arg->{std_dev} // 0 );
}

sub _function {
    my ( $ffi, $cname, $real ) = @_;
    my $key = "$cname/$real";
    return $cache{$key} //= $ffi->function(
        $cname => [
            'size_t',   "$real\[]", "$real\[]", 'opaque', "$real\[]", "$real\[]",
            'uint32[]', "$real\[]", 'detail*'
        ] => 'sint32'
    );
}

# Split the plain argument list into exact order, values, deviations and input names.
sub _gather {
    my ( $names, $args ) = @_;
    if ( @{$args} != @{$names} ) {
        $error_class->throw(
            status => 3,
            field  => 'arguments',
            value  => scalar @{$args},
            limit  => scalar @{$names}
        );
    }
    my ( $n, @value, @sd, @input );
    for my $i ( 0 .. $#{$args} ) {
        my $name = $names->[$i];
        if ( $name eq 'n' ) {
            if ( ref $args->[$i] ) { _fail( 'n', 'the order must be an exact number' ) }
            $n = $args->[$i];
            next;
        }
        my ( $v, $s ) = _split( $name, $args->[$i] );
        push @value, $v;
        push @sd,    $s;
        push @input, $name;
    }
    return ( $n, \@value, \@sd, \@input );
}

# Turn a nonzero status into the matching error.
sub _throw_status {
    my ( $status, $detail ) = @_;
    my $field = ( split /\0/xms, $detail->name )[0];
    my $why   = ( split /\0/xms, $detail->reason )[0];
    if ( $status == 10 ) { _fail( 'std_dev',     'std_dev must be finite and not negative' ) }
    if ( $status == 11 ) { _fail( 'correlation', 'the correlation matrix is not valid' ) }
    if ( $status == 12 ) { _fail( 'unavailable', 'no output has a valid std_dev near a seam' ) }
    my %data = ( status => $status );
    $data{field}           = $field if $status >= 1 && $status <= 4;
    $data{reason}          = $why   if $status == 1 || $status == 5;
    @data{qw(value limit)} = ( $detail->value, $detail->limit )
        if $status == 2 || $status == 3;
    return $error_class->throw(%data);
}

# Build one output record from the native arrays.
sub _item {
    my ( $o, $out, $input ) = @_;
    my $count = @{$input};
    my $kind  = $out->{note}[$o] & 0xff;
    my $at    = $input->[ ( $out->{note}[$o] >> 8 ) - 1 ] // 'input';
    if ( $kind == 2 ) {
        return {
            value       => undef,
            std_dev     => undef,
            gradient    => undef,
            unavailable => "seam near $at within two standard deviations"
        };
    }
    carp "near_limit: $at" if $kind == 1;
    return {
        value    => $out->{value}[$o],
        std_dev  => $out->{sd}[$o],
        gradient => [ @{ $out->{grad} }[ $o * $count .. $o * $count + $count - 1 ] ]
    };
}

# Same-name measured call. $spec is [ffi, cname, names, mode, real]; 'n' stays exact.
sub call {
    my ( $spec, @args )                       = @_;
    my ( $ffi, $cname, $names, $mode, $real ) = @{$spec};
    my ( $n, $value, $sd, $input )            = _gather( $names, \@args );
    my $count = @{$value};
    my $k     = $mode eq 'pair' ? 2 : 1;
    my %out   = (
        value => [ (0) x $k ],
        sd    => [ (0) x $k ],
        note  => [ (0) x $k ],
        grad  => [ (0) x ( $k * $count ) ],
    );
    my $function = _function( $ffi, $cname, $real );
    my $detail   = Math::RiceMath::Orthopoly::FFI::Detail->new();
    my $status   = $function->call( $n, $value, $sd, undef, @out{qw(value sd note grad)}, $detail );
    _throw_status( $status, $detail ) if $status;
    my @result = map { _item( $_, \%out, $input ) } 0 .. $k - 1;
    return $mode eq 'pair' ? { value => $result[0], derivative => $result[1] } : $result[0];
}

# Recurrence coefficients with measured family parameters. $values and $sds hold a and b; $corr is
# undef or a 2 by 2 array reference. The result has alpha and beta, each like a measured record.
sub recurrence {
    my ( $ffi, $real, $spec ) = @_;
    my ( $code, $k, $values, $sds, $corr ) = @{$spec}{qw(code k values sds corr)};
    my $flat;
    if ( defined $corr ) {
        if (   ref $corr ne 'ARRAY'
            || @{$corr} != 2
            || grep { ref $_ ne 'ARRAY' || @{$_} != 2 } @{$corr} )
        {
            _fail( 'corr', 'must be a 2 by 2 array reference' );
        }
        $flat = [ map { @{$_} } @{$corr} ];
    }
    my %out      = ( value => [ 0, 0 ], sd => [ 0, 0 ], note => [ 0, 0 ], grad => [ 0, 0, 0, 0 ] );
    my $function = $ffi->function(
        'rm_orthopoly_recurrence_coefficients_propagate'
            . ( $real eq 'float' ? '_f32' : q{} ) => [
            'sint32', 'size_t', "$real\[2]", "$real\[2]", ( defined $flat ? "$real\[]" : 'opaque' ),
            "$real\[2]", "$real\[2]", 'uint32[2]', "$real\[4]", 'detail*'
            ] => 'sint32'
    );
    my $detail = Math::RiceMath::Orthopoly::FFI::Detail->new();
    my $status
        = $function->call( $code, $k, $values, $sds, $flat, @out{qw(value sd note grad)}, $detail );
    _throw_status( $status, $detail ) if $status;
    my @result = map { _item( $_, \%out, [qw(a b)] ) } 0 .. 1;
    return { alpha => $result[0], beta => $result[1] };
}
1;
__END__
=head1 NAME

Math::RiceMath::Orthopoly::Measured - internal measured-input calls

=head1 DESCRIPTION

Used by the same-name functions when an argument is a reference. An argument is a number or a hash
reference with C<value> and C<std_dev>. The call returns C<value>, C<std_dev> and C<gradient>.
A pair function returns C<value> and C<derivative>, each with those keys. An output that a nearby
seam makes unavailable has undef numbers and a reason in C<unavailable>. A near-limit note calls
C<carp> with C<near_limit> and the input name. Inputs are independent. Objects are rejected.

=head1 LICENSE

MIT OR Apache-2.0

=cut
