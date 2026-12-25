package main;

use strict;
use warnings;
use Math::RiceMath::Fftlog qw(
    ln_gamma log_grid low_ringing_offset reciprocal_center fht_scratch_len amplitude_phase_std
);

my $g = ln_gamma( { re => 0.25, im => 0.125 } );
printf "ln gamma = %.10g %+.10gi\n", $g->{re}, $g->{im};

my $grid = log_grid( 2.0, 0.25, [ (0) x 5 ] );
print 'grid = ', join( q{ }, map { sprintf '%.6f', $_ } @{$grid} ), "\n";

my $offset = low_ringing_offset( 0.5, 0.0, 0.25, 0.0 );
printf "low ringing offset = %.10g\n", $offset;
printf "reciprocal center = %.10g\n",  reciprocal_center( 2.0, $offset );
print 'scratch length for 8 samples = ', fht_scratch_len(8), "\n";

my $pair = amplitude_phase_std( 3.0, 4.0, 0.01, 0.01, 0.0 );
printf "amplitude and phase std = %.10g %.10g\n", @{$pair};

my $ok = eval { ln_gamma( { re => -1.0, im => 0.0 } ); 1 };
if ( !$ok && ref $@ && $@->isa('Math::RiceMath::Fftlog::Error') ) {
    printf "is invalid input: %s\n",
        $@->isa('Math::RiceMath::Fftlog::Error::Invalid') ? 'true' : 'false';
    print 'field = ', $@->field, ', reason = ', $@->reason, "\n";
}

1;
