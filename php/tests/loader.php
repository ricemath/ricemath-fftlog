<?php

declare(strict_types=1);

// Loader order: RICEMATH_FFTLOG_LIB, then php/lib/, then the system search.

require __DIR__ . '/support.php';

use RiceMath\Fftlog\Fftlog;
use RiceMath\Fftlog\FftlogException;
use RiceMath\Fftlog\Kind;
use RiceMath\Fftlog\Library;

$good = (string) getenv('RICEMATH_FFTLOG_LIB');
check($good !== '' && is_file($good), 'RICEMATH_FFTLOG_LIB must name the built library');

function loadFault(): FftlogException
{
    Library::reset();
    try {
        Library::ffi();
    } catch (FftlogException $error) {
        return $error;
    }
    fail('the loader found a library that is not there');
}

putenv('RICEMATH_FFTLOG_LIB=/no/such/dir/' . Library::fileName());
$error = loadFault();
check($error->kind === Kind::Library && str_contains($error->getMessage(), '/no/such/dir/'), 'a bad variable names its path');

putenv('RICEMATH_FFTLOG_LIB');
$bundled = dirname(__DIR__) . '/lib/' . Library::fileName();
if (!is_file($bundled)) {
    $error = loadFault();
    $message = $error->getMessage();
    check(str_contains($message, $bundled) && str_contains($message, 'system search'), 'the error names php/lib and the system search');
    echo "PHP LOADER: php/lib and system search both tried and named\n";
} else {
    echo "PHP LOADER: a library is in php/lib, the fault check was skipped\n";
}

putenv('RICEMATH_FFTLOG_LIB=' . $good);
Library::reset();
check(Fftlog::hypot(3.0, 4.0) === 5.0, 'the variable loads the library');
check(Fftlog::methodFor('rm_fftlog_fht_u_f32') === 'fhtUF32' && Fftlog::methodFor('rm_fftlog_new') === 'newComplex', 'method names');
echo "PHP LOADER GREEN\n";
