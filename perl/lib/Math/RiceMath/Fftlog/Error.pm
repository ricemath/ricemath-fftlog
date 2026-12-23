package Math::RiceMath::Fftlog::Error;

use strict;
use warnings;
use Carp qw(croak);

use overload
    q{""}    => \&message,
    'bool'   => sub {1},
    fallback => 1;

our $VERSION = '0.0.0';

my @KIND_NAMES = qw(ok invalid length overflow null internal);
my @CLASSES    = qw(
    Math::RiceMath::Fftlog::Error::Invalid
    Math::RiceMath::Fftlog::Error::Length
    Math::RiceMath::Fftlog::Error::Overflow
    Math::RiceMath::Fftlog::Error::Null
    Math::RiceMath::Fftlog::Error::Internal
);

for my $class ( @CLASSES, 'Math::RiceMath::Fftlog::Error::LibraryNotFound' ) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- builds the subclasses
    @{"${class}::ISA"} = ('Math::RiceMath::Fftlog::Error');
}

sub class_for_status {
    my ( $class, $status ) = @_;
    return $CLASSES[ $status - 1 ] if $status >= 1 && $status <= @CLASSES;
    return 'Math::RiceMath::Fftlog::Error::Internal';
}

sub throw {
    my ( $class, %field ) = @_;
    my $self = bless {
        status   => 5,
        kind     => 0,
        field    => q{},
        reason   => q{},
        position => undef,
        %field,
    }, $class;
    $self->{kind_name} //= $KIND_NAMES[ $self->{status} ] // 'internal';
    croak $self;
}

sub status {
    my ($self) = @_;
    return $self->{status};
}

sub kind {
    my ($self) = @_;
    return $self->{kind};
}

sub kind_name {
    my ($self) = @_;
    return $self->{kind_name};
}

sub field {    ## no critic (Subroutines::ProhibitBuiltinHomonyms) -- the name field is part of the API
    my ($self) = @_;
    return $self->{field};
}

sub reason {
    my ($self) = @_;
    return $self->{reason};
}

sub position {
    my ($self) = @_;
    return $self->{position};
}

sub message {
    my ($self) = @_;
    return $self->{message} if defined $self->{message};
    return "$self->{kind_name}: $self->{field}: $self->{reason}";
}

1;

__END__

=head1 NAME

Math::RiceMath::Fftlog::Error - error classes of Math::RiceMath::Fftlog

=head1 SYNOPSIS

    use Scalar::Util qw(blessed);
    eval { Math::RiceMath::Fftlog::ln_gamma( { re => -1, im => 0 } ); 1 } or do {
        my $err = $@;
        print $err->field, ': ', $err->reason, "\n";
    };

=head1 DESCRIPTION

The base class holds the C status and the C error detail. One subclass exists
for each C status: C<Invalid> (1), C<Length> (2), C<Overflow> (3), C<Null> (4)
and C<Internal> (5). The class C<LibraryNotFound> is for a missing C library.
An error object gives its message as a string.

=head1 METHODS

=head2 throw

Class method. It makes an object from named fields and dies with it.

=head2 class_for_status

Class method. It gives the class name for a non-zero C status.

=head2 status

The C status code.

=head2 kind

The C<kind> number of the C detail.

=head2 kind_name

The name of the status: C<invalid>, C<length>, C<overflow>, C<null> or C<internal>.

=head2 field

The argument or function name of the C detail.

=head2 reason

The reason text of the C detail.

=head2 position

The position of the fault, or undef. The C detail has no number field.

=head2 message

The text of the error.

=head1 LICENSE

MIT OR Apache-2.0

=cut
