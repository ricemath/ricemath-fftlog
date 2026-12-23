/* C99 ABI checks for each export, with independent thread-local buffers. */
#include "ricemath_fftlog.h"
#include <assert.h>
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <string.h>

static void check_helpers_f64(void) {
    double value = 0;
    double wide = 0;
    int32_t finite = 0;
    rm_fftlog_complex z = {0};
    rm_fftlog_complex coefficient[1] = {{0}};
    rm_fftlog_detail detail = {0};
    assert(rm_fftlog_new(1, 0, &z, &detail) == 0);
    assert(rm_fftlog_ln_gamma(z, &coefficient[0], &detail) == 0);
    assert(fabs((double)coefficient[0].re) < 0.00001);
    assert(fabs((double)coefficient[0].im) < 0.00001);
    assert(rm_fftlog_from_f64(2, &value, &detail) == 0);
    assert(value == 2);
    assert(rm_fftlog_to_f64(value, &wide, &detail) == 0);
    assert(wide == 2);
    assert(rm_fftlog_is_finite(value, &finite, &detail) == 0);
    assert(finite == 1);
    assert(rm_fftlog_ln(1, &value, &detail) == 0);
    assert(value == 0);
    assert(rm_fftlog_atan2(0, 1, &value, &detail) == 0);
    assert(value == 0);
    assert(rm_fftlog_hypot(3, 4, &value, &detail) == 0);
    assert(value == 5);
}

static void check_f64(void) {
    double value = 0;
    size_t needed = 0;
    rm_fftlog_complex coefficient[5] = {{0}};
    rm_fftlog_complex work[5] = {{0}};
    rm_fftlog_complex scratch[13] = {{0}};
    double grid[3] = {0};
    const double input[8] = {1, 1, 1, 1, 1, 1, 1, 1};
    double out[8] = {0};
    double back[8] = {0};
    rm_fftlog_detail detail = {0};
    check_helpers_f64();
    assert(rm_fftlog_log_grid(2, 0.25, grid, 3, &detail) == 0);
    assert(grid[1] == 2);
    assert(rm_fftlog_reciprocal_center(2, 0, &value, &detail) == 0);
    assert(value == 0.5);
    assert(rm_fftlog_low_ringing_offset(0, 0, 0.25, 0, &value, &detail) == 0);
    assert(rm_fftlog_coefficients(0, 0, 8, 0.25, value, coefficient, 5, work, 5, &detail) == 0);
    assert(coefficient[0].re == 1 && coefficient[0].im == 0);
    assert(rm_fftlog_fht_scratch_len(8, &needed, &detail) == 0);
    assert(needed == 13);
    assert(rm_fftlog_fht(input, 8, 0, 0.25, 0, 0, out, 8, scratch, 13, &detail) == 0);
    assert(rm_fftlog_ifht(out, 8, 0, 0.25, 0, 0, back, 8, scratch, 13, &detail) == 0);
    for (size_t i = 0; i < 8; ++i) { assert(fabs((double)back[i] - 1.0) < 0.00001); }
    assert(detail.kind == 0);
    assert(rm_fftlog_log_grid(-1, 0.25, grid, 3, &detail) == RM_FFTLOG_INVALID);
    assert(grid[1] == 2);
    assert(rm_fftlog_log_grid(1, 0.25, NULL, 1, &detail) == RM_FFTLOG_NULL);
    assert(detail.kind == RM_FFTLOG_NULL);
}

static void check_helpers_f32(void) {
    float value = 0;
    double wide = 0;
    int32_t finite = 0;
    rm_fftlog_complex_f32 z = {0};
    rm_fftlog_complex_f32 coefficient[1] = {{0}};
    rm_fftlog_detail detail = {0};
    assert(rm_fftlog_new_f32(1, 0, &z, &detail) == 0);
    assert(rm_fftlog_ln_gamma_f32(z, &coefficient[0], &detail) == 0);
    assert(fabs((double)coefficient[0].re) < 0.00001);
    assert(fabs((double)coefficient[0].im) < 0.00001);
    assert(rm_fftlog_from_f64_f32(2, &value, &detail) == 0);
    assert(value == 2);
    assert(rm_fftlog_to_f64_f32(value, &wide, &detail) == 0);
    assert(wide == 2);
    assert(rm_fftlog_is_finite_f32(value, &finite, &detail) == 0);
    assert(finite == 1);
    assert(rm_fftlog_ln_f32(1, &value, &detail) == 0);
    assert(value == 0);
    assert(rm_fftlog_atan2_f32(0, 1, &value, &detail) == 0);
    assert(value == 0);
    assert(rm_fftlog_hypot_f32(3, 4, &value, &detail) == 0);
    assert(value == 5);
}

