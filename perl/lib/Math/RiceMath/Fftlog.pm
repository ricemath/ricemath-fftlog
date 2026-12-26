package Math::RiceMath::Fftlog;

use strict;
use warnings;
use Carp    qw(croak);
use English qw(-no_match_vars);
use Exporter 'import';
use FFI::Platypus::Buffer qw(scalar_to_pointer);
use Math::RiceMath::Fftlog::Error;
use Math::RiceMath::Fftlog::FFI;

our $VERSION = '0.1.0';

# One line per public function: Perl name, C name, then (argument, type) pairs
# in the order of the Rust function, then the kind of the result.
# Types: f float, n size, z complex hash, ia/ic real/complex input array,
# oa/oc real/complex output array (array ref, filled), sc scratch (array ref,
# only its length counts), pa array ref of mu, dln, offset, bias, wk hidden work buffer of the length of the output.
my @FHT_ARGS = (
    [ a       => 'ia' ],
    [ l       => 'f' ],
    [ dln     => 'f' ],
    [ offset  => 'f' ],
    [ bias    => 'f' ],
    [ out     => 'oa' ],
    [ scratch => 'sc' ],
);
my @U_ARGS = (
    [ a          => 'ia' ],
    [ std_dev    => 'ia' ],
    [ parameters => 'pa' ],
    [ out        => 'oa' ],
    [ out_std    => 'oa' ],
    [ scratch    => 'sc' ],
);
my @TABLE = (
    [ 'ln_gamma', 'ln_gamma', [ [ z => 'z' ] ], 'z' ],
    [   'coefficients',
        'coefficients',
        [   [ mu     => 'f' ],
            [ bias   => 'f' ],
            [ n      => 'n' ],
            [ dln    => 'f' ],
            [ offset => 'f' ],
            [ out    => 'oc' ],
            [ work   => 'wk' ],
        ],
        'out'
    ],
    [   'low_ringing_offset', 'low_ringing_offset',
        [ [ mu => 'f' ], [ bias => 'f' ], [ dln => 'f' ], [ initial => 'f' ] ], 'f'
    ],
    [ 'log_grid', 'log_grid', [ [ center => 'f' ], [ dln => 'f' ], [ out => 'oa' ] ],     'out' ],
    [ 'reciprocal_center', 'reciprocal_center', [ [ center => 'f' ], [ offset => 'f' ] ], 'f' ],
    [ 'fht_scratch_len',   'fht_scratch_len',   [ [ n => 'n' ] ],                         'n' ],
    [   'fht', 'fht',
        [   [ a       => 'ia' ],
            [ mu      => 'f' ],
            [ dln     => 'f' ],
            [ offset  => 'f' ],
            [ bias    => 'f' ],
            [ out     => 'oa' ],
            [ scratch => 'sc' ],
        ],
        'out'
    ],
    [   'ifht', 'ifht',
        [   [ a       => 'ia' ],
            [ mu      => 'f' ],
            [ dln     => 'f' ],
            [ offset  => 'f' ],
            [ bias    => 'f' ],
            [ out     => 'oa' ],
            [ scratch => 'sc' ],
        ],
        'out'
    ],
    [ 'mellin_scratch_len', 'mellin_scratch_len', [ [ n => 'n' ] ], 'n' ],
    [   'mellin', 'mellin',
        [ [ a => 'ia' ], [ dln => 'f' ], [ c => 'f' ], [ out => 'oc' ], [ scratch => 'sc' ] ],
        'out'
    ],
    [   'inverse_mellin', 'inverse_mellin',
        [ [ m => 'ic' ], [ dln => 'f' ], [ c => 'f' ], [ out => 'oa' ], [ scratch => 'sc' ] ],
        'out'
    ],
    [ 'spherical_bessel',    'spherical_bessel',    [@FHT_ARGS],      'out' ],
    [ 'ispherical_bessel',   'ispherical_bessel',   [@FHT_ARGS],      'out' ],
    [ 'fht_u_scratch_len',   'fht_u_scratch_len',   [ [ n => 'n' ] ], 'n' ],
    [ 'fht_u',               'fht_u',               [@U_ARGS],        'out' ],
    [ 'ifht_u',              'ifht_u',              [@U_ARGS],        'out' ],
    [ 'spherical_bessel_u',  'spherical_bessel_u',  [@U_ARGS],        'out' ],
    [ 'ispherical_bessel_u', 'ispherical_bessel_u', [@U_ARGS],        'out' ],
    [   'mellin_u',
        'mellin_u',
        [   [ a       => 'ia' ],
            [ std_dev => 'ia' ],
            [ dln     => 'f' ],
            [ c       => 'f' ],
            [ out     => 'oc' ],
            [ out_var => 'oa' ],
            [ scratch => 'sc' ],
        ],
        'out'
    ],
    [   'amplitude_phase_std', 'amplitude_phase_std',
        [ [ re => 'f' ], [ im => 'f' ], [ var_re => 'f' ], [ var_im => 'f' ], [ cov => 'f' ] ], 'p'
    ],
);

