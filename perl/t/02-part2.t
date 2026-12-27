package main;

use strict;
use warnings;
use Carp    qw(croak);
use English qw(-no_match_vars);
use File::Spec;
use FindBin qw($Bin);
use Test2::V0;
use Math::RiceMath::Fftlog qw(:all);
use Math::RiceMath::Fftlog::FFI;

# The expected numbers are the results of the Rust core, written once from one run
# of the Rust functions through the C library (the C tests compare C and Rust bits).
# f32 results are compared as 32-bit floats with pack 'f'.
my %want = (
    coefficients => [
        [    1,                    0,
            -0.95508994646907697,  0.29631603762485731,
            -0.99768067318060261, -0.068068159677632883,
             0.1632268584599732,   0.98658856301767861,
            -0.64603015950516818, 0.76331188449396425
        ],
        [    1.0277838721074692,   0,                  -1.028469567228713,  1.1158210390266674,
            -0.97456725467857541, -1.5137216206633159, -1.4664311430440269, 1.3474689004523162
        ],
    ],
    coefficients_f32 => [
        [    1,                    0,
            -0.95508986711502075,  0.29631626605987549,
            -0.99768072366714478, -0.068067513406276703,
             0.16322794556617737,  0.98658835887908936,
            -0.64602893590927124, 0.7633129358291626
        ],
        [   1.0277838706970215,  0,                  -1.028469443321228,  1.1158211231231689,
            -0.974567711353302, -1.5137213468551636, -1.4664304256439209, 1.347469687461853
        ],
    ],
    fht => [
        [   1.3314807586686508, 2.0741368917176568, 2.042923027788051,  6.2209293846684082,
            5.1632640548202424, 5.4403956020710407, 8.1702718397127203, 5.5565984405532314
        ],
        [   2.2402242225791711,  -0.62059681825045254, 0.29027971989987994, 2.0372552448362242,
            0.74581516445112239,  1.6600510677033165,  1.0035426982863151,  1.7684287004944235
        ],
    ],
    fht_f32 => [
        [   1.3314815759658813, 2.0741362571716309, 2.0429246425628662, 6.2209296226501465,
            5.1632637977600098, 5.4403958320617676, 8.1702728271484375, 5.5565953254699707
        ],
        [   2.2402234077453613,  -0.62059777975082397, 0.2902812659740448, 2.0372545719146729,
            0.74581515789031982,  1.6600511074066162,  1.0035423040390015, 1.7684295177459717
        ],
    ],
    fht_scratch_len     => [ [13], [25], ],
    fht_scratch_len_f32 => [ [13], [25], ],
    ifht                => [
        [   0.88053816377802785, 2.5250794866082797, 1.5919804328974276, 6.6718719795590298,
            4.712321459929619,   5.8913381969616632, 7.7193292448220969, 6.007541035443853
        ],
        [   2.1415805299468476,  -0.52195312561812879, 0.1916360272675563, 2.1358989374685478,
            0.64717147181879864,  1.7586947603356404,  0.9048990056539914, 1.867072393126747
        ],
    ],
    ifht_f32 => [
        [   0.88053667545318604, 2.5250809192657471, 1.5919795036315918, 6.6718745231628418,
            4.7123188972473145,  5.8913412094116211, 7.7193284034729004, 6.007540225982666
        ],
        [   2.1415796279907227, -0.5219537615776062, 0.19163715839385986, 2.1358988285064697,
            0.6471710205078125,  1.7586953639984131, 0.90489816665649414, 1.8670737743377686
        ],
    ],
    inverse_mellin => [
        [   0.99999999999999889, 2, 3.0000000000000009, 4.0000000000000009, 4.9999999999999991, 6,
            7, 8
        ],
        [   0.49999999999999983, 0.25000000000000028, 2,                  1,
            0.12500000000000014, 3,                   1.5000000000000007, 0.75000000000000011
        ],
    ],
    inverse_mellin_f32 => [
        [   1.0000002384185791, 2.0000004768371582, 3.0000002384185791, 3.9999997615814209,
            4.9999995231628418, 6,                  7,                  7.9999995231628418
        ],
        [   0.49999997019767761, 0.24999998509883881, 1.9999998807907104, 0.99999982118606567,
            0.12500014901161194, 2.9999997615814209,  1.5,                0.74999994039535522
        ],
    ],
    ln_gamma => [
        [ -0.23418634747034872, 0.034668961275397425 ],
        [  0.34025042040842024, 1.1951830098875902 ],
    ],
    ln_gamma_f32 => [
        [ -0.23418617248535156, 0.034668922424316406 ],
        [  0.34025096893310547, 1.1951830387115479 ],
    ],
    log_grid => [
        [ 1.5576015661428098,  2, 2.5680508333754828 ],
        [ 0.47236655274101469, 0.77880078307140488, 1.2840254166877414, 2.1170000166126748 ],
    ],
    log_grid_f32 => [
        [ 1.5576015710830688,  2, 2.5680508613586426 ],
        [ 0.47236654162406921, 0.77880078554153442, 1.2840254306793213, 2.1170001029968262 ],
    ],
    low_ringing_offset     => [ [-0.027642801500699005], [0.45268981282088211], ],
    low_ringing_offset_f32 => [ [-0.027642853558063507], [0.4526897668838501], ],
    mellin                 => [
        [    3.8344810345333968,      0,
            -0.14103546469755718,     1.2895878969758718,
             0.031796729676284177,   -0.70344026830742601,
            -0.010090248948338876,    0.53911892880531787,
            -3.0507212158822254e-17, -0.49822058376443829,
            -0.010090248948338921,   -0.53911892880531775,
             0.031796729676284177,    0.70344026830742601,
            -0.14103546469755732,    -1.2895878969758716
        ],
        [    0.94261238054951491,     0,
             0.10189171421498316,     0.2496858607710859,
            -0.32476345707735155,    -0.10053535659840132,
            -0.30078270088499209,    -0.14384405598908417,
            -7.4698476563657307e-18, -0.12199187000801422,
            -0.30078270088499198,     0.14384405598908426,
            -0.32476345707735155,     0.10053535659840132,
             0.10189171421498311,    -0.24968586077108595
        ],
    ],
    mellin_f32 => [
        [    3.8344810009002686,      0,
            -0.14103555679321289,     1.2895878553390503,
             0.031796693801879883,   -0.70344030857086182,
            -0.010090327821671963,    0.53911894559860229,
            -3.0507218393066162e-17, -0.49822065234184265,
            -0.010090327821671963,   -0.53911894559860229,
             0.031796693801879883,    0.70344030857086182,
            -0.14103555679321289,    -1.2895878553390503
        ],
        [    0.94261234998703003,     0,
             0.10189169645309448,     0.24968583881855011,
            -0.32476344704627991,    -0.10053535550832748,
            -0.30078265070915222,    -0.14384400844573975,
            -7.4698454226733783e-18, -0.121991828083992,
            -0.30078265070915222,     0.14384400844573975,
            -0.32476344704627991,     0.10053535550832748,
             0.10189169645309448,    -0.24968583881855011
        ],
    ],
    mellin_scratch_len     => [ [8],                   [16], ],
    mellin_scratch_len_f32 => [ [8],                   [16], ],
    reciprocal_center      => [ [0.8243606353500641],  [1.5576015661428098], ],
    reciprocal_center_f32  => [ [0.82436060905456543], [1.5576015710830688], ],
);

