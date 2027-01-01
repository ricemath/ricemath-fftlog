Start: read AGENTS/PLAN, inspect blood/fftlog, port grid+mellin.
Plan: port grid (log_grid, reciprocal_center + _f32 twins), need fma (check std), mellin blocked by fft (no blood file) -> Not ported lines. Then table+check+tests.
grid.blood compiles, grid_tests.blood written; now check/grid_replay.blood + main.blood hook + mellin_tests + validate counts
grid port bit-exact on 1224 table lines; next: node tests, cargo blood_modules test, feature file, commit
