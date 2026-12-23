#include "ricemath_fftlog.h"
#include <stdio.h>

int main(void) {
    double grid[3] = {0.0, 0.0, 0.0};
    rm_fftlog_detail detail = {0};
    int32_t status = rm_fftlog_log_grid(2.0, 0.25, grid, 3, &detail);
    if (status != RM_FFTLOG_OK) {
        return 1;
    }
    printf("%.6f %.6f %.6f\n", grid[0], grid[1], grid[2]);
    return 0;
}