my @A1      = ( 1,   2,    3, 4, 5,     6, 7,   8 );
my @A2      = ( 0.5, 0.25, 2, 1, 0.125, 3, 1.5, 0.75 );
my @SCRATCH = (0) x 13;

sub flat {
    my @list = @_;
    return map { ref $_ ? ( $_->{re}, $_->{im} ) : $_ } @list;
}

sub same_bits {
    my ( $name, $got, $want, $f32 ) = @_;
    my $pack = $f32 ? 'f' : 'd';
    my @g    = map { pack $pack, $_ } flat( @{$got} );
    my @w    = map { pack $pack, $_ } @{$want};
    if ( $ENV{KJR_DUMP} and join( q{}, @g ) ne join( q{}, @w ) ) {
        print {*STDERR} "DUMP\t$name\t",
            join( q{,}, map { sprintf q{%.17g}, $_ } unpack( $pack . q{*}, join q{}, @g ) ), "\n";
    }
    return is( \@g, \@w, $name );
}

my %call = (
    ln_gamma           => [ [ { re => 1.5, im => 0.5 } ], [ { re => 0.25, im => -0.5 } ] ],
    low_ringing_offset => [ [ 0.5, 0, 0.1, 0 ],           [ 1, 0.25, 0.2, 0.5 ] ],
    reciprocal_center  => [ [ 2, 0.5 ],                   [ 0.5, -0.25 ] ],
    fht_scratch_len    => [ [8],                          [16] ],
    mellin_scratch_len => [ [8],                          [16] ],
);

