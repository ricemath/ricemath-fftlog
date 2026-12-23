package main;

use strict;
use warnings;
use Carp    qw(croak);
use English qw(-no_match_vars);
use File::Find;
use File::Spec;
use FindBin qw($Bin);
use Test2::V0;

my $root = File::Spec->catdir( $Bin, File::Spec->updir );
my %on_disk;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $root );
            $rel =~ s{\\}{/}gmsx;
            $on_disk{$rel} = 1;
        },
    },
    $root,
);

sub read_lines {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $OS_ERROR";
    my @lines = <$fh>;
    close $fh or croak "close: $OS_ERROR";
    chomp @lines;
    return grep {length} @lines;
}

my @listed      = map {s/\s+\z//msxr} read_lines( File::Spec->catfile( $root, 'MANIFEST' ) );
my %in_manifest = map { $_ => 1 } @listed;

is( [ grep { !$in_manifest{$_} } sort keys %on_disk ], [], 'every file of perl/ is in MANIFEST' );
is( [ grep { !$on_disk{$_} } sort keys %in_manifest ], [], 'every MANIFEST line exists' );

my ($cargo_version)
    = map { /^version\s*=\s*"([^"]+)"/msx ? $1 : () }
    read_lines( File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' ) );

require Math::RiceMath::Fftlog;
is( $Math::RiceMath::Fftlog::VERSION, $cargo_version, '$VERSION equals Cargo.toml' );
ok( lives { Math::RiceMath::Fftlog->import }, 'the module loads' );

done_testing;

1;