static void check_f32(void) {
    float value = 0;
    size_t needed = 0;
    rm_fftlog_complex_f32 coefficient[5] = {{0}};
    rm_fftlog_complex_f32 work[5] = {{0}};
    rm_fftlog_complex_f32 scratch[13] = {{0}};
    float grid[3] = {0};
    const float input[8] = {1, 1, 1, 1, 1, 1, 1, 1};
    float out[8] = {0};
    float back[8] = {0};
    rm_fftlog_detail detail = {0};
    check_helpers_f32();
    assert(rm_fftlog_log_grid_f32(2, 0.25, grid, 3, &detail) == 0);
    assert(grid[1] == 2);
    assert(rm_fftlog_reciprocal_center_f32(2, 0, &value, &detail) == 0);
    assert(value == 0.5F);
    assert(rm_fftlog_low_ringing_offset_f32(0, 0, 0.25, 0, &value, &detail) == 0);
    assert(rm_fftlog_coefficients_f32(0, 0, 8, 0.25, value, coefficient, 5, work, 5, &detail) == 0);
    assert(coefficient[0].re == 1 && coefficient[0].im == 0);
    assert(rm_fftlog_fht_scratch_len_f32(8, &needed, &detail) == 0);
    assert(needed == 13);
    assert(rm_fftlog_fht_f32(input, 8, 0, 0.25, 0, 0, out, 8, scratch, 13, &detail) == 0);
    assert(rm_fftlog_ifht_f32(out, 8, 0, 0.25, 0, 0, back, 8, scratch, 13, &detail) == 0);
    for (size_t i = 0; i < 8; ++i) { assert(fabs((double)back[i] - 1.0) < 0.00001); }
    assert(detail.kind == 0);
    assert(rm_fftlog_log_grid_f32(-1, 0.25, grid, 3, &detail) == RM_FFTLOG_INVALID);
    assert(grid[1] == 2);
    assert(rm_fftlog_log_grid_f32(1, 0.25, NULL, 1, &detail) == RM_FFTLOG_NULL);
    assert(detail.kind == RM_FFTLOG_NULL);
}

static void require_true(int condition) {
    assert(condition);
}

static int same_bits(const void *left, const void *right, size_t bytes) {
    return memcmp(left, right, bytes) == 0;
}