our @EXPORT_OK   = ( ( map { ( $_->[0], $_->[0] . '_f32' ) } @TABLE ), 'hankel_ogata' );
our %EXPORT_TAGS = ( all => [@EXPORT_OK] );

my %PRECISION = (
    f64 => { pack => 'd', width => 8, ftype => 'double', cx => 'cx64', suffix => q{} },
    f32 => { pack => 'f', width => 4, ftype => 'float',  cx => 'cx32', suffix => '_f32' },
);

sub _c_types {
    my ( $spec, $result, $prec ) = @_;
    my %for = (
        f  => [ $prec->{ftype} ],
        n  => ['size_t'],
        z  => [ $prec->{cx} ],
        pa => [ ( $prec->{ftype} ) x 4 ],
        map { $_ => [ 'opaque', 'size_t' ] } qw(ia ic oa oc sc wk),
    );
    my @types = map { @{ $for{ $_->[1] } } } @{$spec};
    push @types, 'opaque' if $result ne 'out';
    return [ @types, 'detail*' ];
}

sub _complex_class {
    my ($prec) = @_;
    return $prec->{pack} eq 'd'
        ? 'Math::RiceMath::Fftlog::FFI::Complex'
        : 'Math::RiceMath::Fftlog::FFI::ComplexF32';
}

sub _flatten {
    my ( $items, $complex ) = @_;
    return map { ( $_->{re}, $_->{im} ) } @{$items} if $complex;
    return @{$items};
}

sub _buffer_in {
    my ( $ctx, $items, $complex ) = @_;
    my $buf = pack( $ctx->{prec}{pack} . q{*}, _flatten( $items, $complex ) );
    push @{ $ctx->{keep} }, \$buf;
    return ( scalar_to_pointer($buf), scalar @{$items} );
}

sub _buffer_out {
    my ( $ctx, $count, $complex, $target ) = @_;
    my $buf = "\0" x ( $count * $ctx->{prec}{width} * ( $complex ? 2 : 1 ) );
    push @{ $ctx->{keep} }, \$buf;
    my $pack = $ctx->{prec}{pack};
    push @{ $ctx->{post} }, sub {
        my @v = unpack "$pack*", $buf;
        @{$target}
            = $complex
            ? map { { re => $v[ 2 * $_ ], im => $v[ 2 * $_ + 1 ] } } 0 .. $count - 1
            : @v;
    };
    return ( scalar_to_pointer($buf), $count );
}

sub _arg_value {
    my ( $ctx, $type, $value ) = @_;
    if ( $type eq 'z' ) {
        return _complex_class( $ctx->{prec} )->new( re => $value->{re}, im => $value->{im} );
    }
    return @{$value}[ 0 .. 3 ]           if $type eq 'pa';
    return $value                        if $type eq 'f' || $type eq 'n';
    return _buffer_in( $ctx, $value, 0 ) if $type eq 'ia';
    return _buffer_in( $ctx, $value, 1 ) if $type eq 'ic';
    return _buffer_out( $ctx, scalar @{$value}, $type eq 'oc', $value ) if $type =~ /^o[ac]$/msx;
    return _buffer_out( $ctx, scalar @{$value}, 1, [] ) if $type eq 'sc' || $type eq 'wk';
    croak "unknown argument type $type";
}

