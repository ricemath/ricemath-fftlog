package main;

use strict;
use warnings;
use Carp           qw(croak);
use Cwd            qw(getcwd);
use English        qw(-no_match_vars);
use File::Basename qw(dirname);
use File::Copy     qw(copy);
use File::Find;
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($Bin);
use Test2::V0;

my $make = $ENV{MAKE} // 'make';
skip_all('make is not installed') if system("$make -v >/dev/null 2>&1") != 0;

my $src  = File::Spec->catdir( $Bin, File::Spec->updir );
my $tmp  = tempdir( CLEANUP => 1 );
my $copy = File::Spec->catdir( $tmp, 'perl' );
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            my $to = File::Spec->catfile( $copy, File::Spec->abs2rel( $File::Find::name, $src ) );
            make_path( dirname($to) );
            copy( $File::Find::name, $to ) or croak "copy $File::Find::name: $OS_ERROR";
        },
    },
    $src,
);

my $start = getcwd();
chdir $copy or croak "chdir: $OS_ERROR";

sub step_ok {
    my ( $name, @cmd ) = @_;
    open my $pipe, '-|', "@cmd 2>&1" or croak "run: $OS_ERROR";
    my $out = do { local $INPUT_RECORD_SEPARATOR = undef; <$pipe> };
    my $ok  = close $pipe;
    ok( $ok, $name ) or diag($out);
    return;
}

step_ok( 'perl Makefile.PL works', $EXECUTABLE_NAME, 'Makefile.PL' );
step_ok( 'make distcheck works',   $make,            'distcheck' );
step_ok( 'make dist works',        $make,            'dist' );
my @tarballs = glob 'Math-RiceMath-Fftlog-*.tar.gz';
is( scalar @tarballs, 1, 'one tarball was made' );

chdir $start or croak "chdir: $OS_ERROR";
done_testing;

1;
