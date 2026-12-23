package Math::RiceMath::Fftlog::FFI;

use strict;
use warnings;
use English        qw(-no_match_vars);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use Math::RiceMath::Fftlog::Error;

our $VERSION = '0.0.0';

{

    package Math::RiceMath::Fftlog::FFI::Complex;    ## no critic (Modules::ProhibitMultiplePackages) -- record of the C header
    use FFI::Platypus::Record;
    record_layout_1( double => 're', double => 'im' );
}
{

    package Math::RiceMath::Fftlog::FFI::ComplexF32;    ## no critic (Modules::ProhibitMultiplePackages) -- record of the C header
    use FFI::Platypus::Record;
    record_layout_1( float => 're', float => 'im' );
}
{

    package Math::RiceMath::Fftlog::FFI::Detail;        ## no critic (Modules::ProhibitMultiplePackages) -- record of the C header
    use FFI::Platypus::Record;
    record_layout_1( sint32 => 'kind', 'string(32)' => 'argument', 'string(80)' => 'reason' );
}

my $ffi;

sub default_path {
    my $dir  = dirname( File::Spec->rel2abs(__FILE__) );
    my $root = File::Spec->catdir( $dir, ( File::Spec->updir ) x 5 );
    my $ext  = $OSNAME eq 'darwin' ? 'dylib' : 'so';
    return File::Spec->catfile( $root, 'target', 'release', "libricemath_fftlog_capi.$ext" );
}

sub library_path {
    my $env = $ENV{RICEMATH_FFTLOG_LIB};
    return $env if defined $env && length $env;
    return default_path();
}

sub open_library {
    my ($path) = @_;
    if ( !-f $path ) {
        my $default = default_path();
        Math::RiceMath::Fftlog::Error::LibraryNotFound->throw(
            status    => 0,
            kind_name => 'library',
            field     => 'RICEMATH_FFTLOG_LIB',
            reason    => "library not found: RICEMATH_FFTLOG_LIB is $path; default is $default",
        );
    }
    my $new = FFI::Platypus->new( api => 2, lib => [$path] );
    $new->type( 'record(Math::RiceMath::Fftlog::FFI::Complex)'    => 'cx64' );
    $new->type( 'record(Math::RiceMath::Fftlog::FFI::ComplexF32)' => 'cx32' );
    $new->type( 'record(Math::RiceMath::Fftlog::FFI::Detail)'     => 'detail' );
    return $new;
}

sub ffi {
    $ffi //= open_library( library_path() );
    return $ffi;
}

sub new_detail {
    return Math::RiceMath::Fftlog::FFI::Detail->new;
}

sub detail_text {
    my ($text) = @_;
    $text //= q{};
    $text =~ s/\0.*//smx;
    return $text;
}

1;

__END__

=head1 NAME

Math::RiceMath::Fftlog::FFI - internal FFI::Platypus plumbing

=head1 DESCRIPTION

This module is internal. It finds the C library, and it defines the records of
the C header. The C<RICEMATH_FFTLOG_LIB> variable gives the path of the library.
Else the library is C<target/release/libricemath_fftlog_capi.so> (C<.dylib> on
macOS) under the repository root. When both are missing, it throws
C<Math::RiceMath::Fftlog::Error::LibraryNotFound>.

=head1 FUNCTIONS

=head2 default_path

The path of the library under the repository root.

=head2 open_library

Opens the library at a path and gives a new FFI::Platypus object. It throws
C<LibraryNotFound> for a missing file. The message names both places.

=head2 library_path

The path of the C library that will load.

=head2 ffi

The shared FFI::Platypus object, with the types C<cx64>, C<cx32> and C<detail>.

=head2 new_detail

A new C error detail record.

=head2 detail_text

Cuts a fixed C text at its first zero byte.

=head1 LICENSE

MIT OR Apache-2.0

=cut
