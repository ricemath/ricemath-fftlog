package Replay;

use strict;
use warnings;
use Carp qw(croak);
use English qw(-no_match_vars);
use Exporter 'import';
use Math::RiceMath::Fftlog qw(:all);

our @EXPORT_OK = qw(read_results bits_to_double double_to_bits replay_line function_names);

# The functions that the results file can name.
my %FUNCTION = map { $_ => 1 } qw(ln_gamma low_ringing_offset coefficients fht gaussian_pair);

sub function_names {
    my @names = sort keys %FUNCTION;
    return @names;
}

sub bits_to_double {
    my ($hex) = @_;
    croak "bad bits $hex" if $hex !~ /\A[0-9a-f]{16}\z/msx;
    return unpack 'd<', pack 'Q<', hex $hex;
}

sub double_to_bits {
    my ($value) = @_;
    return sprintf '%016x', unpack 'Q<', pack 'd<', $value;
}

# Returns ( \@rows, $end_count ). A row is a hash of the fields of an R line.
sub read_results {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $OS_ERROR";
    my @lines = <$fh>;
    close $fh or croak "$path: $OS_ERROR";
    my ( @rows, $end );
    for my $line (@lines) {
        chomp $line;
        my @f = split /\t/msx, $line, -1;
        if ( $f[0] eq 'R' ) {
            croak "bad R line $line" if @f != 8;
            my ( undef, $type, $number, $case, $args, $results, $status, $detail ) = @f;
            my ($name) = split /:/msx, $case;
            push @rows,
                {
                type    => $type,
                number  => $number,
                case    => $case,
                name    => $name,
                args    => $args eq q{-}    ? [] : [ split /,/msx, $args ],
                results => $results eq q{-} ? [] : [ split /,/msx, $results ],
                status  => $status + 0,
                detail  => $detail,
                };
        }
        elsif ( $f[0] eq 'END' ) {
            $end = $f[1] + 0;
        }
        else {
            croak "unknown line $line";
        }
    }
    close $fh or croak "close: $OS_ERROR";
    return ( \@rows, $end );
}

# The first $count argument items: floats, or integers written i<digits>.
sub _scalars {
    my ( $items, $count ) = @_;
    my @out;
    for my $item ( @{$items}[ 0 .. $count - 1 ] ) {
        push @out, $item =~ /\Ai(\d+)\z/msx ? $1 + 0 : bits_to_double($item);
    }
    return @out;
}

# A slice item list n<len>,e1,e2... starting at $at.
sub _slice {
    my ( $items, $at ) = @_;
    croak 'slice expected' if $items->[$at] !~ /\An(\d+)\z/msx;
    my ($len) = $items->[$at] =~ /(\d+)/msx;
    my @v = map { bits_to_double($_) } @{$items}[ $at + 1 .. $at + $len ];
    return \@v;
}

sub _call {
    my ( $name, $a ) = @_;
    if ( $name eq 'ln_gamma' ) {
        my ( $re, $im ) = _scalars( $a, 2 );
        my $z = ln_gamma( { re => $re, im => $im } );
        return map { double_to_bits($_) } $z->{re}, $z->{im};
    }
    if ( $name eq 'low_ringing_offset' ) {
        return double_to_bits( low_ringing_offset( _scalars( $a, 4 ) ) );
    }
    if ( $name eq 'coefficients' ) {
        my ( $mu, $bias, $n, $dln, $offset ) = _scalars( $a, 5 );
        my @out = map { { re => 0, im => 0 } } 0 .. int( $n / 2 );
        coefficients( $mu, $bias, $n, $dln, $offset, \@out );
        return map { ( double_to_bits( $_->{re} ), double_to_bits( $_->{im} ) ) } @out;
    }
    croak "no public sub is known for $name" if $name ne 'fht' && $name ne 'gaussian_pair';

    # fht: mu, bias, dln, offset, slice. gaussian_pair: mu, dln, slice.
    my ( $mu, $bias, $dln, $offset, $input );
    if ( $name eq 'fht' ) {
        ( $mu, $bias, $dln, $offset ) = _scalars( $a, 4 );
        $input = _slice( $a, 4 );
    }
    else {
        ( $mu, $dln ) = _scalars( $a, 2 );
        ( $bias, $offset ) = ( 0, 0 );
        $input = _slice( $a, 2 );
    }
    my @out     = (0) x scalar @{$input};
    my @scratch = (0) x fht_scratch_len( scalar @{$input} );
    fht( $input, $mu, $dln, $offset, $bias, \@out, \@scratch );
    return map { double_to_bits($_) } @out;
}

# Calls the public sub. Returns ( \@result_bits, status, detail ).
sub replay_line {
    my ($row) = @_;
    my @bits;
    my $ok = eval { @bits = _call( $row->{name}, $row->{args} ); 1 };
    return ( \@bits, 0, q{-} ) if $ok;
    my $err = $EVAL_ERROR;
    croak "unexpected failure in $row->{case}: $err" if !ref $err || !$err->can('status');
    return ( [], $err->status, $err->field );
}

1;


=head1 NAME

Replay - helpers that replay fixture result lines through Math::RiceMath::Fftlog

=head1 DESCRIPTION

Reads the fixture results file and calls the public subs with the same
arguments, so that the test can compare status, result bits and detail field.

=cut