sub _result_slot {
    my ( $ctx, $result ) = @_;
    my $count = $result eq 'z' || $result eq 'p' ? 2 : 1;
    my $width = $result eq 'n'                   ? 8 : $ctx->{prec}{width};
    my $buf   = "\0" x ( $count * $width );
    push @{ $ctx->{keep} }, \$buf;
    $ctx->{slot} = \$buf;
    return scalar_to_pointer($buf);
}

sub _result_value {
    my ( $ctx, $result ) = @_;
    my $buf = ${ $ctx->{slot} };
    return unpack 'Q', $buf if $result eq 'n';
    my @v = unpack $ctx->{prec}{pack} . q{*}, $buf;
    return { re => $v[0], im => $v[1] } if $result eq 'z';
    return [@v]                         if $result eq 'p';
    return $v[0];
}

sub _build_call {
    my ( $ctx, $spec, $result, @args ) = @_;
    my @visible = grep { $_->[1] ne 'wk' } @{$spec};
    croak 'expected ' . scalar(@visible) . ' arguments, got ' . scalar(@args) if @args != @visible;
    my ( @c_args, $last_out );
    for my $entry ( @{$spec} ) {
        my ( undef, $type ) = @{$entry};
        my $value = $type eq 'wk' ? [ (0) x scalar @{$last_out} ] : shift @args;
        $last_out = $value if $type =~ /^o[ac]$/msx;
        push @c_args, _arg_value( $ctx, $type, $value );
    }
    push @c_args, _result_slot( $ctx, $result ) if $result ne 'out';
    return ( \@c_args, $last_out );
}

sub _make_sub {
    my ( $entry, $prec ) = @_;
    my ( $name, $cname, $spec, $result ) = @{$entry};
    my $symbol = "rm_fftlog_$cname$prec->{suffix}";
    return sub {
        my @args   = @_;
        my $ffi    = Math::RiceMath::Fftlog::FFI::ffi();
        my $code   = $ffi->function( $symbol => _c_types( $spec, $result, $prec ), 'sint32' );
        my $ctx    = { prec => $prec, keep => [], post => [] };
        my $detail = Math::RiceMath::Fftlog::FFI::new_detail();
        my ( $c_args, $last_out ) = _build_call( $ctx, $spec, $result, @args );
        my $status = $code->call( @{$c_args}, $detail );
        _throw_status( $status, $detail ) if $status != 0;
        $_->() for @{ $ctx->{post} };
        return $result eq 'out' ? $last_out : _result_value( $ctx, $result );
    };
}

sub _throw_status {
    my ( $status, $detail ) = @_;
    my $class = Math::RiceMath::Fftlog::Error->class_for_status($status);
    $class->throw(
        status => $status,
        kind   => $detail->kind,
        field  => Math::RiceMath::Fftlog::FFI::detail_text( $detail->argument ),
        reason => Math::RiceMath::Fftlog::FFI::detail_text( $detail->reason ),
    );
    return;
}

sub _ogata_call {
    my ( $symbol, $types, @args ) = @_;
    my $ffi    = Math::RiceMath::Fftlog::FFI::ffi();
    my $detail = Math::RiceMath::Fftlog::FFI::new_detail();
    my $status = $ffi->function( $symbol => $types, 'sint32' )->call( @args, $detail );
    _throw_status( $status, $detail ) if $status != 0;
    return;
}

sub _ogata_value {
    my ( $f, $x, $state ) = @_;
    my $y;
    my $ok = eval { $y = $f->($x); 1 };
    return $y if $ok;
    $state->{error} //= $EVAL_ERROR;
    return 'NaN' + 0;
}

sub _rethrow {
    my ($error) = @_;
    die $error;    ## no critic (ErrorHandling::RequireCarping) -- the saved exception is thrown again unchanged
}

