use strict;
use warnings;
use Test2::V0;
use File::Find;
use File::Spec;
use FindBin qw($Bin);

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

open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or die "MANIFEST: $!";
my @listed = grep { length } map { s/\s+\z//msx; $_ } <$fh>;
close $fh or die "close: $!";
my %in_manifest = map { $_ => 1 } @listed;

is( [ grep { !$in_manifest{$_} } sort keys %on_disk ], [], 'every file of perl/ is in MANIFEST' );
is( [ grep { !$on_disk{$_} } sort keys %in_manifest ],  [], 'every MANIFEST line exists' );

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
open my $cfh, '<', $cargo or die "Cargo.toml: $!";
my ($cargo_version) = map { /^version\s*=\s*"([^"]+)"/msx ? $1 : () } <$cfh>;
close $cfh or die "close: $!";

require Math::RiceMath::Fftlog;
is( $Math::RiceMath::Fftlog::VERSION, $cargo_version, '$VERSION equals Cargo.toml' );
ok( lives { Math::RiceMath::Fftlog->import }, 'the module loads' );

done_testing;