for my $suffix ( q{}, '_f32' ) {
    my $f32 = $suffix ? 1 : 0;
    for my $name ( sort keys %call ) {
        my $code = \&{"Math::RiceMath::Fftlog::$name$suffix"};
        my @want = @{ $want{"$name$suffix"} };
        for my $i ( 0 .. 1 ) {
            my $got = $code->( @{ $call{$name}[$i] } );
            same_bits( "$name$suffix case $i", [$got], $want[$i], $f32 );
        }
    }
    my @cases = ( [ 0.5, 0, 8, 0.1, 0 ], [ 1, 0.25, 6, 0.2, 0.5 ] );
    my @cw    = @{ $want{"coefficients$suffix"} };
    for my $i ( 0 .. 1 ) {
        my $out = [ (0) x ( int( $cases[$i][2] / 2 ) + 1 ) ];
        my $got = \&{"Math::RiceMath::Fftlog::coefficients$suffix"};
        same_bits( "coefficients$suffix case $i", $got->( @{ $cases[$i] }, $out ), $cw[$i], $f32 );
    }
    my @gw = @{ $want{"log_grid$suffix"} };
    my $lg = \&{"Math::RiceMath::Fftlog::log_grid$suffix"};
    same_bits( "log_grid$suffix case 0", $lg->( 2, 0.25, [ (0) x 3 ] ), $gw[0], $f32 );
    same_bits( "log_grid$suffix case 1", $lg->( 1, 0.5,  [ (0) x 4 ] ), $gw[1], $f32 );
    for my $name (qw(fht ifht)) {
        my $code = \&{"Math::RiceMath::Fftlog::$name$suffix"};
        my @fw   = @{ $want{"$name$suffix"} };
        for my $i ( 0 .. 1 ) {
            my $a = $i ? \@A2 : \@A1;
            same_bits(
                "$name$suffix case $i",
                $code->( $a, 0.5, 0.1, 0, 0, [ (0) x 8 ], [@SCRATCH] ),
                $fw[$i], $f32
            );
        }
    }
    my $mellin = \&{"Math::RiceMath::Fftlog::mellin$suffix"};
    my $inv    = \&{"Math::RiceMath::Fftlog::inverse_mellin$suffix"};
    my @mw     = @{ $want{"mellin$suffix"} };
    my @iw     = @{ $want{"inverse_mellin$suffix"} };
    for my $i ( 0 .. 1 ) {
        my $m = $mellin->( $i ? \@A2 : \@A1, 0.1, 0.5, [ (0) x 8 ], [@SCRATCH] );
        same_bits( "mellin$suffix case $i", $m, $mw[$i], $f32 );
        same_bits(
            "inverse_mellin$suffix case $i",
            $inv->( $m, 0.1, 0.5, [ (0) x 8 ], [@SCRATCH] ),
            $iw[$i], $f32
        );
    }
}

# One error case for each module: the class and the fields of the C detail.
my @errors = (
    [ 'gamma',       sub { ln_gamma( { re => -1, im => 0 } ) },              'Invalid', 'z' ],
    [ 'coefficient', sub { coefficients( 0.5, 0, 0, 0.1, 0, [ (0) x 3 ] ) }, 'Invalid', 'n' ],
    [ 'grid',        sub { log_grid( 2, 0.25, [] ) },                        'Length',  'out' ],
    [ 'transform',   sub { fht( \@A1, 0.5, 0.1, 0, 0, [ (0) x 8 ], [] ) },   'Length',  'scratch' ],
    [ 'mellin',      sub { mellin( \@A1, 0.1, 0.5, [ (0) x 8 ], [] ) },      'Length',  'scratch' ],
);
for my $case (@errors) {
    my ( $module, $code, $class, $field ) = @{$case};
    my $err = dies { $code->() };
    isa_ok( $err, ["Math::RiceMath::Fftlog::Error::$class"], "$module error class" );
    isa_ok( $err, ['Math::RiceMath::Fftlog::Error'],         "$module error base class" );
    ok( $err->status > 0,       "$module status" );
    ok( length $err->reason,    "$module reason" );
    ok( length $err->kind_name, "$module kind_name" );
    is( "$err",      $err->message, "$module stringifies" );
    is( $err->field, $field,        "$module field" );
}

# Missing library: both places are named.
{
    my $err = dies {
        Math::RiceMath::Fftlog::FFI::open_library(
            File::Spec->catfile( $Bin, 'no-such-library.so' ) )
    };
    isa_ok( $err, ['Math::RiceMath::Fftlog::Error::LibraryNotFound'], 'library not found class' );
    like( $err->reason, qr/RICEMATH_FFTLOG_LIB/msx,     'names the variable' );
    like( $err->reason, qr/libricemath_fftlog_capi/msx, 'names the default file' );
}

# Every exported name has POD.
{
    my $file
        = File::Spec->catfile( $Bin, File::Spec->updir, 'lib', 'Math', 'RiceMath', 'Fftlog.pm' );
    open my $fh, '<', $file or croak "$file: $OS_ERROR";
    my $text = do { local $INPUT_RECORD_SEPARATOR = undef; <$fh> };
    close $fh or croak "close: $OS_ERROR";
    for my $name (@Math::RiceMath::Fftlog::EXPORT_OK) {
        like( $text, qr/^=head2\ \Q$name\E$/msx, "POD for $name" );
    }
}

done_testing;

1;