sub _ogata_values {
    my ( $f, $nodes ) = @_;
    my $state  = {};
    my @values = map { _ogata_value( $f, $_, $state ) } unpack 'd*', $nodes;
    return ( pack( 'd*', @values ), $state->{error} );
}

sub hankel_ogata {
    my ( $f, $nu, $k, $n, $h ) = @_;
    my $nodes = pack 'd*', (0) x $n;
    my @head  = ( 'sint32', 'double', 'size_t', 'double' );
    _ogata_call(
        'rm_fftlog_hankel_ogata_nodes',
        [ @head, 'opaque', 'size_t', 'detail*' ],
        $nu, $k, $n, $h, scalar_to_pointer($nodes), $n
    );
    my ( $values, $saved ) = _ogata_values( $f, $nodes );
    my $out = "\0" x 16;
    my $ok  = eval {
        _ogata_call(
            'rm_fftlog_hankel_ogata',
            [ 'opaque', 'size_t', @head, 'opaque', 'size_t', 'detail*' ],
            scalar_to_pointer($values),
            $n, $nu, $k, $n, $h, scalar_to_pointer($out), 2
        );
        1;
    };
    my $c_error = $EVAL_ERROR;
    _rethrow($saved)   if defined $saved;
    _rethrow($c_error) if !$ok;
    return [ unpack 'd2', $out ];
}

