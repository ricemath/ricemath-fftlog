package main;

use strict;
use warnings;
use Carp    qw(croak);
use English qw(-no_match_vars);
use File::Spec;
use FindBin qw($Bin);
use Test2::V0;

my $root = File::Spec->catdir( $Bin, File::Spec->updir, File::Spec->updir );

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $OS_ERROR";
    local $INPUT_RECORD_SEPARATOR = undef;
    my $text = <$fh>;
    close $fh or croak "close: $OS_ERROR";
    return $text;
}

my $doc     = slurp( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my $script  = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
my $marker  = '<!-- expected output of perl/examples/example.pl -->';
my $perl_in = slurp($script);

my ($want) = $doc =~ /\Q$marker\E\n```text\n(.*?)```/msx;
ok( defined $want, 'the document has the marker and a text block' ) or bail_out('no marker');

my $lib = File::Spec->catdir( $root, 'perl', 'lib' );
open my $run, '-|', $EXECUTABLE_NAME, "-I$lib", $script or croak "run: $OS_ERROR";
my $got = do { local $INPUT_RECORD_SEPARATOR = undef; <$run> };
close $run or croak "the example failed: $CHILD_ERROR";

my @got  = split /\n/msx, $got;
my @want = split /\n/msx, $want;
for my $i ( 0 .. ( @got > @want ? $#got : $#want ) ) {
    my ( $g, $w ) = ( $got[$i] // '<none>', $want[$i] // '<none>' );
    is( $g, $w, 'output line ' . ( $i + 1 ) . ' equals the document' );
}

my @blocks = $doc =~ /```perl\n(.*?)```/gmsx;
ok( ( scalar grep { $_ eq $perl_in } @blocks ), 'a perl block equals the script' );

require Math::RiceMath::Fftlog;
my @names = @Math::RiceMath::Fftlog::EXPORT_OK;
ok( scalar @names, 'EXPORT_OK has names' );
my @missing = grep { index( $doc, "`$_`" ) < 0 } @names;
is( \@missing, [], 'the document names every exported function' );

done_testing;

1;
