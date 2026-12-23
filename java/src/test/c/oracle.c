#include "ricemath_fftlog.h"
#include <stdio.h>
int main(void) {
    {
        rm_fftlog_detail detail = {0};
        rm_fftlog_complex z = {1.0,0.0};
        rm_fftlog_complex out[256] = {0};
        if (rm_fftlog_ln_gamma(z, out, &detail) != 0) return 1;
        printf("ln_gamma %.17g %.17g\n", (double) out[0].re, (double) out[0].im);
    }
    {
        rm_fftlog_detail detail = {0};
        double center = 1.0;
        double offset = 0.0;
        double out[256] = {0};
        if (rm_fftlog_reciprocal_center(center, offset, out, &detail) != 0) return 1;
        printf("reciprocal_center %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        double mu = 0.0;
        double bias = 0.0;
        double dln = 0.25;
        double initial = 0.0;
        double out[256] = {0};
        if (rm_fftlog_low_ringing_offset(mu, bias, dln, initial, out, &detail) != 0) return 1;
        printf("low_ringing_offset %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        size_t n = 4;
        size_t out[256] = {0};
        if (rm_fftlog_fht_scratch_len(n, out, &detail) != 0) return 1;
        printf("fht_scratch_len %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        double re = 3.0;
        double im = 4.0;
        rm_fftlog_complex out[256] = {0};
        if (rm_fftlog_new(re, im, out, &detail) != 0) return 1;
        printf("new %.17g %.17g\n", (double) out[0].re, (double) out[0].im);
    }
    {
        rm_fftlog_detail detail = {0};
        double v = 1.0;
        double out[256] = {0};
        if (rm_fftlog_from_f64(v, out, &detail) != 0) return 1;
        printf("from_f64 %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        double v = 1.0;
        double out[256] = {0};
        if (rm_fftlog_to_f64(v, out, &detail) != 0) return 1;
        printf("to_f64 %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        double v = 1.0;
        int32_t out[256] = {0};
        if (rm_fftlog_is_finite(v, out, &detail) != 0) return 1;
        printf("is_finite %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        double v = 1.0;
        double out[256] = {0};
        if (rm_fftlog_ln(v, out, &detail) != 0) return 1;
        printf("ln %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        double v = 1.0;
        double x = 1.0;
        double out[256] = {0};
        if (rm_fftlog_atan2(v, x, out, &detail) != 0) return 1;
        printf("atan2 %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        double v = 1.0;
        double y = 4.0;
        double out[256] = {0};
        if (rm_fftlog_hypot(v, y, out, &detail) != 0) return 1;
        printf("hypot %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        double center = 1.0;
        double dln = 0.25;
        double out[256] = {0};
        if (rm_fftlog_log_grid(center, dln, out, 4, &detail) != 0) return 1;
        printf("log_grid %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        double mu = 0.0;
        double bias = 0.0;
        size_t n = 4;
        double dln = 0.25;
        double offset = 0.0;
        rm_fftlog_complex out[256] = {0};
        rm_fftlog_complex work[256] = {0};
        if (rm_fftlog_coefficients(mu, bias, n, dln, offset, out, 3, work, 3, &detail) != 0) return 1;
        printf("coefficients %.17g %.17g %.17g %.17g %.17g %.17g\n", (double) out[0].re, (double) out[0].im, (double) out[1].re, (double) out[1].im, (double) out[2].re, (double) out[2].im);
    }
    {
        rm_fftlog_detail detail = {0};
        double a[256] = {1,2,3,4};
        double mu = 0.0;
        double dln = 0.25;
        double offset = 0.0;
        double bias = 0.0;
        double out[256] = {0};
        rm_fftlog_complex scratch[256] = {0};
        if (rm_fftlog_fht(a, 4, mu, dln, offset, bias, out, 4, scratch, 256, &detail) != 0) return 1;
        printf("fht %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        double a[256] = {1,2,3,4};
        double mu = 0.0;
        double dln = 0.25;
        double offset = 0.0;
        double bias = 0.0;
        double out[256] = {0};
        rm_fftlog_complex scratch[256] = {0};
        if (rm_fftlog_ifht(a, 4, mu, dln, offset, bias, out, 4, scratch, 256, &detail) != 0) return 1;
        printf("ifht %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        rm_fftlog_complex_f32 z = {1.0,0.0};
        rm_fftlog_complex_f32 out[256] = {0};
        if (rm_fftlog_ln_gamma_f32(z, out, &detail) != 0) return 1;
        printf("ln_gamma_f32 %.17g %.17g\n", (double) out[0].re, (double) out[0].im);
    }
    {
        rm_fftlog_detail detail = {0};
        float center = 1.0;
        float offset = 0.0;
        float out[256] = {0};
        if (rm_fftlog_reciprocal_center_f32(center, offset, out, &detail) != 0) return 1;
        printf("reciprocal_center_f32 %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        float mu = 0.0;
        float bias = 0.0;
        float dln = 0.25;
        float initial = 0.0;
        float out[256] = {0};
        if (rm_fftlog_low_ringing_offset_f32(mu, bias, dln, initial, out, &detail) != 0) return 1;
        printf("low_ringing_offset_f32 %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        size_t n = 4;
        size_t out[256] = {0};
        if (rm_fftlog_fht_scratch_len_f32(n, out, &detail) != 0) return 1;
        printf("fht_scratch_len_f32 %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        float re = 3.0;
        float im = 4.0;
        rm_fftlog_complex_f32 out[256] = {0};
        if (rm_fftlog_new_f32(re, im, out, &detail) != 0) return 1;
        printf("new_f32 %.17g %.17g\n", (double) out[0].re, (double) out[0].im);
    }
    {
        rm_fftlog_detail detail = {0};
        double v = 1.0;
        float out[256] = {0};
        if (rm_fftlog_from_f64_f32(v, out, &detail) != 0) return 1;
        printf("from_f64_f32 %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        float v = 1.0;
        double out[256] = {0};
        if (rm_fftlog_to_f64_f32(v, out, &detail) != 0) return 1;
        printf("to_f64_f32 %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        float v = 1.0;
        int32_t out[256] = {0};
        if (rm_fftlog_is_finite_f32(v, out, &detail) != 0) return 1;
        printf("is_finite_f32 %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        float v = 1.0;
        float out[256] = {0};
        if (rm_fftlog_ln_f32(v, out, &detail) != 0) return 1;
        printf("ln_f32 %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        float v = 1.0;
        float x = 1.0;
        float out[256] = {0};
        if (rm_fftlog_atan2_f32(v, x, out, &detail) != 0) return 1;
        printf("atan2_f32 %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        float v = 1.0;
        float y = 4.0;
        float out[256] = {0};
        if (rm_fftlog_hypot_f32(v, y, out, &detail) != 0) return 1;
        printf("hypot_f32 %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        float center = 1.0;
        float dln = 0.25;
        float out[256] = {0};
        if (rm_fftlog_log_grid_f32(center, dln, out, 4, &detail) != 0) return 1;
        printf("log_grid_f32 %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        float mu = 0.0;
        float bias = 0.0;
        size_t n = 4;
        float dln = 0.25;
        float offset = 0.0;
        rm_fftlog_complex_f32 out[256] = {0};
        rm_fftlog_complex_f32 work[256] = {0};
        if (rm_fftlog_coefficients_f32(mu, bias, n, dln, offset, out, 3, work, 3, &detail) != 0) return 1;
        printf("coefficients_f32 %.17g %.17g %.17g %.17g %.17g %.17g\n", (double) out[0].re, (double) out[0].im, (double) out[1].re, (double) out[1].im, (double) out[2].re, (double) out[2].im);
    }
    {
        rm_fftlog_detail detail = {0};
        float a[256] = {1,2,3,4};
        float mu = 0.0;
        float dln = 0.25;
        float offset = 0.0;
        float bias = 0.0;
        float out[256] = {0};
        rm_fftlog_complex_f32 scratch[256] = {0};
        if (rm_fftlog_fht_f32(a, 4, mu, dln, offset, bias, out, 4, scratch, 256, &detail) != 0) return 1;
        printf("fht_f32 %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        float a[256] = {1,2,3,4};
        float mu = 0.0;
        float dln = 0.25;
        float offset = 0.0;
        float bias = 0.0;
        float out[256] = {0};
        rm_fftlog_complex_f32 scratch[256] = {0};
        if (rm_fftlog_ifht_f32(a, 4, mu, dln, offset, bias, out, 4, scratch, 256, &detail) != 0) return 1;
        printf("ifht_f32 %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        double a[256] = {1,2,3,4};
        double mu = 0.0;
        double dln = 0.25;
        double offset = 0.0;
        double bias = 0.0;
        double out[256] = {0};
        rm_fftlog_complex scratch[256] = {0};
        if (rm_fftlog_spherical_bessel(a, 4, mu, dln, offset, bias, out, 4, scratch, 256, &detail) != 0) return 1;
        printf("spherical_bessel %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        double a[256] = {1,2,3,4};
        double mu = 0.0;
        double dln = 0.25;
        double offset = 0.0;
        double bias = 0.0;
        double out[256] = {0};
        rm_fftlog_complex scratch[256] = {0};
        if (rm_fftlog_ispherical_bessel(a, 4, mu, dln, offset, bias, out, 4, scratch, 256, &detail) != 0) return 1;
        printf("ispherical_bessel %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        float a[256] = {1,2,3,4};
        float mu = 0.0;
        float dln = 0.25;
        float offset = 0.0;
        float bias = 0.0;
        float out[256] = {0};
        rm_fftlog_complex_f32 scratch[256] = {0};
        if (rm_fftlog_spherical_bessel_f32(a, 4, mu, dln, offset, bias, out, 4, scratch, 256, &detail) != 0) return 1;
        printf("spherical_bessel_f32 %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        float a[256] = {1,2,3,4};
        float mu = 0.0;
        float dln = 0.25;
        float offset = 0.0;
        float bias = 0.0;
        float out[256] = {0};
        rm_fftlog_complex_f32 scratch[256] = {0};
        if (rm_fftlog_ispherical_bessel_f32(a, 4, mu, dln, offset, bias, out, 4, scratch, 256, &detail) != 0) return 1;
        printf("ispherical_bessel_f32 %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        size_t n = 4;
        size_t out[256] = {0};
        if (rm_fftlog_mellin_scratch_len(n, out, &detail) != 0) return 1;
        printf("mellin_scratch_len %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        size_t n = 4;
        size_t out[256] = {0};
        if (rm_fftlog_fht_u_scratch_len(n, out, &detail) != 0) return 1;
        printf("fht_u_scratch_len %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        double a[256] = {1,2,3,4};
        double std_dev[256] = {0.1,0.1,0.1,0.1};
        double mu = 0.0;
        double dln = 0.25;
        double offset = 0.0;
        double bias = 0.0;
        double out[256] = {0};
        double out_std[256] = {0};
        rm_fftlog_complex scratch[256] = {0};
        if (rm_fftlog_fht_u(a, 4, std_dev, 4, mu, dln, offset, bias, out, 4, out_std, 4, scratch, 256, &detail) != 0) return 1;
        printf("fht_u %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3], (double) out_std[0], (double) out_std[1], (double) out_std[2], (double) out_std[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        double a[256] = {1,2,3,4};
        double std_dev[256] = {0.1,0.1,0.1,0.1};
        double mu = 0.0;
        double dln = 0.25;
        double offset = 0.0;
        double bias = 0.0;
        double out[256] = {0};
        double out_std[256] = {0};
        rm_fftlog_complex scratch[256] = {0};
        if (rm_fftlog_ifht_u(a, 4, std_dev, 4, mu, dln, offset, bias, out, 4, out_std, 4, scratch, 256, &detail) != 0) return 1;
        printf("ifht_u %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3], (double) out_std[0], (double) out_std[1], (double) out_std[2], (double) out_std[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        double a[256] = {1,2,3,4};
        double std_dev[256] = {0.1,0.1,0.1,0.1};
        double mu = 0.0;
        double dln = 0.25;
        double offset = 0.0;
        double bias = 0.0;
        double out[256] = {0};
        double out_std[256] = {0};
        rm_fftlog_complex scratch[256] = {0};
        if (rm_fftlog_spherical_bessel_u(a, 4, std_dev, 4, mu, dln, offset, bias, out, 4, out_std, 4, scratch, 256, &detail) != 0) return 1;
        printf("spherical_bessel_u %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3], (double) out_std[0], (double) out_std[1], (double) out_std[2], (double) out_std[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        double a[256] = {1,2,3,4};
        double std_dev[256] = {0.1,0.1,0.1,0.1};
        double mu = 0.0;
        double dln = 0.25;
        double offset = 0.0;
        double bias = 0.0;
        double out[256] = {0};
        double out_std[256] = {0};
        rm_fftlog_complex scratch[256] = {0};
        if (rm_fftlog_ispherical_bessel_u(a, 4, std_dev, 4, mu, dln, offset, bias, out, 4, out_std, 4, scratch, 256, &detail) != 0) return 1;
        printf("ispherical_bessel_u %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3], (double) out_std[0], (double) out_std[1], (double) out_std[2], (double) out_std[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        double a[256] = {1,2,3,4};
        double dln = 0.25;
        double c = 0.0;
        rm_fftlog_complex out[256] = {0};
        rm_fftlog_complex scratch[256] = {0};
        if (rm_fftlog_mellin(a, 4, dln, c, out, 4, scratch, 256, &detail) != 0) return 1;
        printf("mellin %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g\n", (double) out[0].re, (double) out[0].im, (double) out[1].re, (double) out[1].im, (double) out[2].re, (double) out[2].im, (double) out[3].re, (double) out[3].im);
    }
    {
        rm_fftlog_detail detail = {0};
        double a[256] = {1,2,3,4};
        double std_dev[256] = {0.1,0.1,0.1,0.1};
        double dln = 0.25;
        double c = 0.0;
        rm_fftlog_complex out[256] = {0};
        double out_std[256] = {0};
        rm_fftlog_complex scratch[256] = {0};
        if (rm_fftlog_mellin_u(a, 4, std_dev, 4, dln, c, out, 4, out_std, 12, scratch, 256, &detail) != 0) return 1;
        printf("mellin_u %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g\n", (double) out[0].re, (double) out[0].im, (double) out[1].re, (double) out[1].im, (double) out[2].re, (double) out[2].im, (double) out[3].re, (double) out[3].im, (double) out_std[0], (double) out_std[1], (double) out_std[2], (double) out_std[3], (double) out_std[4], (double) out_std[5], (double) out_std[6], (double) out_std[7], (double) out_std[8], (double) out_std[9], (double) out_std[10], (double) out_std[11]);
    }
    {
        rm_fftlog_detail detail = {0};
        rm_fftlog_complex a[256] = {{1,0},{1,0},{1,0},{1,0}};
        double dln = 0.25;
        double c = 0.0;
        double out[256] = {0};
        rm_fftlog_complex scratch[256] = {0};
        if (rm_fftlog_inverse_mellin(a, 4, dln, c, out, 4, scratch, 256, &detail) != 0) return 1;
        printf("inverse_mellin %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        double re = 3.0;
        double im = 4.0;
        double var_re = 0.01;
        double var_im = 0.01;
        double cov = 0.0;
        double out[256] = {0};
        if (rm_fftlog_amplitude_phase_std(re, im, var_re, var_im, cov, out, &detail) != 0) return 1;
        printf("amplitude_phase_std %.17g %.17g\n", (double) out[0], (double) out[1]);
    }
    {
        rm_fftlog_detail detail = {0};
        size_t n = 4;
        size_t out[256] = {0};
        if (rm_fftlog_mellin_scratch_len_f32(n, out, &detail) != 0) return 1;
        printf("mellin_scratch_len_f32 %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        size_t n = 4;
        size_t out[256] = {0};
        if (rm_fftlog_fht_u_scratch_len_f32(n, out, &detail) != 0) return 1;
        printf("fht_u_scratch_len_f32 %.17g\n", (double) out[0]);
    }
    {
        rm_fftlog_detail detail = {0};
        float a[256] = {1,2,3,4};
        float std_dev[256] = {0.1,0.1,0.1,0.1};
        float mu = 0.0;
        float dln = 0.25;
        float offset = 0.0;
        float bias = 0.0;
        float out[256] = {0};
        float out_std[256] = {0};
        rm_fftlog_complex_f32 scratch[256] = {0};
        if (rm_fftlog_fht_u_f32(a, 4, std_dev, 4, mu, dln, offset, bias, out, 4, out_std, 4, scratch, 256, &detail) != 0) return 1;
        printf("fht_u_f32 %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3], (double) out_std[0], (double) out_std[1], (double) out_std[2], (double) out_std[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        float a[256] = {1,2,3,4};
        float std_dev[256] = {0.1,0.1,0.1,0.1};
        float mu = 0.0;
        float dln = 0.25;
        float offset = 0.0;
        float bias = 0.0;
        float out[256] = {0};
        float out_std[256] = {0};
        rm_fftlog_complex_f32 scratch[256] = {0};
        if (rm_fftlog_ifht_u_f32(a, 4, std_dev, 4, mu, dln, offset, bias, out, 4, out_std, 4, scratch, 256, &detail) != 0) return 1;
        printf("ifht_u_f32 %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3], (double) out_std[0], (double) out_std[1], (double) out_std[2], (double) out_std[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        float a[256] = {1,2,3,4};
        float std_dev[256] = {0.1,0.1,0.1,0.1};
        float mu = 0.0;
        float dln = 0.25;
        float offset = 0.0;
        float bias = 0.0;
        float out[256] = {0};
        float out_std[256] = {0};
        rm_fftlog_complex_f32 scratch[256] = {0};
        if (rm_fftlog_spherical_bessel_u_f32(a, 4, std_dev, 4, mu, dln, offset, bias, out, 4, out_std, 4, scratch, 256, &detail) != 0) return 1;
        printf("spherical_bessel_u_f32 %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3], (double) out_std[0], (double) out_std[1], (double) out_std[2], (double) out_std[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        float a[256] = {1,2,3,4};
        float std_dev[256] = {0.1,0.1,0.1,0.1};
        float mu = 0.0;
        float dln = 0.25;
        float offset = 0.0;
        float bias = 0.0;
        float out[256] = {0};
        float out_std[256] = {0};
        rm_fftlog_complex_f32 scratch[256] = {0};
        if (rm_fftlog_ispherical_bessel_u_f32(a, 4, std_dev, 4, mu, dln, offset, bias, out, 4, out_std, 4, scratch, 256, &detail) != 0) return 1;
        printf("ispherical_bessel_u_f32 %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3], (double) out_std[0], (double) out_std[1], (double) out_std[2], (double) out_std[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        float a[256] = {1,2,3,4};
        float dln = 0.25;
        float c = 0.0;
        rm_fftlog_complex_f32 out[256] = {0};
        rm_fftlog_complex_f32 scratch[256] = {0};
        if (rm_fftlog_mellin_f32(a, 4, dln, c, out, 4, scratch, 256, &detail) != 0) return 1;
        printf("mellin_f32 %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g\n", (double) out[0].re, (double) out[0].im, (double) out[1].re, (double) out[1].im, (double) out[2].re, (double) out[2].im, (double) out[3].re, (double) out[3].im);
    }
    {
        rm_fftlog_detail detail = {0};
        float a[256] = {1,2,3,4};
        float std_dev[256] = {0.1,0.1,0.1,0.1};
        float dln = 0.25;
        float c = 0.0;
        rm_fftlog_complex_f32 out[256] = {0};
        float out_std[256] = {0};
        rm_fftlog_complex_f32 scratch[256] = {0};
        if (rm_fftlog_mellin_u_f32(a, 4, std_dev, 4, dln, c, out, 4, out_std, 12, scratch, 256, &detail) != 0) return 1;
        printf("mellin_u_f32 %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g\n", (double) out[0].re, (double) out[0].im, (double) out[1].re, (double) out[1].im, (double) out[2].re, (double) out[2].im, (double) out[3].re, (double) out[3].im, (double) out_std[0], (double) out_std[1], (double) out_std[2], (double) out_std[3], (double) out_std[4], (double) out_std[5], (double) out_std[6], (double) out_std[7], (double) out_std[8], (double) out_std[9], (double) out_std[10], (double) out_std[11]);
    }
    {
        rm_fftlog_detail detail = {0};
        rm_fftlog_complex_f32 a[256] = {{1,0},{1,0},{1,0},{1,0}};
        float dln = 0.25;
        float c = 0.0;
        float out[256] = {0};
        rm_fftlog_complex_f32 scratch[256] = {0};
        if (rm_fftlog_inverse_mellin_f32(a, 4, dln, c, out, 4, scratch, 256, &detail) != 0) return 1;
        printf("inverse_mellin_f32 %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        float re = 3.0;
        float im = 4.0;
        float var_re = 0.01;
        float var_im = 0.01;
        float cov = 0.0;
        float out[256] = {0};
        if (rm_fftlog_amplitude_phase_std_f32(re, im, var_re, var_im, cov, out, &detail) != 0) return 1;
        printf("amplitude_phase_std_f32 %.17g %.17g\n", (double) out[0], (double) out[1]);
    }
    {
        rm_fftlog_detail detail = {0};
        int32_t nu = 0;
        double k = 1.0;
        size_t n = 4;
        double h = 0.05;
        double out[256] = {0};
        if (rm_fftlog_hankel_ogata_nodes(nu, k, n, h, out, 4, &detail) != 0) return 1;
        printf("hankel_ogata_nodes %.17g %.17g %.17g %.17g\n", (double) out[0], (double) out[1], (double) out[2], (double) out[3]);
    }
    {
        rm_fftlog_detail detail = {0};
        double a[256] = {1,2,3,4};
        int32_t nu = 0;
        double k = 1.0;
        size_t n = 4;
        double h = 0.05;
        double out[256] = {0};
        if (rm_fftlog_hankel_ogata(a, 4, nu, k, n, h, out, 2, &detail) != 0) return 1;
        printf("hankel_ogata %.17g %.17g\n", (double) out[0], (double) out[1]);
    }
    return 0;
}