for my $entry (@TABLE) {
    for my $prec ( values %PRECISION ) {
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- installs the table subs
        *{ $entry->[0] . $prec->{suffix} } = _make_sub( $entry, $prec );
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Fftlog - Perl binding of the ricemath FFTLog C library

=head1 SYNOPSIS

    use Math::RiceMath::Fftlog qw(ln_gamma log_grid);
    my $g = ln_gamma( { re => 1.5, im => 0 } );
    my $grid = log_grid( 2.0, 0.25, [ (0) x 3 ] );

=head1 DESCRIPTION

This module binds the C library of the C<capi/> directory with FFI::Platypus.
Each function has an C<_f32> twin for single precision. A float is a Perl number.
A complex value is a hash ref with the keys C<re> and C<im>. An output or scratch
argument is an array ref. Its length is the buffer length. The function fills an
output array ref and returns it. A scratch array ref only gives a length. The
number of its items comes from C<fht_scratch_len> or C<mellin_scratch_len>.
A non-zero C status throws an object of a class of
L<Math::RiceMath::Fftlog::Error>.

=head1 FUNCTIONS

=head2 ln_gamma

    my $w = ln_gamma($z);

Complex log gamma of the hash ref C<$z>. The real part must be positive.

=head2 ln_gamma_f32

Single precision C<ln_gamma>.

=head2 coefficients

    coefficients( $mu, $bias, $n, $dln, $offset, $out );

Fills C<$out> with C<$n / 2 + 1> complex FFTLog coefficients.

=head2 coefficients_f32

Single precision C<coefficients>.

=head2 low_ringing_offset

    my $offset = low_ringing_offset( $mu, $bias, $dln, $initial );

The low-ringing offset nearest to C<$initial>.

=head2 low_ringing_offset_f32

Single precision C<low_ringing_offset>.

=head2 log_grid

    log_grid( $center, $dln, $out );

Fills C<$out> with the points C<center * exp((j - (n - 1) / 2) * dln)>.

=head2 log_grid_f32

Single precision C<log_grid>.

=head2 reciprocal_center

    my $k = reciprocal_center( $center, $offset );

C<exp(offset) / center>.

=head2 reciprocal_center_f32

Single precision C<reciprocal_center>.

=head2 fht_scratch_len

    my $count = fht_scratch_len($n);

The number of complex scratch items for C<fht> and C<ifht>.

=head2 fht_scratch_len_f32

Single precision C<fht_scratch_len>.

=head2 fht

    fht( $a, $mu, $dln, $offset, $bias, $out, $scratch );

Forward fast Hankel transform of the array ref C<$a>.

=head2 fht_f32

Single precision C<fht>.

=head2 ifht

    ifht( $a, $mu, $dln, $offset, $bias, $out, $scratch );

Inverse fast Hankel transform.

=head2 ifht_f32

Single precision C<ifht>.

=head2 mellin_scratch_len

    my $count = mellin_scratch_len($n);

The number of complex scratch items for C<mellin> and C<inverse_mellin>.

=head2 mellin_scratch_len_f32

Single precision C<mellin_scratch_len>.

=head2 mellin

    mellin( $a, $dln, $c, $out, $scratch );

Mellin sum of the real array ref C<$a>. C<$out> gets complex hash refs.

=head2 mellin_f32

Single precision C<mellin>.

=head2 inverse_mellin

    inverse_mellin( $m, $dln, $c, $out, $scratch );

Inverse Mellin samples of the complex array ref C<$m>.

=head2 inverse_mellin_f32

Single precision C<inverse_mellin>.

=head2 spherical_bessel

    spherical_bessel( $a, $l, $dln, $offset, $bias, $out, $scratch );

Spherical Bessel transform of order C<$l>. The scratch length comes from C<fht_scratch_len>.

=head2 spherical_bessel_f32

Single precision C<spherical_bessel>.

=head2 ispherical_bessel

    ispherical_bessel( $a, $l, $dln, $offset, $bias, $out, $scratch );

Inverse spherical Bessel transform.

=head2 ispherical_bessel_f32

Single precision C<ispherical_bessel>.

=head2 fht_u_scratch_len

    my $count = fht_u_scratch_len($n);

The number of complex scratch items for the transforms with uncertainty.

=head2 fht_u_scratch_len_f32

Single precision C<fht_u_scratch_len>.

=head2 fht_u

    fht_u( $a, $std_dev, [ $mu, $dln, $offset, $bias ], $out, $out_std, $scratch );

Forward fast Hankel transform with standard uncertainties. C<$std_dev> has one
item or one item for each sample.

=head2 fht_u_f32

Single precision C<fht_u>.

=head2 ifht_u

    ifht_u( $a, $std_dev, \@parameters, $out, $out_std, $scratch );

Inverse fast Hankel transform with standard uncertainties.

=head2 ifht_u_f32

Single precision C<ifht_u>.

=head2 spherical_bessel_u

    spherical_bessel_u( $a, $std_dev, \@parameters, $out, $out_std, $scratch );

Spherical Bessel transform with standard uncertainties. The first parameter is C<l>.

=head2 spherical_bessel_u_f32

Single precision C<spherical_bessel_u>.

=head2 ispherical_bessel_u

    ispherical_bessel_u( $a, $std_dev, \@parameters, $out, $out_std, $scratch );

Inverse spherical Bessel transform with standard uncertainties.

=head2 ispherical_bessel_u_f32

Single precision C<ispherical_bessel_u>.

=head2 mellin_u

    mellin_u( $a, $std_dev, $dln, $c, $out, $out_var, $scratch );

Mellin sum with uncertainty. C<$out_var> needs 3 items for each sample: the
variance triples.

=head2 mellin_u_f32

Single precision C<mellin_u>.

=head2 amplitude_phase_std

    my $pair = amplitude_phase_std( $re, $im, $var_re, $var_im, $cov );

An array ref with the standard uncertainty of the amplitude, then of the phase.

=head2 amplitude_phase_std_f32

Single precision C<amplitude_phase_std>.

=head2 hankel_ogata

    my $pair = hankel_ogata( sub { my ($x) = @_; ... }, $nu, $k, $n, $h );

Ogata quadrature of the Hankel integral. The code ref gets each node. The
function gives the integral and the truncation error estimate as an array ref.
A C<die> in the code ref is caught. The node value is NaN, and the same
exception is thrown again after the C call. The C library has no single
precision form of this function.

=head1 ERRORS

A non-zero C status throws a subclass of L<Math::RiceMath::Fftlog::Error>:
C<Invalid>, C<Length>, C<Overflow>, C<Null> or C<Internal>. The object has the
fields C<status>, C<kind>, C<kind_name>, C<field> and C<reason> of the C detail.
A missing C library throws C<Math::RiceMath::Fftlog::Error::LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