static void check_spectral_f64(void) {
    const double a[4] = {1, 2, 3, 4};
    const double std_dev[4] = {0.1, 0, 0, 0};
    double out[4] = {0};
    double std[12] = {0};
    double pair[2] = {0};
    double back[4] = {0};
    rm_fftlog_complex scratch[32] = {{0}};
    rm_fftlog_complex spectrum[4] = {{0}};
    rm_fftlog_detail detail = {0};
    size_t needed = 0;
    require_true(rm_fftlog_fht_u_scratch_len(4, &needed, &detail) == 0);
    require_true(needed == 8);
    require_true(rm_fftlog_mellin_scratch_len(4, &needed, &detail) == 0);
    require_true(needed == 4);
    require_true(rm_fftlog_spherical_bessel(a, 4, 0, 0.25, 0, 0, out, 4, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_ispherical_bessel(out, 4, 0, 0.25, 0, 0, back, 4, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_fht(a, 4, 0, 0.25, 0, 0, back, 4, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_fht_u(a, 4, std_dev, 1, 0, 0.25, 0, 0, out, 4, std, 4, scratch, 32, &detail) == 0);
    require_true(same_bits(out, back, sizeof(out)));
    require_true(rm_fftlog_fht_u(a, 4, std_dev, 3, 0, 0.25, 0, 0, out, 4, std, 4, scratch, 32, &detail) == RM_FFTLOG_LENGTH);
    require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
    require_true(rm_fftlog_ifht(a, 4, 0, 0.25, 0, 0, back, 4, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_ifht_u(a, 4, std_dev, 1, 0, 0.25, 0, 0, out, 4, std, 4, scratch, 32, &detail) == 0);
    require_true(same_bits(out, back, sizeof(out)));
    require_true(rm_fftlog_ifht_u(a, 4, std_dev, 3, 0, 0.25, 0, 0, out, 4, std, 4, scratch, 32, &detail) == RM_FFTLOG_LENGTH);
    require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
    require_true(rm_fftlog_spherical_bessel(a, 4, 0, 0.25, 0, 0, back, 4, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_spherical_bessel_u(a, 4, std_dev, 1, 0, 0.25, 0, 0, out, 4, std, 4, scratch, 32, &detail) == 0);
    require_true(same_bits(out, back, sizeof(out)));
    require_true(rm_fftlog_spherical_bessel_u(a, 4, std_dev, 3, 0, 0.25, 0, 0, out, 4, std, 4, scratch, 32, &detail) == RM_FFTLOG_LENGTH);
    require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
    require_true(rm_fftlog_ispherical_bessel(a, 4, 0, 0.25, 0, 0, back, 4, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_ispherical_bessel_u(a, 4, std_dev, 1, 0, 0.25, 0, 0, out, 4, std, 4, scratch, 32, &detail) == 0);
    require_true(same_bits(out, back, sizeof(out)));
    require_true(rm_fftlog_ispherical_bessel_u(a, 4, std_dev, 3, 0, 0.25, 0, 0, out, 4, std, 4, scratch, 32, &detail) == RM_FFTLOG_LENGTH);
    require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
    require_true(rm_fftlog_mellin(a, 4, 0.25, 0, spectrum, 4, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_inverse_mellin(spectrum, 4, 0.25, 0, back, 4, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_mellin_u(a, 4, std_dev, 1, 0.25, 0, spectrum, 4, std, 12, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_mellin_u(a, 4, std_dev, 3, 0.25, 0, spectrum, 4, std, 12, scratch, 32, &detail) == RM_FFTLOG_LENGTH);
    require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
    require_true(rm_fftlog_amplitude_phase_std(3, 4, 0, 0, 0, pair, &detail) == 0);
    require_true(pair[0] == 0 && pair[1] == 0);
    require_true(rm_fftlog_amplitude_phase_std(0, 0, 0, 0, 0, pair, &detail) == RM_FFTLOG_INVALID);
    for (size_t i = 0; i < 4; ++i) { require_true(fabs(back[i] - a[i]) < 0.00001); }
}

static void check_sigma(void) {
    const double a[4] = {1, 2, 3, 4};
    const double invalid[3] = {-1, NAN, INFINITY};
    double out[4] = {0};
    double std[12] = {0};
    rm_fftlog_complex scratch[32] = {{0}};
    rm_fftlog_complex spectrum[4] = {{0}};
    rm_fftlog_detail detail = {0};
    for (size_t j = 0; j < 3; ++j) {
        require_true(rm_fftlog_fht_u(a, 4, &invalid[j], 1, 0, 0.25, 0, 0, out, 4, std, 4, scratch, 32, &detail) == RM_FFTLOG_INVALID);
        require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
        require_true(rm_fftlog_ifht_u(a, 4, &invalid[j], 1, 0, 0.25, 0, 0, out, 4, std, 4, scratch, 32, &detail) == RM_FFTLOG_INVALID);
        require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
        require_true(rm_fftlog_spherical_bessel_u(a, 4, &invalid[j], 1, 0, 0.25, 0, 0, out, 4, std, 4, scratch, 32, &detail) == RM_FFTLOG_INVALID);
        require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
        require_true(rm_fftlog_ispherical_bessel_u(a, 4, &invalid[j], 1, 0, 0.25, 0, 0, out, 4, std, 4, scratch, 32, &detail) == RM_FFTLOG_INVALID);
        require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
        require_true(rm_fftlog_mellin_u(a, 4, &invalid[j], 1, 0.25, 0, spectrum, 4, std, 12, scratch, 32, &detail) == RM_FFTLOG_INVALID);
        require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
    }
}

static void check_spectral_f32(void) {
    const float a[4] = {1, 2, 3, 4};
    const float std_dev[4] = {0.1F, 0, 0, 0};
    float out[4] = {0};
    float std[12] = {0};
    float pair[2] = {0};
    float back[4] = {0};
    rm_fftlog_complex_f32 scratch[32] = {{0}};
    rm_fftlog_complex_f32 spectrum[4] = {{0}};
    rm_fftlog_detail detail = {0};
    size_t needed = 0;
    require_true(rm_fftlog_fht_u_scratch_len_f32(4, &needed, &detail) == 0);
    require_true(needed == 8);
    require_true(rm_fftlog_mellin_scratch_len_f32(4, &needed, &detail) == 0);
    require_true(needed == 4);
    require_true(rm_fftlog_spherical_bessel_f32(a, 4, 0, 0.25F, 0, 0, out, 4, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_ispherical_bessel_f32(out, 4, 0, 0.25F, 0, 0, back, 4, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_fht_f32(a, 4, 0, 0.25F, 0, 0, back, 4, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_fht_u_f32(a, 4, std_dev, 1, 0, 0.25F, 0, 0, out, 4, std, 4, scratch, 32, &detail) == 0);
    require_true(same_bits(out, back, sizeof(out)));
    require_true(rm_fftlog_fht_u_f32(a, 4, std_dev, 3, 0, 0.25F, 0, 0, out, 4, std, 4, scratch, 32, &detail) == RM_FFTLOG_LENGTH);
    require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
    require_true(rm_fftlog_ifht_f32(a, 4, 0, 0.25F, 0, 0, back, 4, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_ifht_u_f32(a, 4, std_dev, 1, 0, 0.25F, 0, 0, out, 4, std, 4, scratch, 32, &detail) == 0);
    require_true(same_bits(out, back, sizeof(out)));
    require_true(rm_fftlog_ifht_u_f32(a, 4, std_dev, 3, 0, 0.25F, 0, 0, out, 4, std, 4, scratch, 32, &detail) == RM_FFTLOG_LENGTH);
    require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
    require_true(rm_fftlog_spherical_bessel_f32(a, 4, 0, 0.25F, 0, 0, back, 4, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_spherical_bessel_u_f32(a, 4, std_dev, 1, 0, 0.25F, 0, 0, out, 4, std, 4, scratch, 32, &detail) == 0);
    require_true(same_bits(out, back, sizeof(out)));
    require_true(rm_fftlog_spherical_bessel_u_f32(a, 4, std_dev, 3, 0, 0.25F, 0, 0, out, 4, std, 4, scratch, 32, &detail) == RM_FFTLOG_LENGTH);
    require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
    require_true(rm_fftlog_ispherical_bessel_f32(a, 4, 0, 0.25F, 0, 0, back, 4, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_ispherical_bessel_u_f32(a, 4, std_dev, 1, 0, 0.25F, 0, 0, out, 4, std, 4, scratch, 32, &detail) == 0);
    require_true(same_bits(out, back, sizeof(out)));
    require_true(rm_fftlog_ispherical_bessel_u_f32(a, 4, std_dev, 3, 0, 0.25F, 0, 0, out, 4, std, 4, scratch, 32, &detail) == RM_FFTLOG_LENGTH);
    require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
    require_true(rm_fftlog_mellin_f32(a, 4, 0.25F, 0, spectrum, 4, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_inverse_mellin_f32(spectrum, 4, 0.25F, 0, back, 4, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_mellin_u_f32(a, 4, std_dev, 1, 0.25F, 0, spectrum, 4, std, 12, scratch, 32, &detail) == 0);
    require_true(rm_fftlog_mellin_u_f32(a, 4, std_dev, 3, 0.25F, 0, spectrum, 4, std, 12, scratch, 32, &detail) == RM_FFTLOG_LENGTH);
    require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
    require_true(rm_fftlog_amplitude_phase_std_f32(3, 4, 0, 0, 0, pair, &detail) == 0);
    require_true(pair[0] == 0 && pair[1] == 0);
    require_true(rm_fftlog_amplitude_phase_std_f32(0, 0, 0, 0, 0, pair, &detail) == RM_FFTLOG_INVALID);
    for (size_t i = 0; i < 4; ++i) { require_true(fabs((double)back[i] - (double)a[i]) < 0.00001); }
}

static void check_sigma_f32(void) {
    const float a[4] = {1, 2, 3, 4};
    const float invalid[3] = {-1, NAN, INFINITY};
    float out[4] = {0};
    float std[12] = {0};
    rm_fftlog_complex_f32 scratch[32] = {{0}};
    rm_fftlog_complex_f32 spectrum[4] = {{0}};
    rm_fftlog_detail detail = {0};
    for (size_t j = 0; j < 3; ++j) {
        require_true(rm_fftlog_fht_u_f32(a, 4, &invalid[j], 1, 0, 0.25F, 0, 0, out, 4, std, 4, scratch, 32, &detail) == RM_FFTLOG_INVALID);
        require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
        require_true(rm_fftlog_ifht_u_f32(a, 4, &invalid[j], 1, 0, 0.25F, 0, 0, out, 4, std, 4, scratch, 32, &detail) == RM_FFTLOG_INVALID);
        require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
        require_true(rm_fftlog_spherical_bessel_u_f32(a, 4, &invalid[j], 1, 0, 0.25F, 0, 0, out, 4, std, 4, scratch, 32, &detail) == RM_FFTLOG_INVALID);
        require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
        require_true(rm_fftlog_ispherical_bessel_u_f32(a, 4, &invalid[j], 1, 0, 0.25F, 0, 0, out, 4, std, 4, scratch, 32, &detail) == RM_FFTLOG_INVALID);
        require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
        require_true(rm_fftlog_mellin_u_f32(a, 4, &invalid[j], 1, 0.25F, 0, spectrum, 4, std, 12, scratch, 32, &detail) == RM_FFTLOG_INVALID);
        require_true(strcmp((const char *)detail.argument, "std_dev") == 0);
    }
}

static void check_ogata(void) {
    double nodes[40] = {0};
    double samples[40] = {0};
    double result[2] = {0};
    rm_fftlog_detail detail = {0};
    require_true(rm_fftlog_hankel_ogata_nodes(0, 1, 40, 0.05, nodes, 40, &detail) == 0);
    for (size_t i = 0; i < 40; ++i) { samples[i] = exp(-0.5 * nodes[i] * nodes[i]); }
    require_true(rm_fftlog_hankel_ogata(samples, 40, 0, 1, 40, 0.05, result, 2, &detail) == 0);
    require_true(isfinite(result[0]) && result[1] >= 0);
}

static void uncertainty_example(void) {
    const double a[4] = {1, 2, 3, 4};
    const double std_dev[1] = {0.1};
    double value[4] = {0};
    double std[4] = {0};
    rm_fftlog_complex scratch[8] = {{0}};
    rm_fftlog_detail detail = {0};
    const int32_t status = rm_fftlog_spherical_bessel_u(
        a, 4, std_dev, 1, 0, 0.25, 0, 0, value, 4, std, 4, scratch, 8, &detail);
    require_true(status == RM_FFTLOG_OK);
    printf("%.6f +/- %.6f\n", value[0], std[0]);
}


static void *worker(void *argument) {
    int *result = argument;
    check_f64();
    check_f32();
    *result = 1;
    return NULL;
}

int main(void) {
    check_spectral_f64();
    check_spectral_f32();
    check_sigma();
    check_sigma_f32();
    check_ogata();
    uncertainty_example();
    pthread_t threads[4];
    int results[4] = {0};
    check_f64();
    check_f32();
    for (size_t i = 0; i < 4; ++i) {
        const int status = pthread_create(&threads[i], NULL, worker, &results[i]);
        assert(status == 0);
    }
    for (size_t i = 0; i < 4; ++i) {
        const int status = pthread_join(threads[i], NULL);
        assert(status == 0);
        assert(results[i] == 1);
    }
    return 0;
}
