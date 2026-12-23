package main;

use strict;
use warnings;
use File::Spec;
use FindBin qw($Bin);
use lib File::Spec->catdir( $Bin, 'lib' );
use Test2::V0;
use Replay qw(read_results replay_line function_names);

my $path = $ENV{RICEMATH_FFTLOG_RESULTS};
die "RICEMATH_FFTLOG_RESULTS is not set: it names the fixture results file of the Rust core\n"
    if !defined $path || $path eq q{};

my ( $rows, $end ) = read_results($path);
ok( defined $end, 'the file has an END line' );
is( scalar @{$rows}, $end, 'the R count equals END' );
if ( !$end ) {
    note 'NOTE: the results file has no R lines';
}

my %seen = map { $_->{name} => 1 } @{$rows};
is( [ sort keys %seen ], [ function_names() ], 'every function has a line' );

my $same = 0;
my @diff;
for my $row ( @{$rows} ) {
    my ( $bits, $status, $detail ) = replay_line($row);
    my $got  = join q{,}, $status, $detail, @{$bits};
    my $want = join q{,}, $row->{status}, $row->{detail}, @{ $row->{results} };
    if ( $got eq $want ) { $same++; next }
    push @diff,
        "$row->{case}: got status $status detail $detail, want $row->{status} $row->{detail}";
}
note "replayed $end lines, $same equal, " . scalar(@diff) . ' different';
note $_ for @diff[ 0 .. ( @diff > 10 ? 9 : $#diff ) ];
is( \@diff, [], 'every R line has the same status, bits and detail field' );

done_testing;

1;
